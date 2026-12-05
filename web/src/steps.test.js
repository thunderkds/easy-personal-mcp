import { describe, expect, it } from 'vitest'
import { groupSteps, stepState, stepWords, summary, turnWords } from './steps.js'

// The words of a tool call and the groups of finished ones (T152, FR-152): pure functions over the entries of the transcript route.
const json = (o) => JSON.stringify(o, null, 2) // the server's pretty JSON
let n = 0
const tool = (name, over = {}) => ({ kind: 'tool', id: `t${++n}`, k: n, name, label: null, input: '{}', result: 'ok', is_error: false, ...over })
const read = (path, over) => tool('Read', { input: json({ file_path: path }), ...over })
const bash = (command, label, over) => tool('Bash', { input: command, label, ...over })
const text = (kind = 'assistant') => ({ kind, k: ++n, text: 'x' })
const skipped = () => ({ kind: 'skipped', k: ++n, count: 1 })
/** One line of words, as a reader sees it. */
const line = (e, state = 'finished') => {
  const w = stepWords(e, state)
  return [w.text, w.name].filter(Boolean).join(' ')
}
/** The lines of a list: a step or another entry by its key, a group by the keys of everything in it. */
const shape = (entries) => groupSteps(entries).map((x) => (x.entries ? x.entries.map((e) => e.k - entries[0].k) : x.entry.k - entries[0].k))

describe('the words of one step', () => {
  it.each([
    ['Read', { file_path: '/a/b/cart.js' }, 'Read cart.js'],
    ['NotebookRead', { notebook_path: '/a/b.ipynb' }, 'Read b.ipynb'],
    ['Edit', { file_path: '/a/cart.js', new_string: 'x', old_string: 'y' }, 'Edited cart.js'],
    ['MultiEdit', { edits: [{ file_path: '/no.js' }], file_path: '/a/cart.js' }, 'Edited cart.js'],
    ['Write', { content: 'x', file_path: 'cart.js' }, 'Edited cart.js'],
    ['NotebookEdit', { notebook_path: 'C:\\work\\n.ipynb' }, 'Edited n.ipynb'],
    ['Grep', { pattern: 'private words' }, 'Searched'],
    ['Glob', { pattern: '**/*.js' }, 'Searched'],
    ['WebFetch', { url: 'https://example.com/?key=private' }, 'Used WebFetch'],
  ])('%s', (name, input, words) => {
    expect(line(tool(name, { input: json(input) }))).toBe(words)
    expect(line(tool(name, { input: JSON.stringify(input) }))).toBe(words)
  })

  it('a command is the server\'s label and nothing else of the input; with no label it is "a command"', () => {
    expect(line(bash('TOKEN=abc123 curl -H "x: secret"', 'curl'))).toBe('Ran curl')
    expect(line(bash('TOKEN=abc123 curl', null))).toBe('Ran a command')
    expect(line(bash('x', { server: 'a', tool: 'b' }))).toBe('Ran a command')
  })

  it('a skill, an MCP call, a call with no label and one with no name', () => {
    expect(line(tool('Skill', { label: 'verify' }))).toBe('Used the skill verify')
    expect(line(tool('Skill'))).toBe('Used a skill')
    expect(line(tool('mcp__gh__list', { label: { server: 'gh', tool: 'list' } }))).toBe('Used gh · list')
    expect(line(tool('mcp__gh__list'))).toBe('Used mcp__gh__list')
    expect(line(tool(null))).toBe('Used a tool')
    expect(line(tool(null, { orphan: true }))).toBe('result of an earlier call')
  })

  it('a running step says "Running", whatever the tool', () => {
    const now = { result: null }
    expect(line(bash('npm test', 'npm', now), 'running')).toBe('Running npm')
    expect(line(bash('x', null, now), 'running')).toBe('Running a command')
    expect(line(read('/a/cart.js', now), 'running')).toBe('Running: read cart.js')
    expect(line(tool('Grep', now), 'running')).toBe('Running: search')
    expect(line(tool('WebFetch', now), 'running')).toBe('Running: WebFetch')
    expect(line(tool('Skill', { ...now, label: 'verify' }), 'running')).toBe('Running: the skill verify')
  })

  it.each([
    ['not JSON', 'file_path: /a/cart.js'],
    ['a path that is no text', json({ file_path: { a: 1 } })],
    ['an empty path', json({ file_path: '/' })],
    ['a list', '[]'],
    ['null', 'null'],
    ['nothing', null],
    ['a path cut in two', '{\n  "file_path": "/a/ca'],
    ['a path inside a text of the input only', `{\n  "content": ${JSON.stringify('{\n  "file_path": "/secret/x.js"\n}')},\n  "fi`],
  ])('a path that cannot be read (%s) is "a file"', (_what, input) => {
    expect(line(tool('Read', { input }))).toBe('Read a file')
    expect(line(tool('Edit', { input }))).toBe('Edited a file')
  })

  it('a path before the cut, and one with a hidden character as the server writes it, are still read', () => {
    expect(line(tool('Edit', { input: '{\n  "file_path": "/a/b/cart.js",\n  "new_string": "long te' }))).toBe('Edited cart.js')
    expect(line(tool('Read', { input: '{\n  "file_path": "/a/b/evil\\u{202e}gpj.js"\n}' }))).toBe('Read evil\\u{202e}gpj.js')
    expect(line(tool('Read', { input: '{\n  "file_path": "C:\\\\secret\\\\evil\\u{202e}.js"\n}' }))).toBe('Read evil\\u{202e}.js')
  })
})

describe('the state of a step', () => {
  it('failed, finished, running only while the session works, else no result', () => {
    expect(stepState(tool('Bash'), true)).toBe('finished')
    expect(stepState(tool('Bash', { result: '' }), true)).toBe('finished')
    expect(stepState(tool('Bash', { is_error: true }), false)).toBe('failed')
    expect(stepState(tool('Bash', { result: null }), true)).toBe('running')
    expect(stepState(tool('Bash', { result: null }), false)).toBe('no result')
    expect(stepState(tool('Bash', { result: undefined }), false)).toBe('no result')
  })
})

describe('the words of a group', () => {
  it('counts different files, and calls for the rest, in the order they came', () => {
    expect(summary([read('/a/b/cart.js'), read('/a/c.js'), read('/a/b/cart.js'), bash('git status', 'git')])).toBe('Read 2 files, ran 1 command')
    expect(summary([read('/a/cart.js'), read('/b/cart.js')])).toBe('Read 2 files') // the same name in two folders
    expect(summary([bash('a', 'a'), bash('b', 'b'), tool('Write', { input: json({ file_path: 'x' }) }), tool('Edit', { input: json({ file_path: 'x' }) })])).toBe('Ran 2 commands, edited 1 file')
    expect(summary([tool('Grep'), tool('Glob'), tool('Skill', { label: 'a' }), tool('mcp__x__y'), tool('Other'), tool(null, { orphan: true })])).toBe('Searched 2 times, used 4 tools')
    expect(summary([tool(null, { orphan: true }), tool('Grep')])).toBe('Used 1 tool, searched 1 time')
  })

  it('a call whose path cannot be read counts as one file', () => {
    expect(summary([read('/a.js'), tool('Read', { input: 'cut' }), tool('Read', { input: 'cut' })])).toBe('Read 3 files')
  })
})

describe('the groups', () => {
  it('two or more finished steps in a row are a group; one alone is not', () => {
    expect(shape([read('/a'), read('/b'), read('/c')])).toEqual([[0, 1, 2]])
    expect(shape([read('/a')])).toEqual([0])
    expect(shape([])).toEqual([])
  })

  it('a failed or unfinished step, a text, a message and a reply stand alone and part the groups', () => {
    const failed = () => bash('x', 'x', { is_error: true })
    expect(shape([read('/a'), failed(), read('/b'), read('/c')])).toEqual([0, 1, [2, 3]])
    expect(shape([read('/a'), read('/b'), bash('x', 'x', { result: null }), read('/c'), read('/d')])).toEqual([[0, 1], 2, [3, 4]])
    for (const kind of ['user', 'reply', 'note', 'assistant']) expect(shape([read('/a'), text(kind), read('/b')])).toEqual([0, 1, 2])
  })

  it('a sub-agent\'s call and a todo list that can be read stand alone; a TodoWrite that cannot be read is a step as any other', () => {
    const todo = (input) => tool('TodoWrite', { input })
    expect(shape([read('/a'), tool('Agent'), read('/b'), tool('Task'), read('/c')])).toEqual([0, 1, 2, 3, 4])
    expect(shape([read('/a'), todo(json({ todos: [{ content: 'a', status: 'pending' }] })), read('/b')])).toEqual([0, 1, 2])
    expect(shape([read('/a'), todo('cut'), read('/b')])).toEqual([[0, 1, 2]])
  })

  it('other records between two finished steps stay inside the group; before and after it they stand alone', () => {
    expect(shape([skipped(), read('/a'), skipped(), skipped(), read('/b'), skipped(), text()])).toEqual([0, [1, 2, 3, 4], 5, 6])
    expect(shape([read('/a'), skipped(), text(), read('/b')])).toEqual([0, 1, 2, 3])
    const [group] = groupSteps([read('/a'), skipped(), read('/b')])
    expect(group.steps).toHaveLength(2) // the records are in the group, not among its steps
  })

  it('the key of a group stays when a step joins at its end and when older ones come in front (their `k` is newer)', () => {
    const [a, b, c, older] = [read('/a'), read('/b'), read('/c'), read('/older')]
    const { key } = groupSteps([a, b])[0]
    expect(groupSteps([a, b, c])[0].key).toBe(key)
    expect(groupSteps([older, a, b, c])[0].key).toBe(key)
  })

  it('2,000 steps are grouped and put in words quickly', () => {
    const big = Array.from({ length: 2000 }, (_, i) => tool('Write', { input: json({ content: 'x\n'.repeat(4000), file_path: `/a/${i}` }) }))
    const from = performance.now()
    const [group] = groupSteps(big)
    expect(summary(group.steps)).toBe('Edited 2000 files')
    expect(performance.now() - from).toBeLessThan(1000)
  })
})

describe('the runs of automatic messages (T156)', () => {
  const auto = () => text('auto')

  it('one or more in a row are a line of their own; other records between them go along, those around it do not', () => {
    expect(shape([auto()])).toEqual([[0]])
    expect(shape([text('user'), skipped(), auto(), skipped(), skipped(), auto(), skipped(), text(), auto()])).toEqual([0, 1, [2, 3, 4, 5], 6, 7, [8]])
    const [run] = groupSteps([auto(), skipped(), auto()])
    expect(run.autos).toHaveLength(2) // the records are in the line, not in its number
    expect(run.steps).toBeUndefined()
  })

  it('end a line of steps and start none: no step is lost and none is counted twice', () => {
    expect(shape([read('/a'), read('/b'), auto(), read('/c'), read('/d')])).toEqual([[0, 1], [2], [3, 4]])
    expect(shape([read('/a'), skipped(), auto(), skipped(), read('/b')])).toEqual([0, 1, [2], 3, 4])
  })

  it('are parted by everything that is seen', () => {
    expect(shape([auto(), bash('x', 'x', { is_error: true }), auto()])).toEqual([[0], 1, [2]])
    for (const kind of ['user', 'reply', 'note', 'assistant']) expect(shape([auto(), text(kind), auto()])).toEqual([[0], 1, [2]])
  })

  it('keep their key when one joins at the end and when older ones come in front', () => {
    const [a, b, older] = [auto(), auto(), auto()]
    const { key } = groupSteps([a])[0]
    expect(groupSteps([a, b])[0].key).toBe(key)
    expect(groupSteps([older, a, b])[0].key).toBe(key)
  })
})

describe('the brain chat: answers to automatic messages fold too (T161, FR-157)', () => {
  const auto = () => text('auto')
  const running = () => tool('Bash', { label: 'npm', input: 'npm test', result: null })
  /** The lines with `brain` on: an entry by its place, a line by the places of its entries, and a turn as `{turn, kept}`. */
  const brainShape = (entries, working = false) => {
    const at = (e) => entries.indexOf(e)
    return groupSteps(entries, { brain: true, working }).map((x) => {
      if (x.entry) return at(x.entry)
      if (x.turn) return { turn: x.entries.map(at), kept: x.kept.map(at), words: turnWords(x) }
      return x.entries.map(at)
    })
  }

  it('an automatic turn is one line with its answers and steps; the owner\'s turn after it is not folded (SC 1)', () => {
    const list = [auto(), auto(), text(), read('/a'), bash('ls', 'ls'), text('user'), text()]
    expect(brainShape(list)).toEqual([{ turn: [0, 1, 2, 3, 4], kept: [], words: '2 automatic updates · 1 answer · 2 steps' }, 5, 6])
  })

  it('with `brain` off the lines are today\'s (SC 2)', () => {
    const list = [auto(), auto(), text(), read('/a'), bash('ls', 'ls'), text('user'), text()]
    expect(groupSteps(list, { brain: false })).toEqual(groupSteps(list))
    expect(shape(list)).toEqual([[0, 1], 2, [3, 4], 5, 6])
  })

  it('the newest text of the conversation stays in view under its line; the line counts the rest (SC 3)', () => {
    const list = [auto(), text(), read('/a'), text()]
    expect(brainShape(list)).toEqual([{ turn: [0, 1, 2, 3], kept: [3], words: '1 automatic update · 1 answer · 1 step' }])
    const later = [...list, auto(), text()]
    expect(brainShape(later)).toEqual([{ turn: [0, 1, 2, 3, 4, 5], kept: [5], words: '2 automatic updates · 2 answers · 1 step' }])
  })

  it('a running step stays in view while the session works; with no work it is a step of the line (SC 4)', () => {
    const list = [auto(), read('/a'), running()]
    expect(brainShape(list, true)).toEqual([{ turn: [0, 1, 2], kept: [2], words: '1 automatic update · 1 step' }])
    expect(brainShape(list, false)).toEqual([{ turn: [0, 1, 2], kept: [], words: '1 automatic update · 2 steps' }])
  })

  it('a note ends the turn and is never folded (SC 5)', () => {
    expect(brainShape([auto(), text('note'), text()])).toEqual([{ turn: [0], kept: [], words: '1 automatic update' }, 1, 2])
    for (const kind of ['user', 'reply']) expect(brainShape([auto(), text(), text(kind), text()])).toEqual([{ turn: [0, 1], kept: [], words: '1 automatic update · 1 answer' }, 2, 3])
  })

  it('only automatic messages: the line reads as T156\'s; a turn with steps only names no answers', () => {
    expect(brainShape([auto(), skipped(), auto()])).toEqual([{ turn: [0, 1, 2], kept: [], words: '2 automatic updates' }])
    expect(brainShape([auto(), read('/a'), read('/b'), text('user')])).toEqual([{ turn: [0, 1, 2], kept: [], words: '1 automatic update · 2 steps' }, 3])
  })

  it('records of other kinds go along and do not end the turn; what comes before the first automatic message is as today', () => {
    const odd = { kind: 'new-kind', k: ++n }
    const list = [text('user'), read('/a'), read('/b'), text(), auto(), odd, skipped(), text(), text('user'), text()]
    expect(brainShape(list)).toEqual([0, [1, 2], 3, { turn: [4, 5, 6, 7], kept: [], words: '1 automatic update · 1 answer' }, 8, 9])
  })

  it('opened, a turn has its own lines: messages and texts alone, finished steps in a row as one line (T152)', () => {
    const list = [auto(), read('/a'), read('/b'), text(), auto(), running(), text()]
    const [turn] = groupSteps(list, { brain: true, working: true })
    const at = (e) => list.indexOf(e)
    expect(turn.inner.map((x) => (x.entry ? at(x.entry) : x.entries.map(at)))).toEqual([0, [1, 2], 3, 4, 5, 6])
    expect(turn.inner[1].steps).toHaveLength(2)
  })

  it('the key is the first automatic message\'s: it stays when answers join and when older entries come in front', () => {
    const [a, b, c, older] = [auto(), text(), read('/a'), auto()]
    const { key } = groupSteps([a, b], { brain: true })[0]
    expect(groupSteps([a, b, c, auto(), text()], { brain: true })[0].key).toBe(key)
    expect(groupSteps([older, a, b], { brain: true })[0].key).toBe(key)
    expect(groupSteps([older, a, b], { brain: true })[0].autos).toHaveLength(2)
  })
})
