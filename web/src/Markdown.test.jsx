import { render } from '@testing-library/react'
import { afterEach, describe, expect, it, vi } from 'vitest'
import Markdown from './Markdown.jsx'

// The reader of Claude's texts (T151, FR-151). Every text is untrusted: it becomes React text in a small set of elements, and no word of it is lost.
const draw = (text) => render(<Markdown text={text} />).container
const tags = (el) => [...new Set([...el.querySelectorAll('*')].map((e) => e.tagName.toLowerCase()))]
const all = (el, sel) => [...el.querySelectorAll(sel)].map((e) => e.textContent)
const HTML = 'script, img, iframe, svg, style, a, object, embed, link, form, input'

afterEach(() => {
  delete window.__pwned
})

describe('formatting (AC 3)', () => {
  it('headings are h3 to h6, so they stay under the panel heading', () => {
    const el = draw('# One\n## Two\n### Three\n#### Four\n##### Five\n###### Six')
    expect([...el.querySelectorAll('h1, h2, h3, h4, h5, h6')].map((h) => [h.tagName, h.textContent])).toEqual([['H3', 'One'], ['H4', 'Two'], ['H5', 'Three'], ['H6', 'Four'], ['H6', 'Five'], ['H6', 'Six']])
  })

  it('a # with no space, or with nothing after it, is text', () => {
    const el = draw('#define X\n\n#\n\n#42 is fixed')
    expect(el.querySelector('h3')).toBeNull()
    expect(all(el, 'p')).toEqual(['#define X', '#', '#42 is fixed'])
  })

  it('paragraphs are split at an empty line and keep their line breaks', () => {
    expect(all(draw('one\ntwo\n\nthree'), 'p')).toEqual(['one\ntwo', 'three'])
    expect(all(draw('one\r\ntwo\r\n\r\nthree'), 'p')).toEqual(['one\ntwo', 'three'])
  })

  it('plain lists, with each of the three marks', () => {
    for (const m of ['-', '*', '+']) expect(all(draw(`intro\n${m} a\n${m} b`), 'ul > li')).toEqual(['a', 'b'])
  })

  it('a numbered list keeps the numbers as written', () => {
    const el = draw('3. three\n4. four\n7. seven')
    expect(el.querySelector('ol')).toHaveAttribute('start', '3')
    expect(all(el, 'ol > li')).toEqual(['three', 'four', 'seven'])
    expect([...el.querySelectorAll('li')].map((li) => li.getAttribute('value'))).toEqual([null, null, '7']) // counted on from 3, and 7 is not next
  })

  it('a numbered list goes on after a code block between its items', () => {
    const el = draw('1. first\n```\nx\n```\n2. second')
    expect([...el.querySelectorAll('ol')].map((o) => o.getAttribute('start'))).toEqual(['1', '2'])
  })

  it('lists in a list: 2, 3 or 4 spaces, and a list of the other kind', () => {
    for (const pad of ['  ', '   ', '    ']) {
      const el = draw(`1. a\n${pad}- b\n${pad}${pad}- c\n${pad}- d\n2. e`)
      expect(el.querySelectorAll('ol'), pad).toHaveLength(1)
      expect(el.querySelector('ol').children, pad).toHaveLength(2)
      expect(all(el, 'ol > li > ul > li > ul > li'), pad).toEqual(['c'])
      expect(el.querySelector('ol > li > ul').children, pad).toHaveLength(2)
    }
  })

  it('an item holds a second paragraph and a code block with its own indent', () => {
    const li = draw('- a\n\n  more\n  ```js\n  if (x) {\n    y()\n  }\n  ```\n- b').querySelectorAll('ul > li')
    expect(li).toHaveLength(2)
    expect(all(li[0], 'p')).toEqual(['a', 'more'])
    expect(li[0].querySelector('pre').textContent).toBe('if (x) {\n  y()\n}')
  })

  it('a number that only starts a line of a paragraph makes no list', () => {
    const el = draw('It was made in\n1986. A good year.')
    expect(el.querySelector('ol')).toBeNull()
    expect(el.textContent).toBe('It was made in\n1986. A good year.')
  })

  it('bold, italic, both, and marks inside each other', () => {
    const el = draw('**b** *i* _u_ ***x*** **a *c* d** **PR**s **重要**です')
    expect(all(el, 'strong')).toEqual(['b', 'x', 'a c d', 'PR', '重要'])
    expect(all(el, 'em')).toEqual(['i', 'u', 'x', 'c'])
    expect(el.textContent).toBe('b i u x a c d PRs 重要です')
    expect(all(draw('**GET**/**POST**'), 'strong')).toEqual(['GET', 'POST'])
    expect(all(draw('**a *b***'), 'strong > em')).toEqual(['b'])
  })

  it('quotes hold blocks too', () => {
    const el = draw('> one\n> - two\n>\n> > three\n\nafter')
    expect(all(el, 'blockquote > p')).toEqual(['one', 'three'])
    expect(all(el, 'blockquote li')).toEqual(['two'])
    expect(all(el, 'blockquote blockquote p')).toEqual(['three'])
    expect(el.querySelector('.md > p').textContent).toBe('after')
  })

  it('a simple table, with marks and an escaped bar in its cells', () => {
    const el = draw('before\n| Name | Is |\n|:---|---:|\n| `a` | **b** |\n| c \\| d | e |\n\nafter')
    expect(all(el, 'thead th')).toEqual(['Name', 'Is'])
    expect([...el.querySelectorAll('tbody tr')].map((tr) => all(tr, 'td'))).toEqual([['a', 'b'], ['c | d', 'e']])
    expect(el.querySelector('td code')).not.toBeNull()
    expect(el.querySelector('td strong')).not.toBeNull()
    expect(all(el, 'p')).toEqual(['before', 'after'])
  })

  it('a line with a bar and no line of dashes under it is text', () => {
    const el = draw('a | b\nc | d')
    expect(el.querySelector('table')).toBeNull()
    expect(el.textContent).toBe('a | b\nc | d')
  })

  it('inline code is exact; a longer fence holds a backtick', () => {
    const el = draw('run `npm  test -- **x** <b>` or `` a`b ``')
    expect(all(el, 'code')).toEqual(['npm  test -- **x** <b>', 'a`b'])
    expect(el.querySelector('strong')).toBeNull()
  })

  it('a code block is exact, can take the focus, and its language name is not part of the code', () => {
    const code = '  first **line**\n\n\tsecond # no heading\n- no list   '
    for (const fence of ['```', '~~~~']) {
      const el = draw(`x\n${fence}js\n${code}\n${fence}\ny`)
      const pre = el.querySelector('pre')
      expect(pre.textContent).toBe(code)
      expect(pre).toHaveAttribute('tabindex', '0')
      expect(pre).toHaveAccessibleName('Code, js')
      expect(all(el, 'p')).toEqual(['x', 'y'])
    }
  })

  it('a code block is named by its language only, however long its first line is; the whole line is shown above it', () => {
    for (const [info, name] of [['python title="x" and more', 'Code, python'], ['c++', 'Code, c++'], ['x'.repeat(16_000), 'Code'], ['<b>', 'Code'], ['', 'Code']]) {
      const el = draw(`\`\`\`${info}\ncode\n\`\`\``)
      expect(el.querySelector('pre')).toHaveAccessibleName(name)
      expect(el.textContent).toBe(`${info}code`)
    }
  })

  it('a line that starts with code between three backticks is a paragraph, not the start of a code block', () => {
    const el = draw('```foo``` is code\n\nafter')
    expect(el.querySelector('pre')).toBeNull()
    expect(all(el, 'p')).toEqual(['foo is code', 'after'])
  })

  it('code of spaces only keeps its spaces', () => {
    expect(all(draw('a `   ` b'), 'code')).toEqual(['   '])
  })

  it('a table can take the focus', () => {
    const frame = draw('|a|b|\n|-|-|\n|c|d|').querySelector('table').parentElement
    expect(frame).toHaveAttribute('tabindex', '0')
    expect(frame).toHaveAccessibleName('Table')
  })
})

describe('no text is lost (AC 4)', () => {
  it('an open code block: the rest is code', () => {
    const el = draw('look\n```js\nconst a = 1\n\n# not a heading')
    expect(el.querySelector('pre').textContent).toBe('const a = 1\n\n# not a heading')
    expect(el.querySelector('h3')).toBeNull()
  })

  it('a text cut at 16,000 characters inside a code block', () => {
    const text = `# Title\n\`\`\`\n${'line of code\n'.repeat(2000)}`.slice(0, 16_000)
    const el = draw(text)
    expect(el.querySelector('h3')).toHaveTextContent('Title')
    expect(el.querySelector('pre').textContent).toBe(text.slice('# Title\n```\n'.length))
  })

  it('words on the line of an opening fence are shown', () => {
    expect(draw('```only words here').textContent).toContain('only words here')
  })

  it.each(['**bold with no end', 'a *b', '`code with no end', '[words](https://example.com', '[words', '![a](', 'a ** b ** c', '****', '__init__ and __main__', '-', '>', '|', '# ', '\\*not italic\\*', 'C:\\new\\*.txt'])('%j is shown as written', (text) => {
    const el = draw(text)
    if (!['-', '>'].includes(text)) expect(el.textContent).toBe(text.trimEnd())
    expect(el.querySelector('strong, em, code')).toBeNull()
  })

  it('a table with a missing cell and one with a cell too many', () => {
    const el = draw('| a | b |\n|---|---|\n| c |\n| d | e | f |\n| cut he')
    expect([...el.querySelectorAll('tbody tr')].map((tr) => all(tr, 'td'))).toEqual([['c'], ['d', 'e', 'f'], ['cut he']])
  })

  it('an empty text, and one of spaces only, draw nothing and break nothing', () => {
    for (const text of ['', '   ', '\n\n', '\r\n']) expect(draw(text).textContent).toBe('')
  })

  it.each(['snake_case_name', 'tên_biến_này', '2 * 3 * 4', '2*3*4', 'src/**/*.js', 'src/**/*.js and lib/**/*.ts', '**/*.js, **/*.ts', '*.js, *.ts', 'f(*args, **kwargs)', '\\u{202e}abc\\u{200b}', 'C:\\a\\b', 'https://example.com/_a_/b?x=_y_&z=*q*', 'مرحبا بالعالم', 'שלום', '👩‍👩‍👧 🇻🇳', '日本語の入力'])('%j is shown unchanged, with no mark read from it', (text) => {
    const el = draw(text)
    expect(el.textContent).toBe(text)
    expect(tags(el)).toEqual(['div', 'p'])
  })

  it('a bold address keeps its marks outside the address', () => {
    const el = draw('**https://example.com/a_b_c**')
    expect(all(el, 'strong')).toEqual(['https://example.com/a_b_c'])
  })
})

describe('untrusted text (AC 5, AC 6)', () => {
  const BAD = ['<script>window.__pwned=1</script>', '<img src=x onerror="window.__pwned=1">', '<svg onload="window.__pwned=1"></svg>', '<iframe src="javascript:window.__pwned=1"></iframe>', '<style>*{display:none}</style>', '<a href="javascript:window.__pwned=1">x</a>']
  const PLACES = {
    paragraph: (b) => b,
    'code block': (b) => `\`\`\`html\n${b}\n\`\`\``,
    'fence line': (b) => `\`\`\`${b}\ncode\n\`\`\``,
    'inline code': (b) => `\`${b}\``,
    'table cell': (b) => `| a | b |\n|---|---|\n| ${b} | c |`,
    heading: (b) => `# ${b}`,
    'list item': (b) => `- ${b}`,
    quote: (b) => `> ${b}`,
    'link words': (b) => `[${b}](https://example.com)`,
    'link address': (b) => `[a](${b})`,
    'image words': (b) => `![${b}](x.png)`,
  }
  it.each(Object.entries(PLACES))('HTML in a %s stays visible text', (_, place) => {
    for (const bad of BAD) {
      const el = draw(place(bad))
      expect(el.textContent).toContain(bad)
      expect(el.querySelector(HTML)).toBeNull()
      expect(window.__pwned).toBeUndefined()
    }
  })

  it.each([
    ['[a](javascript:alert(1))', 'a (javascript:alert(1))'],
    ['[a](data:text/html,x)', 'a (data:text/html,x)'],
    ['[a](https://example.com)', 'a (https://example.com)'],
    ['[a](https://example.com/x_(y)_z "a title")', 'a (https://example.com/x_(y)_z "a title")'],
    ['![a](https://example.com/p.png)', 'a (https://example.com/p.png)'],
    ['Wow![a](b)', 'Wow!a (b)'],
    ['see ![a](b) and (![c](d))', 'see a (b) and (c (d))'],
    ['see https://example.com/p_q_r.', 'see https://example.com/p_q_r.'],
    ['<https://example.com>', '<https://example.com>'],
    ['[**b**](https://example.com/_i_)', 'b (https://example.com/_i_)'],
  ])('%s shows its words and whole address as text, not clickable', (text, shown) => {
    const el = draw(text)
    expect(el.textContent).toBe(shown)
    expect(el.querySelector(HTML)).toBeNull()
    expect(el.querySelector('[href], [src], [style], [onclick]')).toBeNull()
  })

  it('only the elements of this small set are ever made, and none has a style or an address', () => {
    const el = draw('# a\n## b\n### c\n#### d\n\n**x** *y* `z` [l](u)\n\n- i\n\n1. j\n\n> q\n\n|t|u|\n|-|-|\n|v|w|\n\n```sh\ncode\n```')
    const SET = ['blockquote', 'code', 'div', 'em', 'h3', 'h4', 'h5', 'h6', 'li', 'ol', 'p', 'pre', 'span', 'strong', 'table', 'tbody', 'td', 'th', 'thead', 'tr', 'ul']
    expect(tags(el).sort()).toEqual(SET)
    expect([...new Set([...el.querySelectorAll('*')].flatMap((e) => e.getAttributeNames()))].sort()).toEqual(['aria-label', 'class', 'role', 'scope', 'start', 'tabindex'])
  })
})

describe('speed and depth (AC 8)', () => {
  const N = 16_000
  const fill = (s) => s.repeat(Math.ceil(N / s.length)).slice(0, N)
  const growing = (mark) => {
    let out = ''
    for (let i = 0; out.length < N; i += 1) out += `${'  '.repeat(i)}${mark}x\n`
    return out.slice(0, N)
  }
  const CASES = {
    ...Object.fromEntries(['*', '_', '`', '[', ']', '(', '>', '|', '#', '-', '~', '\\', '!', ' ', '\n', 'a'].map((c) => [`${JSON.stringify(c)} only`, fill(c)])),
    ...Object.fromEntries(['- ', '1. ', '> ', '> - ', '* ', '*a ', '*a* ', '**a ', '**a** ', '_a ', '`a ', '`a``b', '[a](', '[](', '](', '![a](b)', '[a]', '[[a](b)', '***a ', 'a*b_c`', '\\*', 'https://', 'a\n\n', '- a\n', '-\n', '> a\n', '|a\n|-\n', '#\n', '```\n', '1. a\n\n'].map((s) => [`${JSON.stringify(s)} again and again`, fill(s)])),
    'lists at growing depth': growing('- '),
    'numbered lists at growing depth': growing('1. '),
    'backtick runs that all differ': Array.from({ length: 178 }, (_, i) => '`'.repeat(i + 1)).join(' ').slice(0, N),
    'a wide table with many short rows': `${'|a'.repeat(1500)}\n${'|-'.repeat(1500)}\n${'|\n'.repeat(5000)}`.slice(0, N),
    'a line of spaces and a hash': `# a${' '.repeat(N - 4)}#`,
    'a dash line that is no table': `a|b\n${'-'.repeat(N - 5)}x`,
    'opening then closing': `${'['.repeat(N / 4)}${'](b)'.repeat(N / 4)}`.slice(0, N),
  }
  /** The deepest nesting of `sel` elements. */
  const depth = (el, sel) => {
    const walk = (e) => (e.matches(sel) ? 1 : 0) + Math.max(0, ...[...e.children].map(walk))
    return walk(el)
  }
  it.each(Object.entries(CASES))('16,000 characters, %s: read under 1 s, at most 10 deep', (_, text) => {
    // The reading, again only when it was slow: the time of jsdom and of React's development build for thousands of elements is not the page's. Drawing was timed in a real browser (TASK_REVIEW_T151).
    const read = () => {
      const t0 = performance.now()
      Markdown.type({ text })
      return performance.now() - t0
    }
    expect([1, 2, 3].some(() => read() < 1000)).toBe(true)
    const el = draw(text)
    expect(depth(el, 'ul, ol, blockquote')).toBeLessThanOrEqual(10)
    expect(depth(el, 'ul, ol, blockquote, strong, em')).toBeLessThanOrEqual(10)
  })

  it('a text that did not change is not read again', () => {
    const text = { replace: vi.fn((...args) => 'same **text**'.replace(...args)) } // stands for the string: `replace` is the first step of a reading
    const view = render(<Markdown text={text} />)
    view.rerender(<Markdown text={text} />)
    expect(view.container.querySelector('strong')).toHaveTextContent('text')
    expect(text.replace).toHaveBeenCalledTimes(1)
  })

  it('at the limit the rest is one paragraph, also over a line that looks like a list', () => {
    const deep = draw(`${'> '.repeat(10)}one\n${'> '.repeat(10)}1. two\n${'> '.repeat(10)}- three`)
    expect(all(deep, 'p')).toEqual(['one\n1. two\n- three'])
  })

  it('text deeper than the limit is drawn flat, with all its words', () => {
    const el = draw(Array.from({ length: 30 }, (_, i) => `${'  '.repeat(i)}- word${i}`).join('\n'))
    for (let i = 0; i < 30; i += 1) expect(el.textContent).toContain(`word${i}`)
    expect(draw(`${'> '.repeat(40)}end`).textContent).toContain('end')
  })
})
