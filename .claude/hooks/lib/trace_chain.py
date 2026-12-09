"""Hash chain + out-of-repo anchor for memory/event-trace/<task>.jsonl (T148).

Shared by the writer (`.claude/hooks/post_tool_trace.py`) and the verifier
(`scripts/verify_trace.py`), so both compute the hash and the anchor path the
same way.

Each chained trace line carries `prev` (the previous chained line's `hash`, or
"genesis" for the first one) and `hash` = sha256(prev + canonical JSON of the
line without `hash`). An in-file chain alone only catches careless edits: an
agent that rewrites a line can recompute every hash after it. So after each
append the writer also appends `<task> <line-no> <hash>` to

    ~/.claude/harness-anchors/<repo-slug>/<task>.anchors

which `.claude/settings.json` denies agents write access to
(`Edit(~/.claude/harness-anchors/**)`, `Bash(*harness-anchors*)`). The base directory
is overridable with CLAUDE_TRACE_ANCHOR_DIR (tests).

`<repo-slug>` = the project root's directory name (the hooks live at
`<root>/.claude/hooks`, so this is `git rev-parse --show-toplevel`'s basename)
plus the first 8 hex chars of sha256(remote.origin.url), or `noremote`.

T369: the first record writer (`pin_slug`) pins that value, once, to
`<anchors base>/pins/<sha256(realpath(root))[:16]>`, and `repo_slug` returns the
pin from then on. So renaming, removing, adding or re-pointing `origin` no longer
moves the slug. A reader never writes the pin; a pin is never overwritten, and an
invalid one (a link, wrong form, wrong basename) is ignored. Moving or renaming
the checkout still changes the slug (the pin key is the root's real path): its
old anchors stay under the old slug and the verifier reports ANCHOR MISMATCH
until they are moved.
"""
import hashlib
import json
import os
import re
import stat
import subprocess

GENESIS = "genesis"
ANCHOR_DIR_ENV = "CLAUDE_TRACE_ANCHOR_DIR"
DEFAULT_ANCHOR_BASE = os.path.join("~", ".claude", "harness-anchors")

# Same reduction pre_agent_step_limit.py applies to session_id: anything that
# is not a plain name character is dropped, so no value can climb out of the
# anchor directory. `_` and `-` are kept because `_untagged` and slugs use them.
_NAME_SANITIZE_PATTERN = re.compile(r"[^A-Za-z0-9_-]")
_NAME_MAX_LEN = 64


def safe_name(value, fallback):
    if not isinstance(value, str):
        return fallback
    cleaned = _NAME_SANITIZE_PATTERN.sub("", value)[:_NAME_MAX_LEN]
    return cleaned if cleaned else fallback


def canonical(record):
    """Canonical JSON of a record — key order and whitespace never affect the hash."""
    return json.dumps(record, sort_keys=True, separators=(",", ":"), ensure_ascii=False)


def chain_hash(record):
    """sha256(prev + canonical JSON of the record without `hash`)."""
    body = {k: v for k, v in record.items() if k != "hash"}
    payload = str(record.get("prev", "")) + canonical(body)
    return hashlib.sha256(payload.encode("utf-8")).hexdigest()


def _formula_slug(root):
    try:
        url = subprocess.run(
            ["git", "-C", root, "config", "--get", "remote.origin.url"],
            capture_output=True, text=True, timeout=5,
        ).stdout.strip()
    except Exception:
        url = ""
    suffix = hashlib.sha256(url.encode("utf-8")).hexdigest()[:8] if url else "noremote"
    return safe_name(os.path.basename(os.path.normpath(root)), "repo") + "-" + suffix


_PIN_SUFFIX_PATTERN = re.compile(r"(?:[0-9a-f]{8}|noremote)")
_PIN_MAX_BYTES = 256


def _pin_file(root):
    """`<anchors base>/pins/<sha256(realpath(root))[:16]>`, or None when the base is not absolute."""
    base = os.environ.get(ANCHOR_DIR_ENV) or os.path.expanduser(DEFAULT_ANCHOR_BASE)
    if not os.path.isabs(base):
        return None
    key = hashlib.sha256(os.path.realpath(root).encode("utf-8")).hexdigest()[:16]
    return os.path.join(base, "pins", key)


def _read_pin(root, path):
    """The pinned slug, or None: missing, a link or not a regular file, unreadable, or not of the
    form `<safe basename of root>-(<8 hex>|noremote)`."""
    try:
        # O_NONBLOCK: a FIFO at the pin path must not hang the reader (round 1, P3)
        fd = os.open(path, os.O_RDONLY | getattr(os, "O_NOFOLLOW", 0) | getattr(os, "O_NONBLOCK", 0))
    except OSError:
        return None
    try:
        if not stat.S_ISREG(os.fstat(fd).st_mode):
            return None
        value = os.read(fd, _PIN_MAX_BYTES).decode("utf-8", "replace").strip()
    except OSError:
        return None
    finally:
        os.close(fd)
    prefix = safe_name(os.path.basename(os.path.normpath(root)), "repo") + "-"
    if value.startswith(prefix) and _PIN_SUFFIX_PATTERN.fullmatch(value[len(prefix):]):
        return value
    return None


def repo_slug(root):
    """The checkout's pinned slug (T369), else the formula. A reader: it never writes the pin."""
    path = _pin_file(root)
    pinned = _read_pin(root, path) if path else None
    return pinned or _formula_slug(root)


def pin_slug(root):
    """Write the formula slug to the checkout's pin once (T369). Called only by code that writes a
    record, before it writes. Never overwrites or repairs a pin that exists, valid or not; any
    failure leaves things as they were."""
    path = _pin_file(root)
    if not path or os.path.lexists(path):
        return
    tmp = "%s.%d.tmp" % (path, os.getpid())
    try:
        os.makedirs(os.path.dirname(path), mode=0o700, exist_ok=True)
        fd = os.open(tmp, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
        try:
            os.write(fd, (_formula_slug(root) + "\n").encode("utf-8"))
        finally:
            os.close(fd)
        os.link(tmp, path)  # fails if another writer pinned first: the first pin stays
    except OSError:
        pass
    finally:
        try:
            os.unlink(tmp)
        except OSError:
            pass


def anchor_path(root, task_id):
    base = os.environ.get(ANCHOR_DIR_ENV) or os.path.expanduser(DEFAULT_ANCHOR_BASE)
    if not os.path.isabs(base):
        # No HOME, or a relative override: never let the anchor land under the cwd,
        # which may be inside the repo the anchor is meant to be outside of.
        raise OSError("anchor directory is not absolute: %r" % base)
    return os.path.join(base, repo_slug(root), safe_name(task_id, "_untagged") + ".anchors")
