/**
 * T178 (UX-07..12): one empty state. A muted line says what is missing and what to do next;
 * `action` with `onAction` adds the link to the place where it is done.
 */
export default function Empty({ children, action = null, onAction = null }) {
  return (
    <p className="muted empty-state">
      {children}
      {action && onAction && (
        <>
          {' '}
          <button type="button" className="link-button" onClick={onAction}>
            {action}
          </button>
        </>
      )}
    </p>
  )
}

const SCOPED = (scope) => Boolean(scope?.workspace || scope?.account)

/** Board and Kit with no project: empty because of the scope, or empty for real (no ingest yet). */
export function NoProjects({ scope, onOpenFirstRun, onClearScope }) {
  if (SCOPED(scope)) {
    return (
      <Empty action="Show all workspaces and accounts" onAction={onClearScope}>
        No projects with usage in this scope.
      </Empty>
    )
  }
  return (
    <Empty action="Open First run" onAction={onOpenFirstRun}>
      No projects with usage on this machine yet. The first ingest reads your Claude Code sessions.
    </Empty>
  )
}

/** Usage with no record in the period: because of the scope, or for real. */
export function NoUsage({ scope, onOpenFirstRun, onClearScope }) {
  if (SCOPED(scope)) {
    return (
      <Empty action="Show all workspaces and accounts" onAction={onClearScope}>
        No usage recorded in this period for this scope.
      </Empty>
    )
  }
  return (
    <Empty action="Open First run" onAction={onOpenFirstRun}>
      No usage recorded in this period. Pick a longer period, or run the first ingest.
    </Empty>
  )
}
