// A session that a `claude` process of another session wrote belongs to that session (T195, FR-166). The server says who started it (`parent_session`); the
// Live and the Past list draw it under its parent with this.

/** The top one of the listed sessions above this one: itself when who started it is not listed, or when the data goes round in a loop. */
function rootOf(e, byId, parentOf) {
  const seen = new Set([e])
  let at = e
  for (let up = byId.get(parentOf(at)); up !== undefined; up = byId.get(parentOf(at))) {
    if (seen.has(up)) return e
    seen.add(up)
    at = up
  }
  return at
}

/**
 * `list` as `[{ e, nested }]`: a family (a session and all it started, down to the last one) stands together, the oldest ancestor first, the others in their
 * order in `list`; a family stands where its first member stood. `keep`: the order stays as it is (rows held under the pointer). `nested`: drawn under the row above.
 */
export function nest(list, idOf, parentOf, keep = false) {
  const byId = new Map(list.map((e) => [idOf(e), e]).filter(([id]) => id))
  const root = new Map(list.map((e) => [e, rootOf(e, byId, parentOf)]))
  let rows = list
  if (!keep) {
    const families = new Map()
    for (const e of list) {
      const top = root.get(e)
      if (!families.has(top)) families.set(top, [top])
      if (e !== top) families.get(top).push(e)
    }
    rows = [...families.values()].flat()
  }
  return rows.map((e, i) => ({ e, nested: i > 0 && root.get(e) !== e && root.get(rows[i - 1]) === root.get(e) }))
}
