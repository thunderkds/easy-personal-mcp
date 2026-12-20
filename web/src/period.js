export const PERIODS = [
  { id: '1', label: 'Last 24 hours', days: 1 }, // T188: the prototype's "Today" (Coverage row 61); the sidebar widget shows today from midnight
  { id: '7', label: 'Last 7 days', days: 7 },
  { id: '30', label: 'Last 30 days', days: 30 },
  { id: 'all', label: 'All time', days: null },
]

const DAY_MS = 86400000
const MINUTE_MS = 60000

/**
 * `since` for a window of `days` ending now, rounded down to the whole minute (ISO, UTC), so every request of
 * one Usage load and the cache hit ratio ask the same question with the same URL (NFR-013).
 */
export function sinceOf(days, now = Date.now()) {
  return new Date(Math.floor((now - days * DAY_MS) / MINUTE_MS) * MINUTE_MS).toISOString()
}
