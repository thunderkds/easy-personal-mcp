import { createElement as h, memo } from 'react'

// The formatting of Claude's texts (T151, FR-151): headings, lists, quotes, simple tables, code, bold and italic, drawn as React elements. The text is untrusted
// (it can come from a web page, a file or another program): it only ever becomes React text inside the fixed elements below, with no address, style or HTML.
// What is not read as a mark stays as written, so no word is lost. `__x__` is no mark on purpose: in these texts it is nearly always a name such as `__init__`.
// Every reader here goes over the text a fixed number of times, also for a text made to be slow.
const MAX_DEPTH = 10 // lists, quotes, bold and italic inside each other; deeper text is drawn flat

const blank = (line) => line.trim() === ''
/** The width of the spaces before the text; a tab counts as 4. */
const indentOf = (line) => /^[ \t]*/.exec(line)[0].replaceAll('\t', '    ').length
/** The line without its first `n` columns of space, or without all its space when it has less. */
function dedent(line, n) {
  let i = 0
  for (let left = n; left > 0 && (line[i] === ' ' || line[i] === '\t'); i += 1) left -= line[i] === '\t' ? 4 : 1
  return line.slice(i)
}

/** The opening line of a code block: its fence, the words after it, and the language among them for the spoken name. */
function fenceOf(line) {
  const m = /^[ \t]*(`{3,}|~{3,})(.*)$/.exec(line)
  return m && !(m[1][0] === '`' && m[2].includes('`')) ? { mark: m[1], info: m[2].trim(), name: /^[\w+#.-]{1,20}(?!\S)/.exec(m[2].trim())?.[0] } : null
}
const closes = (line, mark) => line.trim().length >= mark.length && line.trim() === mark[0].repeat(line.trim().length)
const headingOf = (line) => /^ {0,3}(#{1,6})[ \t]+(\S.*)$/.exec(line)
const isQuote = (line) => /^ {0,3}>/.test(line)

/** The first line of a list item: `number` is null in a plain list; `column` is where its text starts. */
function itemOf(line) {
  const m = /^([ \t]*)([-*+]|\d{1,9}[.)])(?:([ \t]+)(\S.*)|[ \t]*)$/.exec(line)
  if (!m) return null
  const base = indentOf(line)
  return { base, number: /\d/.test(m[2]) ? parseInt(m[2], 10) : null, column: base + m[2].length + (m[3]?.length ?? 1), text: m[4] ?? '' }
}

/** The cells of a table line. `\|` is a bar inside a cell. */
const cellsOf = (line) =>
  line
    .trim()
    .replace(/^\|/, '')
    .replace(/(?<!\\)\|$/, '')
    .split(/(?<!\\)\|/)
    .map((c) => c.replaceAll('\\|', '|').trim())
/** A table starts at a line with a bar, over a line of dashes with as many cells. */
function isTable(lines, i) {
  const under = lines[i + 1]
  if (under === undefined || !lines[i].includes('|') || !under.includes('|') || !/^[ \t|:-]+$/.test(under)) return false
  const dashes = cellsOf(under)
  return dashes.every((c) => /^:?-+:?$/.test(c)) && dashes.length === cellsOf(lines[i]).length
}

/** Does this line end the paragraph before it? A numbered item does so only as number 1: "in\n1986. A good year" is prose. */
function starts(lines, i, depth) {
  const line = lines[i]
  if (blank(line) || fenceOf(line) || headingOf(line) || isTable(lines, i)) return true
  if (depth >= MAX_DEPTH) return false
  const item = itemOf(line)
  return isQuote(line) || (item !== null && item.text !== '' && (item.number === null || item.number === 1))
}

/** The list that starts at line `i`: its element and the line after it. */
function readList(lines, i, depth) {
  const ordered = itemOf(lines[i]).number !== null
  const items = []
  let at = i
  for (let item = itemOf(lines[at]); item && (item.number !== null) === ordered; item = at < lines.length ? itemOf(lines[at]) : null) {
    const body = [item.text]
    let open = fenceOf(item.text)?.mark // inside a code block every line belongs to the item
    let step = null // the indent of the item's own lines: what they have, at most its text column
    for (at += 1; at < lines.length; at += 1) {
      const line = lines[at]
      if (open) {
        if (closes(line, open)) open = undefined
      } else if (!blank(line)) {
        const indent = indentOf(line)
        if (indent < item.base + 2) break
        step ??= Math.min(item.column, indent)
        open = fenceOf(line)?.mark
      }
      body.push(dedent(line, step ?? item.column))
    }
    const jump = items.length > 0 && item.number > items.at(-1).number + 1 // 4, 7: the number as written
    items.push({ number: item.number, el: h('li', jump ? { value: item.number } : null, ...readBlocks(body, depth + 1)) })
  }
  return [h(ordered ? 'ol' : 'ul', ordered ? { start: items[0].number } : null, ...items.map((x) => x.el)), at]
}

/** The lines as a list of elements. */
function readBlocks(lines, depth) {
  const out = []
  const inline = (text) => readInline(text, MAX_DEPTH - depth)
  let i = 0
  while (i < lines.length) {
    const line = lines[i]
    const from = i
    i += 1
    const fence = fenceOf(line)
    const heading = headingOf(line)
    if (blank(line)) continue
    if (fence) {
      while (i < lines.length && !closes(lines[i], fence.mark)) i += 1
      const code = lines.slice(from + 1, i).map((l) => dedent(l, indentOf(line)))
      i += 1 // the closing fence; a block that is not closed goes to the end
      out.push(
        <div className="md-code">
          {fence.info && <span className="md-lang">{fence.info}</span>}
          <pre role="group" tabIndex={0} aria-label={fence.name ? `Code, ${fence.name}` : 'Code'}>
            <code>{code.join('\n')}</code>
          </pre>
        </div>,
      )
    } else if (heading) {
      out.push(h(`h${Math.min(heading[1].length + 2, 6)}`, null, ...inline(heading[2].trimEnd())))
    } else if (isTable(lines, from)) {
      for (i += 1; i < lines.length && lines[i].includes('|') && !fenceOf(lines[i]); ) i += 1
      const row = (l, tag, props) => h('tr', null, ...cellsOf(l).map((c) => h(tag, props, ...inline(c)))) // only the cells that are there: filling up could make millions
      out.push(
        <div className="md-table" role="group" tabIndex={0} aria-label="Table">
          <table>
            <thead>{row(line, 'th', { scope: 'col' })}</thead>
            {h('tbody', null, ...lines.slice(from + 2, i).map((l) => row(l, 'td', null)))}
          </table>
        </div>,
      )
    } else if (depth < MAX_DEPTH && isQuote(line)) {
      while (i < lines.length && isQuote(lines[i])) i += 1
      out.push(h('blockquote', null, ...readBlocks(lines.slice(from, i).map((l) => l.replace(/^ {0,3}> ?/, '')), depth + 1)))
    } else if (depth < MAX_DEPTH && itemOf(line)) {
      const [list, next] = readList(lines, from, depth)
      out.push(list)
      i = next
    } else {
      while (i < lines.length && !starts(lines, i, depth)) i += 1
      out.push(h('p', null, ...inline(lines.slice(from, i).join('\n').trimEnd())))
    }
  }
  return out
}

/** The marks of a line in order: code, runs of `*` or `_`, and brackets. An escaped mark and a bare address are no marks: they stay as written. */
function marksOf(text) {
  const nextRun = new Map() // a run of backticks -> the next run of the same length
  const last = new Map()
  for (const m of [...text.matchAll(/`+/g)].reverse()) {
    nextRun.set(m.index, last.get(m[0].length))
    last.set(m[0].length, m.index)
  }
  const marks = []
  const re = /\\[\\`*_[\]!]|`+|https?:\/\/(?:(?!\*\*)[^\s`()[\]<>"|])*|\*+|_+|[[\]()]/g
  for (let m = re.exec(text); m; m = re.exec(text)) {
    const start = m.index
    let end = re.lastIndex
    const kind = m[0][0]
    if (kind === '\\') continue
    if (kind === 'h') {
      while (text[end - 1] === '*' || text[end - 1] === '_') end -= 1 // a mark that closes around the address
      re.lastIndex = end
    } else if (kind !== '`') marks.push({ kind, start, end })
    else if (nextRun.get(start) !== undefined) {
      const close = nextRun.get(start)
      marks.push({ kind, start, end: close + end - start, code: text.slice(end, close) })
      re.lastIndex = close + end - start
    }
  }
  // links and images: `[words](address)`. The `[` gets `link`, its `]` the mark that ends the address.
  const square = []
  const round = []
  marks.forEach((m, i) => {
    if (m.kind === '[') square.push(m)
    else if (m.kind === ']') m.open = square.pop()
    else if (m.kind === '(') round.push(i)
    else if (m.kind === ')' && round.length > 0) {
      const at = round.pop()
      const words = marks[at - 1]
      if (words?.kind !== ']' || !words.open || words.end !== marks[at].start || text.slice(marks[at].end, m.start).includes('\n')) return
      words.open.link = true
      words.to = i
    }
  })
  return marks
}

const isSpace = (c) => c === undefined || /\s/.test(c)
/** Can this run open or close bold (2 or 3 marks) or italic (1)? Never inside a word, a path such as `src/*.js` or a sum such as `2 * 3`. */
function sidesOf(text, { start, end }) {
  const one = end - start === 1
  const prev = text[start - 1]
  const next = text[end]
  const word = (c) => c !== undefined && (one ? /[\p{L}\p{N}]/u : /[A-Za-z0-9]/).test(c)
  return {
    opens: !isSpace(next) && next !== '/' && !word(prev) && !(one && (prev === '/' || next === '.')),
    closes: !isSpace(prev) && prev !== '/' && (!word(next) || (!one && /[A-Za-z]/.test(next))), // **PR**s
  }
}

/** The text of one block as strings and elements, at most `room` elements deep. */
function readInline(text, room) {
  const out = []
  const open = [] // the runs that wait for their end: {kind, size, at: their place in `out`}
  const marks = marksOf(text)
  let pos = 0
  const flush = (to) => to > pos && out.push(text.slice(pos, to))
  const close = (i) => {
    const { at, size } = open[i]
    const inside = out.splice(at).slice(1) // without the mark itself
    open.length = i
    out.push(size === 1 ? h('em', null, ...inside) : h('strong', null, ...(size === 3 ? [h('em', null, ...inside)] : inside)))
  }
  for (let i = 0; i < marks.length; i += 1) {
    const m = marks[i]
    if (m.code !== undefined) {
      flush(m.start)
      const padded = m.code.startsWith(' ') && m.code.endsWith(' ') && !blank(m.code)
      out.push(<code>{padded ? m.code.slice(1, -1) : m.code}</code>)
      pos = m.end
    } else if (m.link) {
      flush(m.start - (text[m.start - 1] === '!' && !/[\p{L}\p{N}\\]/u.test(text[m.start - 2] ?? '') ? 1 : 0)) // the ! of an image, not of "Wow![a](b)"
      pos = m.end
    } else if (m.to !== undefined) {
      flush(m.start)
      out.push(<span className="md-address">{` (${text.slice(m.end + 1, marks[m.to].start)})`}</span>)
      pos = marks[m.to].end
      i = m.to
    } else if ((m.kind === '*' && m.end - m.start <= 3) || (m.kind === '_' && m.end - m.start === 1)) {
      const side = sidesOf(text, m)
      if (!side.opens && !side.closes) continue // text, not a piece of its own
      let size = m.end - m.start
      flush(m.start)
      pos = m.end
      if (side.closes) {
        const same = open.findLastIndex((o) => o.kind === m.kind && o.size === size)
        if (same >= 0) {
          close(same)
          continue
        }
        for (let o = open.at(-1); o && o.kind === m.kind && o.size <= size; o = open.at(-1)) { // `**a *b***` ends two
          size -= o.size
          close(open.length - 1)
        }
      }
      if (size === 0) continue
      const deep = size === 3 ? 2 : 1
      if (side.opens && deep <= room) {
        while (open.reduce((n, o) => n + (o.size === 3 ? 2 : 1), deep) > room) open.shift() // the oldest open mark stays text
        open.push({ kind: m.kind, size, at: out.length })
      }
      out.push(m.kind.repeat(size))
    }
  }
  flush(text.length)
  return out
}

/** `memo`: a text that did not change is not read again. */
export default memo(function Markdown({ text }) {
  return h('div', { className: 'md' }, ...readBlocks(text.replace(/\r\n?/g, '\n').split('\n'), 0))
})
