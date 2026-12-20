import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { describe, expect, it } from 'vitest'
import { nav, open, viewIs } from './test/pages.js'

// T176: layout fixes of the UX scan (UX-01, 03, 15, 16, 17, 19). jsdom applies no CSS, so these pin the rules themselves.
const read = (file) => readFileSync(resolve(process.cwd(), `src/${file}`), 'utf8')
const app = read('app.css')
const watch = read('watch.css')
const escape = (s) => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
/** Every body of a rule whose selector list holds `selector` exactly, in file order. */
const rules = (css, selector) => [...css.matchAll(new RegExp(`(?:^|[\\n{,]\\s*)${escape(selector)}\\s*(?:,[^{]*)?\\{([^}]*)\\}`, 'g'))].map((m) => m[1])
const last = (css, selector) => rules(css, selector).at(-1) ?? ''

describe('top bar (UX-01, UX-03)', () => {
  it('UX-01: no rule takes the Note button off the right edge when a scope line comes before it', () => {
    expect(app).not.toContain('.topbar-scope + .note-control')
    expect(last(app, '.note-control')).toContain('margin-left: auto')
  })

  it('UX-03: at phone width the status chips wrap instead of a cut row that scrolls sideways', () => {
    const phone = app.match(/@media \(max-width: 39\.999rem\) \{ \.status-chips \{([^}]*)\}/)?.[1] ?? ''
    expect(phone).toContain('flex-wrap: wrap')
    expect(phone).toContain('overflow-x: visible')
    expect(phone).toContain('gap: var(--space-1)') // with smaller gaps and padding the four chips take two rows, not three
    const chip = app.match(/@media \(max-width: 39\.999rem\) \{ \.status-chips \{[^}]*\} \.status-chips \.status-chip \{([^}]*)\}/)?.[1] ?? ''
    expect(chip).toContain('padding: 0 var(--space-2)')
    expect(chip).toContain('order: 0') // all chips are in view once they wrap: the long ingest chip goes last so the short ones share a row
    expect(app).toMatch(/\.status-chips \.status-ingest \{ order: 1; \}/)
    // only a chip that is a button is a 44 px touch target; a text chip keeps its own height
    expect(app).toContain('.status-chips button.status-chip { height: 44px; }')
    expect(app).not.toContain('.status-chips .status-chip { height: 44px; }')
  })
})

describe('Usage (UX-15, UX-16)', () => {
  it('UX-15: a strip of four tiles has 4, 2 or 1 columns, never 3 with a lone tile', () => {
    const four = last(app, '.kpi-strip:has(> :nth-child(4):last-child)')
    expect(four).toMatch(/grid-template-columns:[^;]*47\.5rem[^;]*23\.75rem/)
  })

  it('UX-16: a model id in By model stays on one line (the table scrolls in its frame when it is wider)', () => {
    const head = last(app, '.model-table th:first-child')
    expect(head).toContain('white-space: nowrap')
    expect(head).not.toContain('overflow-wrap: anywhere')
  })

  it('UX-16: a cost cell wraps at its spaces, so By tool fits its card', () => {
    expect(last(app, 'td.cost-cell')).toContain('white-space: normal')
  })

  it('UX-16: the model name in a session timeline card breaks only between words', () => {
    expect(last(app, '.timeline .feed-sub')).toContain('overflow-wrap: normal')
    // a narrow card puts the start time on its own line, so the title column keeps room for the whole model name
    expect(last(app, '.timeline .feed-head')).toContain('flex-wrap: wrap')
    expect(last(app, '.timeline .feed-title')).toContain('flex: 1 1 14rem')
    expect(last(app, '.timeline .feed-time')).toContain('margin-left: auto')
  })
})

describe('Watch (UX-17)', () => {
  it('the effectiveness table fits a desktop card: a smaller minimum width, tighter cells, a cost that wraps', () => {
    expect(last(watch, '.watch table')).toContain('min-width: 36rem')
    expect(last(watch, '.watch .table-frame th')).toContain('padding-inline: var(--space-2)')
    expect(last(watch, '.watch .table-frame td.cost-cell')).toContain('white-space: normal')
  })
})

describe('Live (UX-19)', () => {
  it('the attention badge wraps its whole text instead of an ellipsis', () => {
    const pill = last(app, '.live-pill')
    expect(pill).toContain('overflow-wrap: anywhere')
    expect(pill).not.toContain('text-overflow: ellipsis')
    expect(pill).not.toContain('white-space: nowrap')
  })
})
