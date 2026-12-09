#!/usr/bin/env python3
"""Show `PROJECT_KANBAN.md` as a read-only web page.

    python3 scripts/board_view.py                  # write reports/board.html once
    python3 scripts/board_view.py --watch          # rewrite it after each board edit, until Ctrl-C
    python3 scripts/board_view.py --out my.html

Run it in the project root. It reads the board and writes the page, nothing else. Board text is
untrusted: all of it is HTML-escaped, the page has no script and loads nothing.
"""
import argparse
import html
import math
import os
import re
import sys
import tempfile
import time

BOARD = "PROJECT_KANBAN.md"
OUT = os.path.join("reports", "board.html")
RELOAD_S = 15  # watch mode: how often the open page reloads itself
FOLDED = ("Done", "Closed")

# A task row: `- [ ] **T001** — …`; a `*` bullet and an unbolded task or tracker ID count too.
# An unbolded ID counts only before a dash, a `|` or the end of the line (`UTF-8 handling` is prose).
ROW = re.compile(r"[-*] \[[ xX~]\] (?:\*\*(?P<id>[^*]+)\*\*|(?P<bare>T\d+|[A-Z][A-Z0-9]*-\d+)"
                 r"(?=\s*(?:[—–|]|-\s|$)))\s*(?:[—–-]\s*)?(?P<rest>.*)")
# A code span, an escaped character (online board rows escape `|` and friends), a separator, or text.
# A code span closes at the next run of as many backticks as opened it.
TOKEN = re.compile(r"(?P<code>(?<!(?<!\\)`)(?P<ticks>`+)(?!`)(?P<body>.*?)(?<!`)(?P=ticks)(?!`))"
                   r"|\\(?P<escaped>[\\`*#|()<>])|(?P<sep>\|)|(?P<text>[^`\\|]+|.)")
# `don`t`: a backtick standing for the apostrophe bounds no code span.
APOSTROPHE = re.compile(r"(?<=n)`(?=t(?!\w))")
HELD = "\x01"  # stands for that backtick while the text is read
OPENER = re.compile(r"(?<![\w/])\*\*(?=[^\s/])")
GLOB_HEAD = re.compile(r"\*\*(?:\.\w+)+,\*\*[\w./]")  # `**.py,**.js`: the first glob; `**.env,** x` is bold
GLOB_TAIL = re.compile(r"\*\*\.\w(?![^\s*]*\*\*)")  # after a `,`: a later glob, unless `**` closes it (`,**.env**`)
LINK = re.compile(r"\[([^\[\]]*)\]\((?:[^()]|\([^()]*\))*\)")
LABELS = (("complexity", re.compile(r"C[0-3]")),
          ("risk", re.compile(r"Risk: (?:Low|Med|Medium|High)")),
          ("priority", re.compile(r"P[0-3]")))


def unpaired(text):
    return any(token.group("text") == "`" for token in TOKEN.finditer(text))


def read_spans(text):
    """`(text, True)` when its code spans can be told apart: the number of backticks is even, or
    every one of them bounds a span (one that ends in a backslash included), or the only one that
    does not is an apostrophe, which is then set aside. Otherwise `(text, False)`."""
    text = text.replace(HELD, "")
    if len(re.findall(r"(?<!\\)`", text)) % 2 == 0 or not unpaired(text):
        return text, True
    held = APOSTROPHE.sub(HELD, text)
    return (text, False) if unpaired(held) else (held, True)


def split_fields(text):
    """`text` split at each `|` that is not escaped and not inside a code span. When the spans
    cannot be told apart, every unescaped `|` splits."""
    marked, clear = read_spans(text)
    if not clear:
        return [field.strip() for field in re.split(r"(?<!\\)\|", marked)]
    fields = [""]
    for token in TOKEN.finditer(marked):
        if token.group("sep"):
            fields.append("")
        else:
            fields[-1] += token.group(0)
    return [field.strip().replace(HELD, "`") for field in fields]


def in_glob_list(text, at):
    """Is the `**` at `at` one glob of a list such as `**.py,**.js`? It then opens and closes no bold."""
    return bool(GLOB_HEAD.match(text, at)) or (text[at - 1:at] == "," and bool(GLOB_TAIL.match(text, at)))


def closes_bold(text, at):
    """Can the `**` at `at` end a pair? Not one of a glob list such as `**.py,**.js`."""
    before, after = text[at - 1:at], text[at + 2:at + 4]
    if before.isspace() or before in ("", "/") or re.match(r"[\w/]", after):
        return False
    return not in_glob_list(text, at)


def drop_bold(text):
    """`text` without the marks of each `**bold**` pair. A lone `**` (a glob such as `src/**/x`)
    stays. Each opener takes the first closer after it; the text is read once."""
    marks = [hit.start() for hit in re.finditer(r"(?=\*\*)", text)]
    closers = [at for at in marks if closes_bold(text, at)]
    parts, done, next_closer = [], 0, 0
    for at in marks:
        if at < done or not OPENER.match(text, at) or in_glob_list(text, at):
            continue
        while next_closer < len(closers) and closers[next_closer] < at + 3:
            next_closer += 1
        if next_closer == len(closers):
            break
        end = closers[next_closer]
        parts += [text[done:at], text[at + 2:end]]
        done = end + 2
    return "".join(parts) + text[done:]


def inline(text):
    """Board text as safe HTML: escaped, code spans as `<code>`, bold marks dropped."""
    parts, kept = [], []  # `kept`: pieces the bold rule must not read, put back after it
    for token in TOKEN.finditer(read_spans(text.replace("\0", ""))[0]):
        code, escaped = token.group("code"), token.group("escaped")
        if code:
            ticks = len(token.group("ticks"))
            kept.append(f"<code>{html.escape(code[ticks:-ticks])}</code>")
        elif escaped:
            kept.append(html.escape(escaped))
        else:
            parts.append(html.escape(token.group(0)))
            continue
        parts.append(f"\0{len(kept) - 1}\0")
    plain = drop_bold("".join(parts))
    return re.sub("\0(\\d+)\0", lambda hit: kept[int(hit[1])], plain).replace(HELD, "`")


def is_rule(line):
    """The `|---|---|` line under a table header."""
    return line.startswith("|") and set(line.strip()) <= set("|-: ")


def parse(board):
    """`[(section name, [(task id, fields)])]` in board order: each `###` section under `## Board`,
    and `## Blocked`. A row is a checkbox line, or a table line under Blocked."""
    sections, area, rows, table_head = [], None, None, False
    lines = board.splitlines()
    for number, line in enumerate(lines):
        if line.startswith("## "):
            area, rows = line[3:].strip(), None
            if area == "Blocked":
                rows, table_head = [], True
                sections.append((area, rows))
        elif area == "Board" and line.startswith("### "):
            rows = []
            sections.append((line[4:].strip(), rows))
        elif rows is None:
            continue
        elif hit := ROW.match(line):
            rows.append(((hit["id"] or hit["bare"]).strip(), split_fields(hit["rest"])))
        elif area == "Blocked" and line.startswith("|"):
            cells = split_fields(line.strip().strip("|"))
            task_id = LINK.sub(r"\1", cells[0]).strip("* ")
            if is_rule(line):
                table_head = False
                continue
            # A later table's header: the first line of its block, with a rule under it.
            below = lines[number + 1] if number + 1 < len(lines) else ""
            header = (is_rule(below) and "--" in below
                      and not lines[number - 1].startswith("|"))
            if not (table_head or header) and task_id.strip("—–- ") and "[NNN]" not in task_id:
                rows.append((task_id, cells[1:] or [""]))
    return sections


def card(task_id, fields):
    title, chips, rest = fields[0], [], []
    for field in fields[1:]:
        kind = next((name for name, shape in LABELS if shape.fullmatch(field)), None)
        if kind:
            level = field.rsplit(" ", 1)[-1].lower()
            chips.append(f'<span class="chip {kind} {level}">{html.escape(field)}</span>')
        elif field:
            rest.append(f"<li>{inline(field)}</li>")
    more = f"<details><summary>details</summary><ul>{''.join(rest)}</ul></details>" if rest else ""
    return (f'<article class="card" data-task="{html.escape(task_id)}">'
            f'<header><span class="id">{html.escape(task_id)}</span>{"".join(chips)}</header>'
            f'<p class="title">{inline(title)}</p>{more}</article>')


def render(board, reload_s=None):
    nav, blocks = [], []
    for index, (name, rows) in enumerate(parse(board)):
        label, count = html.escape(name), len(rows)
        nav.append(f'<a href="#s{index}">{label} <b>{count}</b></a>')
        cards = "".join(card(*row) for row in rows) or '<p class="empty">No tasks</p>'
        attrs = f'id="s{index}" data-section="{label}" data-count="{count}"'
        heading = f'<h2>{label} <span class="count">{count}</span></h2>'
        if name.startswith(FOLDED):
            blocks.append(f'<details class="column folded" {attrs}><summary>{heading}</summary>'
                          f'<div class="cards">{cards}</div></details>')
        else:
            blocks.append(f'<section class="column" {attrs}>{heading}<div class="cards">{cards}</div></section>')
    updated = re.search(r"(?m)^\*\*Last updated\*\*:[ \t]*(\S.*)$", board)
    note = f"Last updated {inline(updated[1].strip())}. " if updated else ""
    note += (f"This page reloads every {reload_s} seconds, which closes opened details." if reload_s
             else "Run the command again to refresh this page.")
    refresh = f'<meta http-equiv="refresh" content="{reload_s}">\n' if reload_s else ""
    body = "".join(blocks) or '<p class="empty">No board sections found in PROJECT_KANBAN.md</p>'
    return PAGE.format(refresh=refresh, note=note, nav="".join(nav), body=body)


PAGE = """<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'">
{refresh}<title>Project board</title>
<style>
:root {{
  --bg: #0a0a12; --surface: #111128; --surface2: #16162e; --border: #1e1e42; --text: #e2e2f0;
  --cyan: #00d4ff; --green: #00ff88; --amber: #ffb800; --red: #ff3b6b;
}}
* {{ box-sizing: border-box; }}
body {{ margin: 0; padding: 16px; background: var(--bg); color: var(--text);
  font: 16px/1.5 'Segoe UI', system-ui, sans-serif; }}
h1 {{ margin: 0 0 4px; font-size: 1.5rem; }}
h2 {{ display: inline-block; margin: 0 0 8px; font-size: 1.05rem; }}
.note {{ margin: 0 0 12px; opacity: .8; }}
nav {{ display: flex; flex-wrap: wrap; gap: 8px; margin-bottom: 16px; }}
nav a {{ display: inline-flex; align-items: center; gap: 8px; min-height: 44px; padding: 0 12px;
  border: 1px solid var(--border); border-radius: 8px; background: var(--surface);
  color: var(--cyan); text-decoration: none; }}
nav b {{ color: var(--text); }}
main {{ display: grid; grid-template-columns: minmax(0, 1fr); gap: 16px; align-items: start; }}
@media (min-width: 700px) {{ main {{ grid-template-columns: repeat(2, minmax(0, 1fr)); }} }}
@media (min-width: 1100px) {{ main {{ grid-template-columns: repeat(3, minmax(0, 1fr)); }} }}
.column {{ min-width: 0; }}
.folded {{ grid-column: 1 / -1; }}
.count {{ margin-left: 4px; color: var(--cyan); }}
.cards {{ display: grid; gap: 8px; }}
@media (min-width: 700px) {{ .folded .cards {{ grid-template-columns: repeat(2, minmax(0, 1fr)); }} }}
@media (min-width: 1100px) {{ .folded .cards {{ grid-template-columns: repeat(3, minmax(0, 1fr)); }} }}
.card {{ min-width: 0; padding: 12px; border: 1px solid var(--border); border-radius: 8px;
  background: var(--surface); overflow-wrap: anywhere; }}
.card header {{ display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }}
.id {{ font-weight: 700; color: var(--cyan); }}
.chip {{ padding: 0 8px; border: 1px solid var(--border); border-radius: 8px;
  background: var(--surface2); font-size: .875rem; }}
.chip.high, .chip.p0 {{ color: var(--red); }}
.chip.medium, .chip.med, .chip.p1 {{ color: var(--amber); }}
.chip.low {{ color: var(--green); }}
.title {{ margin: 8px 0 0; }}
.card:has(details:not([open])) .title {{ display: -webkit-box; -webkit-box-orient: vertical;
  -webkit-line-clamp: 4; overflow: hidden; }}
summary {{ min-height: 44px; align-content: center; cursor: pointer; color: var(--cyan); }}
.card ul {{ margin: 0; padding-left: 20px; }}
code {{ font-size: .9em; background: var(--surface2); border-radius: 4px; padding: 0 4px; }}
.empty {{ margin: 0; opacity: .8; }}
</style>
</head>
<body>
<h1>Project board</h1>
<p class="note">{note}</p>
<nav>{nav}</nav>
<main>{body}</main>
</body>
</html>
"""


def read_board():
    with open(BOARD, encoding="utf-8", errors="replace") as handle:
        return handle.read()


def write_page(out, page):
    """Replace `out` in one step, so an open page never reads half a file."""
    folder = os.path.dirname(os.path.abspath(out))
    os.makedirs(folder, exist_ok=True)
    handle, temp = tempfile.mkstemp(dir=folder, suffix=".tmp")
    try:
        with os.fdopen(handle, "w", encoding="utf-8") as stream:
            stream.write(page)
        os.chmod(temp, os.stat(BOARD).st_mode & 0o666)  # as private as the board
        os.replace(temp, out)
    finally:
        if os.path.exists(temp):
            os.remove(temp)


def board_stamp():
    try:
        info = os.stat(BOARD)
    except OSError:
        return None
    return info.st_mtime_ns, info.st_size


def is_board(out):
    if os.path.realpath(out) == os.path.realpath(BOARD):
        return True
    return os.path.exists(out) and os.path.exists(BOARD) and os.path.samefile(out, BOARD)


def seconds(text):
    value = float(text)
    if not (math.isfinite(value) and 0 < value <= 3600):
        raise argparse.ArgumentTypeError("give a number of seconds above 0, at most 3600")
    return value


def main(argv=None):
    parser = argparse.ArgumentParser(description="Show PROJECT_KANBAN.md as a read-only web page.")
    parser.add_argument("--out", default=OUT, help=f"page to write (default {OUT})")
    parser.add_argument("--watch", action="store_true", help="rewrite the page after each board edit")
    parser.add_argument("--interval", type=seconds, default=2.0, help="seconds between checks in --watch")
    args = parser.parse_args(argv)
    if is_board(args.out):
        print(f"board_view: --out is the board file {BOARD}; nothing written", file=sys.stderr)
        return 2
    reload_s = RELOAD_S if args.watch else None
    try:
        stamp = board_stamp()
        try:
            board = read_board()
        except OSError as error:
            print(f"board_view: cannot read {BOARD}: {error.strerror}; run this in the project root",
                  file=sys.stderr)
            return 2
        try:
            write_page(args.out, render(board, reload_s))
        except OSError as error:
            print(f"board_view: cannot write {args.out}: {error.strerror}", file=sys.stderr)
            return 2
        print(os.path.abspath(args.out), flush=True)
        while args.watch:
            time.sleep(max(args.interval, 0.1))
            now = board_stamp()
            if now is None or now == stamp:
                continue  # an editor may remove the file for a moment while it saves
            try:
                board = read_board()
            except OSError as error:
                print(f"board_view: not rewritten: cannot read {BOARD}: {error.strerror}", file=sys.stderr)
                continue
            try:
                write_page(args.out, render(board, reload_s))
                stamp = now
            except OSError as error:
                print(f"board_view: not rewritten: cannot write {args.out}: {error.strerror}",
                      file=sys.stderr, flush=True)
    except KeyboardInterrupt:
        pass
    return 0


if __name__ == "__main__":
    sys.exit(main())
