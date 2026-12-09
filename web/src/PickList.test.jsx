import { fireEvent, render, screen, within } from '@testing-library/react'
import { useState } from 'react'
import { describe, expect, it, vi } from 'vitest'
import PickList from './PickList.jsx'

// T166: one control for the flow editor's list fields: pick a known value or type a new one; chips hold the chosen values.
function Harness({ start = [], options = ['a', 'b', 'c'], onValues = () => {} }) {
  const [values, setValues] = useState(start)
  return (
    <form onSubmit={(e) => e.preventDefault()}>
      <label htmlFor="agents">Agents</label>
      <PickList
        id="agents"
        values={values}
        options={options}
        onChange={(next) => {
          setValues(next)
          onValues(next)
        }}
      />
      <button type="button">Elsewhere</button>
    </form>
  )
}

const box = () => screen.getByRole('combobox', { name: 'Agents' })
const chips = () => within(box().closest('.picklist')).queryAllByRole('listitem').map((li) => li.querySelector('.chip-text').textContent)
const options = () => screen.queryAllByRole('option').map((o) => o.textContent)
const key = (k, extra = {}) => fireEvent.keyDown(box(), { key: k, ...extra })
const type = (value) => fireEvent.change(box(), { target: { value } })

describe('PickList (T166)', () => {
  it('is an ARIA combobox tied to its label, controlling a listbox', () => {
    render(<Harness />)
    const input = box()
    const listbox = document.getElementById(input.getAttribute('aria-controls'))
    expect(listbox).toHaveAttribute('role', 'listbox')
    expect(input).toHaveAttribute('aria-expanded', 'false')
    expect(input.labels).toHaveLength(1)
    fireEvent.click(input)
    expect(input).toHaveAttribute('aria-expanded', 'true')
    expect(options()).toEqual(['a', 'b', 'c'])
  })

  it('offers only the values not chosen yet (success criterion 1)', () => {
    render(<Harness />)
    fireEvent.click(box())
    fireEvent.mouseDown(screen.getByRole('option', { name: 'a' }))
    fireEvent.click(screen.getByRole('option', { name: 'a' }))
    expect(chips()).toEqual(['a'])
    expect(options()).toEqual(['b', 'c'])
    expect(box()).toHaveFocus()
  })

  it('filters the options while typing', () => {
    render(<Harness options={['backend', 'frontend', 'qa']} />)
    type('END')
    expect(options()).toEqual(['backend', 'frontend'])
  })

  it('adds typed text on Enter or a comma, three from a paste, and each value once (success criterion 2)', () => {
    const onValues = vi.fn()
    render(<Harness onValues={onValues} />)
    type('ne')
    key('Enter')
    expect(box()).toHaveValue('')
    type('x, y,')
    fireEvent.paste(box(), { clipboardData: { getData: () => 'p, q,r' } })
    type('a')
    key('Enter')
    type('a')
    key('Enter')
    expect(chips()).toEqual(['ne', 'x', 'y', 'p', 'q', 'r', 'a'])
    expect(onValues).toHaveBeenLastCalledWith(['ne', 'x', 'y', 'p', 'q', 'r', 'a'])
  })

  it('keeps text after the last comma in the input, and adds it when the input loses focus', () => {
    render(<Harness />)
    type(' one ,, two')
    expect(chips()).toEqual(['one'])
    expect(box()).toHaveValue(' two')
    fireEvent.blur(box())
    expect(chips()).toEqual(['one', 'two'])
    expect(box()).toHaveValue('')
  })

  it('does not add during IME composition', () => {
    render(<Harness />)
    type('ka')
    key('Enter', { isComposing: true, keyCode: 229 })
    expect(chips()).toEqual([])
  })

  it('moves with Up and Down, picks with Enter, closes on Escape without leaving, removes the last chip on Backspace (success criterion 3)', () => {
    const outer = vi.fn()
    render(
      <div onKeyDown={(e) => outer(e.key)}>
        <Harness start={['z']} />
      </div>,
    )
    key('ArrowDown')
    expect(box()).toHaveAttribute('aria-expanded', 'true')
    expect(box()).toHaveAttribute('aria-activedescendant', screen.getByRole('option', { name: 'a' }).id)
    key('ArrowDown')
    key('ArrowDown')
    key('ArrowUp')
    expect(screen.getByRole('option', { name: 'b' })).toHaveAttribute('aria-selected', 'true')
    key('Enter')
    expect(chips()).toEqual(['z', 'b'])
    key('ArrowDown')
    key('Escape')
    expect(box()).toHaveAttribute('aria-expanded', 'false')
    expect(box()).not.toHaveAttribute('aria-activedescendant')
    expect(outer).not.toHaveBeenCalledWith('Escape')
    key('Backspace')
    expect(chips()).toEqual(['z'])
    type('q')
    key('Backspace')
    expect(chips()).toEqual(['z'])
  })

  it('removes a chip with its named button and keeps the focus in the field', () => {
    render(<Harness start={['a', 'long-value']} />)
    fireEvent.click(screen.getByRole('button', { name: 'Remove a' }))
    expect(chips()).toEqual(['long-value'])
    expect(box()).toHaveFocus()
  })

  it('lets Enter submit the form when there is nothing to add', () => {
    const submit = vi.fn((e) => e.preventDefault())
    render(
      <form onSubmit={submit}>
        <label htmlFor="p">Parts</label>
        <PickList id="p" values={[]} options={[]} onChange={() => {}} />
      </form>,
    )
    const input = screen.getByRole('combobox', { name: 'Parts' })
    const event = fireEvent.keyDown(input, { key: 'Enter' })
    expect(event).toBe(true) // not prevented: the browser's implicit submit goes on
  })
})
