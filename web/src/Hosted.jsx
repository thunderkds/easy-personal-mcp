import './hosted.css'

/**
 * The title of a view (T188). Alone it is the page's h1. Hosted in a page (`nested`) the page has its own h1, so the
 * view's title becomes an h2 with the same text, kept for screen readers (the tab above it already names the view).
 */
export function Title({ nested = false, children, ...rest }) {
  return nested ? (
    <h2 className="sr-only" {...rest}>
      {children}
    </h2>
  ) : (
    <h1 {...rest}>{children}</h1>
  )
}
