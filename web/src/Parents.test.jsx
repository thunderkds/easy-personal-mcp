import { fireEvent, render, screen, waitFor } from '@testing-library/react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import LiveView from './LiveView.jsx'
import { nest } from './parents.js'
import { FakeEventSource, liveRow, liveServer, pastServer, snapshot, stream } from './test/liveStream.js'

// T195 (FR-166): a session that another session started is drawn under it, in Live and in Past, and says who started it.
beforeEach(() => {
  window.location.hash = '#secret-token'
  window.localStorage.clear()
  FakeEventSource.instances = []
  vi.stubGlobal('EventSource', FakeEventSource)
  vi.stubGlobal('fetch', liveServer())
})
afterEach(() => {
  vi.unstubAllGlobals()
})

const at = (sec) => new Date(Date.now() - sec * 1000).toISOString()
const waiting = { state: 'waiting', tool: 'AskUserQuestion', count: null, is_sidechain: false, since: 't', questions: ['Which?'] }
/** The rows as drawn: `>` before a nested one, then the id. */
const drawn = () => [...document.querySelectorAll('.live-session')].map((li) => (li.hasAttribute('data-nested') ? '>' : '') + li.querySelector('.live-id').textContent)
const from = (id, list = 'live') => document.getElementById(`${list}-row-${id}`).querySelector('.live-from')?.textContent ?? null
const mount = (sessions) => {
  render(<LiveView />)
  stream().emit('snapshot', snapshot(sessions))
}

describe('nest', () => {
  const run = (pairs, keep) => nest(pairs, (p) => p[0], (p) => p[1], keep).map((r) => (r.nested ? '>' : '') + String(r.e[0]))
  it('puts a family together where its first member stood, the ancestor first', () => {
    expect(run([['x'], ['kid', 'mum'], ['y'], ['grandkid', 'kid'], ['mum']])).toEqual(['x', 'mum', '>kid', '>grandkid', 'y'])
  })
  it('a parent that is not in the list leaves a normal row; a loop and a missing id end', () => {
    expect(run([['kid', 'gone'], ['a', 'b'], ['b', 'a'], ['self', 'self'], [null, null], [null, null], ['c', 'a']])).toEqual(['kid', 'a', 'b', 'self', null, null, 'c'].map(String))
    expect(run([['kid', 'gone']])).toEqual(['kid'])
  })
  it('keep leaves the order alone', () => {
    expect(run([['kid', 'mum'], ['mum'], ['kid2', 'mum']], true)).toEqual(['kid', 'mum', '>kid2'])
  })
})

describe('the Live list', () => {
  it('draws a session under the one that started it, with its name', () => {
    mount([liveRow('kid', { parent_session: 'mum', last_ts: at(1) }), liveRow('other', { last_ts: at(5) }), liveRow('mum', { name: 'my work', last_ts: at(60) })])
    expect(drawn()).toEqual(['mum', '>kid', 'other'])
    expect(from('kid')).toBe('started by my work')
    expect(from('mum')).toBeNull()
  })

  it('a child that needs the owner brings its family to the top', () => {
    mount([liveRow('new', { last_ts: at(1) }), liveRow('mum', { last_ts: at(90) }), liveRow('kid', { parent_session: 'mum', attention: [waiting], last_ts: at(80) })])
    expect(drawn()).toEqual(['mum', '>kid', 'new'])
  })

  it('a child whose parent is not listed, or is in the group of another account, is a normal row that says who started it', () => {
    mount([
      liveRow('kid', { parent_session: 'abcdefgh-1111', last_ts: at(1) }),
      liveRow('far', { parent_session: 'mum', account: 'Zed', last_ts: at(1) }),
      liveRow('mum', { project: 'beta', last_ts: at(2) }),
    ])
    expect(drawn()).toEqual(['kid', 'mum', 'far'])
    expect(from('kid')).toBe('started by abcdefgh')
    expect(from('far')).toBe('started by beta')
  })

  it('a snapshot that names the parent later moves the row under it', () => {
    mount([liveRow('kid', { last_ts: at(1) }), liveRow('mum', { last_ts: at(3) })])
    expect(drawn()).toEqual(['kid', 'mum'])
    stream().emit('snapshot', snapshot([liveRow('kid', { parent_session: 'mum', last_ts: at(1) }), liveRow('mum', { last_ts: at(3) })]))
    expect(drawn()).toEqual(['mum', '>kid'])
  })
})

it('the Past list draws a session under the one that started it', async () => {
  const past = (id, over = {}) => ({ id, project: 'alpha', branch: 'main', first: at(9000), last: at(8000), kind: 'terminal', account: 'Claude work', model: 'sonnet', name: null, parent_session: null, ...over })
  vi.stubGlobal('fetch', pastServer({ past: () => ({ sessions: [past('kid', { parent_session: 'mum' }), past('other'), past('mum', { project: 'beta' }), past('lone', { parent_session: 'abcdefgh-1111' })], next: null, window: null }) }))
  mount([])
  fireEvent.click(screen.getByRole('button', { name: 'Past' }))
  await waitFor(() => expect(drawn()).toEqual(['mum', '>kid', 'other', 'lone']))
  expect(from('kid', 'past')).toBe('started by beta')
  expect(from('lone', 'past')).toBe('started by abcdefgh')
})
