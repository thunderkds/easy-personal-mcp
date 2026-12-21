// Sessions as a tree (T195, T196, FR-167): a session that a `claude` process of another session wrote belongs inside that session. The server says who
// started it (`parent_session`); the Live list folds it into the main session's row with this.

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

/** `list` as a Map of its main sessions, in their order, each with the listed sessions inside it, down to the last one. A session is in it once. */
export function fold(list, idOf, parentOf) {
  const byId = new Map(list.map((e) => [idOf(e), e]).filter(([id]) => id))
  const mains = new Map()
  const kids = []
  for (const e of list) {
    const top = rootOf(e, byId, parentOf)
    if (top === e) mains.set(e, [])
    else kids.push([top, e])
  }
  for (const [top, e] of kids) mains.get(top).push(e)
  return mains
}

/** The words of a main row: `3 inside · 1 running`, or null when nothing is inside. `kids`: how many are listed now, for a server that counts none yet. */
export function insideText(inside, kids = 0, kidsRunning = 0) {
  const n = (v) => (Number.isInteger(v) && v > 0 ? v : 0)
  const total = n(inside?.agents) + Math.max(n(inside?.processes), kids)
  const running = n(inside?.agents_running) + kidsRunning
  return total === 0 ? null : `${total} inside${running > 0 ? ` · ${running} running` : ''}`
}
