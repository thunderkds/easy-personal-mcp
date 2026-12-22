#!/usr/bin/env python3
"""Ingest leak check (T030, NFR-002 / RS-003): planted secrets never reach the Rust store, its surfaces or its logs.

The Python leak suite's canaries and fixtures (`tests/leak/canaries.py`, `tests/fixtures/leak/`, read-only) are planted
into fresh temp folders exactly as `tests/leak/conftest.py::leak_run` plants them; then the **Rust** binary ingests them
(`easy-personal-rs ingest`, an env built from scratch) and every Rust surface is scanned with the suite's `Canaries.find`
(raw, JSON, \\u, URL, base64 at 3 alignments, hex): the ingest's stdout and stderr (three runs), `store-info` (text and
`--json`), every `serve` route over real HTTP with the token (plus guard refusals and the static route), every `mcp` tool
over stdio (with error paths), every stderr stream, the raw bytes of `store.sqlite` / `-wal` / `-shm` (while a reader still
holds the WAL open, and after close), `sqlite3 .dump`, and the data folder listing. One hit fails the run.

    cd rust && cargo build && ./parity/.venv/bin/python parity/leak_rust.py            # exit 0 clean, 1 on a hit or a failed check
    ./parity/.venv/bin/python parity/leak_rust.py --self-test                           # the scanner's own check only
    ./parity/.venv/bin/python parity/leak_rust.py --keep                                # keep the temp folder on a clean run

The report never prints a canary: a hit is shown as `<4 chars>[canary name]<4 chars>`, and the whole report is scanned
before it is printed. The temp folder is removed after a clean run and kept (path printed) after a failed one.
Refuses to run when an env var or the temp folder points at the owner's real home, ~/.claude*, ~/.codex*, ~/.easy-*.
"""

import argparse
import base64
import contextlib
import datetime
import hashlib
import http.client
import json
import os
import re
import secrets
import select
import shutil
import signal
import socket
import sqlite3
import subprocess
import sys
import tempfile
import time
from pathlib import Path
from urllib.parse import quote

sys.dont_write_bytecode = True  # importing the suite leaves no .pyc in tests/
PARITY = Path(__file__).resolve().parent
RUST = PARITY.parent
REPO = RUST.parent
BINARY = RUST / "target" / "debug" / "easy-personal-rs"
LAUNCHER = RUST / "target" / "debug" / "easy-personal-launch"  # T050
FAKE_CLAUDE = PARITY / "golden-connectors" / "fake-claude.sh"  # T050: the connector oracle's fake `claude`
sys.path.insert(0, str(PARITY))
sys.path.insert(0, str(REPO / "tests"))
import gen_golden

from fakes import jobs_fakes
from fakes.mcp_server import fake_context
from gen_context import Fake, srv
from leak.canaries import PATTERNS, Canaries, forms_of

CONTROL = "00000000-0000-4000-8000-0000000000aa"  # the template's sessionId: metadata the store keeps on purpose
DATA_FILES = {
    "store.sqlite",
    "store.sqlite-wal",
    "store.sqlite-shm",
    "ingest.lock",
    "session_names.json",  # T117 (FR-127): the owner's own session names, the one file they live in
    "flows.json",  # T109: the owner's own flows (the leak run's flow writes make it)
}  # all the data folder may hold
CHILD_TIMEOUT = 60
ALERTS_WANT = {"session_waiting": 4, "session_failing": 1}  # the alerts `plant_alerts` leaves (T085; T094 adds one waiting)
# T094 (FR-106, DDR-0005): strings planted in an open `AskUserQuestion` / `ExitPlanMode` call. The marker question may reach
# `GET /api/live` and nothing else (positive control: it must be there); every other string must reach nothing at all.
QUESTION_PATTERNS = {
    "question_marker": "LEAKMARKER question {t} ship it?",
    "question_secret": "Use sk-QCANARY{t} here?",
    "question_header": "LEAKCANARY q-header {t}",
    "option_label": "LEAKCANARY q-label {t}",
    "option_description": "LEAKCANARY q-description {t}",
    "multi_select": "LEAKCANARY q-multi {t}",
    "plan_text": "LEAKCANARY plan {t}",
}
# T143 (FR-142, FR-143, DDR-0012, the eighth exception of NFR-002): strings of easy-brain's files in this run's home folder. The
# `BRAIN_SHOWN` ones are on the guarded `GET /api/brain` answers (positive control, labels start with `BRAIN_OK`) and nowhere else;
# the others, and a report that holds a secret, reach nothing at all.
BRAIN_OK = "brain guarded: "
BRAIN_PATTERNS = {
    "brain_report": "LEAKCANARY brain report {t}",
    "brain_line": "LEAKCANARY brain line {t}",  # T146: in `report_lines` only
    "brain_window": "LEAKCANARY-brain-window-{t}",
    "brain_branch": "LEAKCANARY-brain-branch-{t}",
    "brain_repo": "LEAKCANARY-brain-repo-{t}",
    "brain_hidden_report": "LEAKCANARY brain hidden {t}",
    "brain_secret": "sk-BCANARY{t}",
    "brain_name_window": "sk-BCANARYwindow{t}",  # T147: one secret for each kind of name
    "brain_name_repo": "sk-BCANARYrepo{t}",
    "brain_name_ticket": "sk-BCANARYticket{t}",
    "brain_name_branch": "sk-BCANARYbranch{t}",
    "brain_name_restart": "sk-BCANARYrestart{t}",
    "brain_name_registered": "sk-BCANARYregistered{t}",
    "brain_last": "LEAKCANARY brain last {t}",
    "brain_session": "LEAKCANARY-brain-session-{t}",
    "brain_cwd": "/work/LEAKCANARY-brain-cwd-{t}",
    "brain_head": "LEAKCANARY-brain-head-{t}",
    "brain_path": "/work/LEAKCANARY-brain-path-{t}",
    "brain_reported": "LEAKCANARY-brain-reported-{t}",
    "brain_request": "LEAKCANARY brain request {t}",  # T148: a request's text, its answer, and a secret in each
    "brain_answer": "LEAKCANARY brain answer {t}",
    "brain_request_secret": "sk-BCANARYrequest{t}",
    "brain_answer_secret": "sk-BCANARYanswer{t}",
    "brain_taken_by": "LEAKCANARY-brain-taken-by-{t}",
    "brain_sent": "LEAKCANARY brain sent {t}",  # what `brain()` sends; its fake `easy-brain` writes it to `requests/`
    "brain_question": "LEAKCANARY brain question {t}",  # T149: the shown texts of a question, a secret in each, and what is never shown
    "brain_option": "LEAKCANARY brain option {t}",
    "brain_command": "LEAKCANARY brain command {t}",
    "brain_own_words": "LEAKCANARY brain own words {t}",
    "brain_question_secret": "sk-BCANARYquestion{t}",
    "brain_option_secret": "sk-BCANARYoption{t}",
    "brain_command_secret": "sk-BCANARYcommand{t}",
    "brain_own_secret": "sk-BCANARYown{t}",
    "brain_beside_secret": "LEAKCANARY brain beside {t}",  # the other texts of a question that holds a secret
    "brain_prompt": "LEAKCANARY-brain-prompt-{t}",
    "brain_question_window": "LEAKCANARY-brain-question-window-{t}",
    "brain_reply": "LEAKCANARY brain reply {t}",  # what `brain()` sends as the answer; its fake `easy-brain` writes it to `questions/`
    "brain_stdout": "LEAKCANARY-brain-stdout-{t}",  # T144: what the fake `easy-brain` prints
    "brain_stderr": "LEAKCANARY-brain-stderr-{t}",
    "note_text": "LEAKCANARY note text {t}",  # T164: what `note()` sends; only the fake `easy-note` may see it, no surface
    "note_secret": "sk-NCANARYnote{t}",
    "note_stdout": "LEAKCANARY-note-stdout-{t}",  # what the fake `easy-note` prints
    "note_stderr": "LEAKCANARY-note-stderr-{t}",
}
BRAIN_QUESTION = {"brain_question", "brain_option", "brain_command", "brain_own_words"}
BRAIN_SHOWN = {"brain_report", "brain_line", "brain_window", "brain_branch", "brain_repo", "brain_request", "brain_answer", "brain_last"} | BRAIN_QUESTION  # T184: `loop.json` `last`
# T184 (FR-161, DDR-0014): what easy-brain prints for `next`, an act and a record list (T185) is on the guarded `/api/brain/next`, `/api/brain/run` and `/api/brain/records` answers (and `/api/brain/settings`, T186)
# (labels start with `BRAIN_SAID`), secret-checked, and nowhere else.
BRAIN_SAID = "brain printed: "
BRAIN_PRINTED = {"brain_stdout", "brain_stderr"}
# T103 (FR-115, DDR-0006): strings of an app session. They may appear on the guarded `/api/app-sessions` answers (positive
# control, labels start with `SESSION_OK`) and nowhere else: not in the store, a log, MCP, the CLI, `/api/alerts`, `/api/live`.
SESSION_OK = "sessions guarded: "
SESSION_PATTERNS = {
    "session_prompt": "LEAKCANARY owner prompt {t}",
    "session_message": "LEAKCANARY owner message {t}",
    "session_assistant": "LEAKCANARY assistant text {t}",
    "session_tool_secret": "sk-ant-SCANARY{t}",  # in a tool call's input (not a prompt): no label, no output
    "session_card_command": "LEAKCANARY-card-command-{t}",  # in a permission prompt's input: the card's `input` shows it whole (T103 fix round)
    "session_question": "LEAKCANARY session question {t}?",
    "session_header": "LEAKCANARY s-header {t}",
    "session_option": "LEAKCANARY s-option {t}",
    "session_plan": "LEAKCANARY session plan {t}",
    "session_answer": "LEAKCANARY owner answer {t}",
    "session_note": "LEAKCANARY owner note {t}",
    # T117 (FR-127): the owner's own name for a session. It may be on the guarded name / past answers (`SESSION_OK` labels, in
    # `serve`) and in `session_names.json` (the one owner-only file it lives in); on no other surface (store, logs, MCP, CLI, alerts).
    "session_name": "LEAKCANARY session name {t}",
}
# T133 (FR-138, DDR-0009, the sixth exception of NFR-002): bytes a terminal session's program prints into its PTY, and what the
# owner types. They may reach the page over the guarded WebSocket `GET /api/term/{id}` (positive control, labels start with
# `TERM_OK`) and nothing else: not `GET /api/term-sessions`, the store, a log, MCP, the CLI, `/api/alerts`, `/api/live`.
TERM_OK = "terminal guarded: "
TERM_PATTERNS = {
    "term_secret": "sk-ant-PCANARY{t}",  # printed by the program (an env dump, a tool's output)
    "term_screen": "LEAKCANARY terminal screen {t}",
    "term_typed": "LEAKCANARY terminal typed {t}",  # typed by the owner; the PTY echoes it
}
# T115 (FR-123, DDR-0007, the fifth exception of NFR-002): strings of a session's transcript (the owner's text, the assistant's text,
# a tool's input and output, a Stop hook reply). They may appear on the guarded `GET /api/live/sessions/{id}/transcript` answers
# (positive control, labels start with `TRANSCRIPT_OK`; `transcript_thinking` not even there: thinking blocks are not shown) and on no
# other surface: not the store, a log, `/api/live`, `/api/alerts`, MCP, the CLI.
TRANSCRIPT_OK = "transcript guarded: "
TRANSCRIPT_PATTERNS = {
    "transcript_user": "LEAKCANARY transcript user {t}",
    "transcript_assistant": "LEAKCANARY transcript assistant {t}",
    "transcript_thinking": "LEAKCANARY transcript thinking {t}",
    "transcript_command": "LEAKCANARY transcript command {t}",
    "transcript_write_input": "LEAKCANARY transcript write input {t}",
    "transcript_result": "LEAKCANARY transcript result {t}",
    "transcript_result_block": "LEAKCANARY transcript result block {t}",
    "transcript_secret": "sk-ant-TCANARY{t}",  # in a tool's output: shown unredacted on the route (owner choice: parity), nowhere else
    "transcript_reply": "LEAKCANARY transcript reply {t}",
    # T156 (FR-155): a message a program wrote, one the owner typed while Claude worked, one whose writer is not certain
    "transcript_auto": "LEAKCANARY transcript auto {t}",
    "transcript_queued": "LEAKCANARY transcript queued {t}",
    "transcript_note": "LEAKCANARY transcript note {t}",
    "transcript_past": "LEAKCANARY transcript past {t}",
    # T124 (FR-129, DDR-0008): a sub-agent's own file. Its strings may appear on the guarded `?agent=` answer only (not on the main
    # answer, not on the `/agents` list); the meta file's `description` on no surface at all (FR-082: never read).
    "transcript_agent_text": "LEAKCANARY transcript agent text {t}",
    "transcript_agent_input": "LEAKCANARY transcript agent input {t}",
    "transcript_agent_result": "LEAKCANARY transcript agent result {t}",
    "transcript_agent_secret": "sk-ant-ACANARY{t}",
    "transcript_agent_description": "LEAKCANARY transcript agent description {t}",
}
TRANSCRIPT_AGENT = [n for n in TRANSCRIPT_PATTERNS if n.startswith("transcript_agent_")]
TRANSCRIPT_NOWHERE = ("transcript_thinking", "transcript_agent_description")  # not on the guarded answers either
TRANSCRIPT_AGENT_SHOWN = [n for n in TRANSCRIPT_AGENT if n != "transcript_agent_description"]  # on the agent's answer
TRANSCRIPT_SHOWN = [n for n in TRANSCRIPT_PATTERNS if n not in ("transcript_thinking", "transcript_past", *TRANSCRIPT_AGENT)]  # on the live session's answer
TRANSCRIPT_AGENT_ID = "a1addd7ec56e8f010"
TRANSCRIPT_AGENT_CALL = "toolu_t124_parent"
TRANSCRIPT_LIVE_ID = "00000000-0000-4000-8000-0000000000c1"
TRANSCRIPT_PAST_ID = "00000000-0000-4000-8000-0000000000c2"
TRANSCRIPT_CHILD_ID = "00000000-0000-4000-8000-0000000000d3"  # T196: a sub-process the live one started with a slash command
TRANSCRIPT_ALERTS_ID = "00000000-0000-4000-8000-0000000000c3"
# T106 (FR-114, FR-115, DDR-0006): strings of an answer-bridge conversation (a `hook ask` that waits for the owner). Each may be on
# `GET /api/live` while its hook waits (the typed ones never are) and on `hook ask`'s stdout when the owner picked or typed it
# (`BRIDGE_LIVE`, `BRIDGE_HOOK`); on every other surface (the other routes, the store, logs, alerts, CLI output) none may be.
# A permission card shows the tool and its whole `input` (a `Bash` command is the raw `command`; the Bash `description` is not shown):
# `input` is allowed on `GET /api/live` and nowhere else, and `hook ask` prints no tool input for a permission.
BRIDGE_PATTERNS = {
    "bridge_question": "BRIDGEMARKER question {t} which one?",
    "bridge_header": "BRIDGECANARY header {t}",
    "bridge_label_picked": "BRIDGECANARY picked {t}",
    "bridge_label_other": "BRIDGECANARY unpicked {t}",
    "bridge_description": "BRIDGECANARY description {t}",
    "bridge_other_text": "BRIDGECANARY typed {t}",
    "bridge_command": "BRIDGECANARY command {t}",
    "bridge_tool_description": "BRIDGECANARY tooldesc {t}",
    "bridge_deny_message": "BRIDGECANARY deny {t}",
    "bridge_last": "BRIDGECANARY last assistant text {t}",  # T111: a Stop hook's `last_assistant_message`
    "bridge_reply": "BRIDGECANARY owner reply {t}",  # T111: the owner's reply to an idle session
    "bridge_queued": "BRIDGECANARY queued text {t}",  # T116 (FR-125): the owner's text queued for a busy terminal session
    "bridge_proc_name": "BRIDGECANARY session name {t}",  # T116 (FR-124): the `name` of a session's process file
    "bridge_proc_cwd": "BRIDGECANARY proc cwd {t}",  # T116: other fields of the process file and the `*.key` file beside it: on no surface
    "bridge_proc_key": "BRIDGECANARY proc key {t}",
}
BRIDGE_LIVE = {"bridge_question", "bridge_header", "bridge_label_picked", "bridge_label_other", "bridge_description", "bridge_command", "bridge_last",
               "bridge_queued", "bridge_proc_name"}  # fmt: skip
# The documented PreToolUse output returns the tool's own input (`updatedInput`: the whole `questions` array, with header, labels and
# descriptions) plus `answers`, so those come back on `hook ask`'s stdout (to Claude Code only); the permission command is not echoed.
# T111 (FR-121): the last assistant text (`pending_reply.last`) is on `GET /api/live` only; the owner's reply text is on `hook ask`'s stdout
# only (`{"decision":"block","reason":<reply>}`), never on `GET /api/live`.
# T116 (FR-124, FR-125): the queued text is on `GET /api/live` (`queued`) and on `hook ask`'s stdout (the block JSON at the turn end); the process
# file's name is on `GET /api/live` only (`proc.name`).
BRIDGE_HOOK = (BRIDGE_LIVE - {"bridge_command", "bridge_last", "bridge_proc_name"}) | {"bridge_other_text", "bridge_deny_message", "bridge_reply"}
# T094 fix round: the only surfaces where the marker question may be (the main server's live answers; the alerts server's
# is in `run.live_only`), by exact label, never by a part of it.
LIVE_ANSWER_LABELS = frozenset(f"api GET /api/live ({label}, first message)" for label in ("query token", "header token", "resume"))
# T094 fix round: the main canaries the alerts server's `GET /api/live` answer names on purpose (`plant_alerts`, DDR-0004): a
# project folder and a tool name (`api_key`), a session id (`claude_json_env_secret`), the 64-character project folder that ends
# in `message_text`. Only these planted strings are cut out of that answer before every main canary is looked for in it.
ALERTS_LIVE_EXPECTED = ("api_key", "claude_json_env_secret", "message_text")
NO_BUS = "unix:path=/nonexistent/leak-rs-no-bus"  # a session bus address that leads nowhere
SIDECARS = {"store.sqlite-shm", "store.sqlite-wal"}
SERVER_TIMEOUT = 300
API_ROUTE = re.compile(r'\.route\(\s*"(/api/[^"]+)"')  # T050: also a route whose path is on the next line
# Every `/api/*` route of the Rust server -> query variants (the Python suite's API_CALLS for these routes, plus bad input).
API_CALLS: dict[str, list[str]] = {
    "/api/version": [""],
    "/api/usage/summary": ["", "?since=2026-01-01", "?until=2027-01-01", "?workspace=acme", "?workspace=nope",
                           "?account=1", "?account=nope", "?account=1&workspace=acme", "?since=garbage"],
    "/api/usage/breakdown": ["?by=day", "?by=model", "?by=project", "?by=tool", "?by=bad", "?by=project&workspace=acme",
                             "?by=day&account=1", "?by=day&account=nope", "", "?by=day&since=2026-01-01"],
    "/api/usage/outliers": ["", "?since=2026-01-01", "?workspace=acme", "?account=1", "?account=nope"],
    "/api/usage/sessions": ["", "?since=2026-01-01", "?until=2027-01-01", "?workspace=acme", "?account=1", "?account=nope"],
    "/api/workspaces": [""],
    "/api/workspaces/unassigned": [""],
    "/api/workspaces/{id}": [""],  # asked literally with GET (the 405); the writes are in WRITE_CALLS and GUARD_CALLS
    "/api/accounts/create": [""],  # T132: asked with GET (the 405); the writes are in GUARD_CALLS, WRITE_CALLS and `connectors()`
    "/api/accounts/{id}/confirm": [""],
    "/api/accounts/{id}/ignore": [""],
    "/api/accounts/{id}/workspaces": [""],
    "/api/connectors": ["", "?workspace=acme"],
    "/api/connectors/legacy": [""],  # T050: no keychain in this run: the fixed 503; the keychain run is `connectors()`
    "/api/connectors/{id}": [""],  # asked literally with GET (the 405); the writes are in `connectors()`
    "/api/connectors/{id}/move": [""],
    "/api/connectors/{id}/alias": [""],
    "/api/warnings": ["", "?workspace=acme", "?account=1", "?account=nope", "?workspace=nope"],
    "/api/plan": ["", "?workspace=acme", "?account=1", "?account=nope"],
    "/api/kit": ["", "?workspace=acme", "?account=1", "?account=nope", "?workspace=nope"],
    "/api/kit/workspaces": ["", "?since=2026-01-01&until=2027-01-01", "?account=1", "?account=nope", "?since=garbage"],
    "/api/kit/reports": [""],
    "/api/kit/workflow": [""],  # T108: a constant table (skill names, agent names, gate texts); T109: plus the owner's flows.json of this run's data folder (the WRITE_CALLS below make it); no repo, store or message is read
    "/api/kit/flow-names": [""],  # T167: names only (the kit's, the live tail's call labels, the store's tool names and Bash first words), each past the FR-081 label rule and the secret check
    "/api/kit/flows/{id}": [""],  # T109: asked literally with GET (the 405); the PUT and DELETE are in WRITE_CALLS / GUARD_CALLS
    "/api/kit/flow-projects": [""],  # T109: asked literally with GET (the 405); the PUT is in WRITE_CALLS / GUARD_CALLS
    "/api/kit/report-files": ["", "?workspace=acme&repo_no=0&folder=reports", "?workspace=acme&repo_no=0&folder=..",
                              "?workspace=acme&repo_no=1e3&folder=reports"],
    "/api/kit/report-file": ["", "?workspace=acme&repo_no=0&folder=reports&path=index.html",
                             "?workspace=acme&repo_no=0&folder=reports&path=..%2f..%2fsecret.txt",
                             "?workspace=acme&repo_no=0&folder=reports&path=%2fetc%2fpasswd"],
    "/api/reports": [""],
    "/api/reports/{id}": [""],  # asked literally (not digits: the 404); the numeric ids are in GUARD_CALLS
    "/api/first-run": [""],
    "/api/board": ["", "?workspace=acme", "?account=1", "?account=nope", "?workspace=nope"],
    "/api/memory-graph": ["", "?project=nope", "?project=%2Ftmp", "?project="],
    "/api/accounts": ["", "?by=provider", "?by=bad", "?by="],
    "/api/sync": ["", "?account=1", "?account=99", "?account=nope", "?account=99999999999999999999"],
    "/api/dirs": ["", "?path=%2F", "?path=%2Fproc%2Fself", "?path=%2Fdev", "?path=relative", "?path=%00", "?path=%2Ftmp%2F..%2Ftmp%2F"],
    "/api/jobs": [""],
    "/api/jobs/preview": [""],  # T172: asked literally with GET (the 405); the POST is in WRITE_CALLS / GUARD_CALLS
    "/api/jobs/{id}": [""],  # T172: asked literally with GET (the 405); PUT and DELETE are in WRITE_CALLS / GUARD_CALLS
    "/api/jobs/{id}/pause": [""],  # T172: likewise (the 405)
    "/api/jobs/{id}/resume": [""],  # T172: likewise
    "/api/jobs/{id}/run": [""],  # T172: likewise
    "/api/jobs/{id}/output": [""],  # T172: asked literally (an id that is no id: the 404)
    "/api/brain": [],  # T143: asked by `brain()`, whose answers may hold the planted report and names
    "/api/brain/answer": [""],  # T149: asked literally with GET (the 405); the POST is in WRITE_CALLS / GUARD_CALLS and `brain()`
    "/api/brain/chat": [""],  # T150: asked literally with GET (the 405); the POST is in WRITE_CALLS / GUARD_CALLS and `brain()`
    "/api/brain/window": [""],  # T150: likewise
    "/api/brain/request": [""],  # T148: asked literally with GET (the 405); the POST is in WRITE_CALLS / GUARD_CALLS and `brain()`
    "/api/brain/state": [""],  # T144: asked literally with GET (the 405); the POST is in WRITE_CALLS / GUARD_CALLS and `brain()`
    "/api/brain/next": [],  # T184: asked by `brain()`, which plants the fake easy-brain that it runs
    "/api/brain/run": [""],  # T184: asked literally with GET (the 405); the POST is in `brain()`
    "/api/brain/records": ["", "?of=x"],  # T185: refused before any run; `?of=memory` is asked by `brain()`, with its fake easy-brain
    "/api/brain/settings": [],  # T186: asked by `brain()`, with its fake easy-brain
    "/api/note": [""],  # T164: asked literally with GET (the 405); the POST is in WRITE_CALLS / GUARD_CALLS and `note()`
    "/api/repos/addons": ["", "?workspace=acme&repo_no=0", "?workspace=acme&repo_no=9", "?workspace=nope&repo_no=0", "?workspace=acme&repo_no=-1"],  # T175: read only (its `.mcp.json`); the POST is in WRITE_CALLS / GUARD_CALLS, refused only, so the fake `claude` never runs it
    "/api/store/health": [""],  # T059: also over a store planted with canaries, in `store_check`
    "/api/live/sessions/{id}/transcript": ["", "?after=x", "?before=x", "?after=1&before=2", "?agent=x", "?agent=..%2Fx", "?agent="],  # T115, T124: asked literally (an id that is no id: the 404); the real ones are in `serve`
    "/api/live/sessions/{id}/agents": [""],  # T124 (FR-129): likewise; the real one is in `transcripts`
    "/api/live/sessions/{id}/processes": [""],  # T196 (FR-167): likewise
    "/api/live": [],  # a stream that never ends: read bounded by `live_first` (the first message, then close), T056
    "/api/machine": [""],  # T072: the in-memory machine status history; no store, no path
    "/api/effectiveness": ["", "?since=2026-01-01", "?workspace=acme", "?account=1", "?account=nope", "?since=garbage"],  # T075
    "/api/limits/history": [""],  # T073: the in-memory plan-limit history; no store, no path
    "/api/alerts": [""],  # T074: the in-memory alert list; no store, no path
    "/api/alerts/pause": [""],  # T074: asked literally with GET (the 405); the POST is in WRITE_CALLS / GUARD_CALLS
    "/api/agent-run": [""],  # T091: the state; the setting is off in this run's data folder, so no `claude` ever starts
    "/api/agent-run/setting": [""],  # T091: asked literally with GET (the 405); the PUT is in WRITE_CALLS / GUARD_CALLS
    "/api/agent-run/stop": [""],  # T091: asked literally with GET (the 405); the POST is in WRITE_CALLS / GUARD_CALLS
    "/api/app-sessions": [""],  # T103: the list (empty here: no session is started in this run's data folder)
    "/api/app-sessions/{id}": [""],  # T103: asked literally (a 404, no such session)
    "/api/app-sessions/{id}/message": [""],  # T103: the writes asked literally with GET (the 405)
    "/api/app-sessions/{id}/interrupt": [""],
    "/api/app-sessions/{id}/stop": [""],
    "/api/app-sessions/{id}/answer": [""],
    "/api/app-sessions/{id}/close": [""],
    "/api/app-sessions/{id}/model": [""],  # T126: the steering writes asked literally with GET (the 405)
    "/api/app-sessions/{id}/mode": [""],
    "/api/app-sessions/{id}/effort": [""],
    "/api/app-sessions/{id}/context": [""],  # T126: asked literally (a 404, no such session)
    "/api/hooks": [""],  # T106: the account list with the hook state and the entry text; nothing of a prompt
    "/api/answer": [""],  # T106: asked literally with GET (the 405); the POST is in WRITE_CALLS / GUARD_CALLS
    "/api/answer/release": [""],  # T106: asked literally with GET (the 405); the POST is in WRITE_CALLS / GUARD_CALLS
    "/api/reply": [""],  # T111: asked literally with GET (the 405); the POST is in WRITE_CALLS / GUARD_CALLS
    "/api/reply/release": [""],
    "/api/reply/watch": [""],
    "/api/reply/mark": [""],
    "/api/sessions/past": ["", "?project=leak-check&kind=terminal&branch=main", "?from=2026-01-01&to=2027-01-01", "?kind=bad", "?kind=app", "?kind=headless", "?from=2000-01-01", "?from=2000-01-01&kind=terminal", "?from=garbage",
                           "?to=garbage", "?before=garbage", "?before=2026-02-01T09%3A00%3A00Z%7Cx", "?account=nope", "?account=1", "?project=%0A"],  # T117
    "/api/sessions/{id}/name": [""],  # T117: asked literally with GET (the 405); the PUT is in WRITE_CALLS / GUARD_CALLS
    "/api/reply/queue": [""],  # T116: asked literally with GET (the 405); the POST is in WRITE_CALLS / GUARD_CALLS
    "/api/live/sessions/{id}/stop": [""],  # T116: asked literally with GET (the 405); the POST is in WRITE_CALLS / GUARD_CALLS
    "/api/live/sessions/{id}/send": [""],  # T198: likewise
    "/api/term-sessions": [""],  # T133: the list (empty here: no terminal session is started in this run's data folder)
    "/api/term-sessions/{id}/stop": [""],  # T133: asked literally with GET (the 405); the POST is in WRITE_CALLS / GUARD_CALLS
    "/api/term/{id}": [""],  # T133: the WebSocket asked as a plain GET (no upgrade: refused); a real socket is in `term_sessions()`
}  # fmt: skip
# Requests the guard or the static fallback answers: (label, method, path, header changes; None drops a header).
GUARD_CALLS = [
    ("no token", "GET", "/api/usage/summary", {"x-dashboard-token": None}),
    ("wrong token", "GET", "/api/usage/summary", {"x-dashboard-token": "wrong"}),
    ("wrong host", "GET", "/api/usage/summary", {"Host": "localhost:1"}),
    ("wrong origin", "GET", "/api/usage/summary", {"Origin": "http://evil.invalid"}),
    ("workspace add without a body", "POST", "/api/workspaces", {}),
    ("workspace add no token", "POST", "/api/workspaces", {"x-dashboard-token": None}),
    ("workspace edit no token", "PATCH", "/api/workspaces/2", {"x-dashboard-token": None}),
    ("workspace delete foreign origin", "DELETE", "/api/workspaces/2", {"Origin": "http://evil.invalid"}),
    ("account add no token", "POST", "/api/accounts", {"x-dashboard-token": None}),
    ("account create no token", "POST", "/api/accounts/create", {"x-dashboard-token": None}),
    ("account confirm wrong host", "POST", "/api/accounts/1/confirm", {"Host": "localhost:1"}),
    ("account ignore no token", "POST", "/api/accounts/1/ignore", {"x-dashboard-token": None}),
    ("account workspaces foreign origin", "PUT", "/api/accounts/1/workspaces", {"Origin": "http://evil.invalid"}),
    ("workspace read method", "GET", "/api/workspaces/2", {}),
    ("unknown route", "GET", "/api/nope", {}),
    ("answer no token", "POST", "/api/answer", {"x-dashboard-token": None}),
    ("answer release foreign origin", "POST", "/api/answer/release", {"Origin": "http://evil.invalid"}),
    ("reply no token", "POST", "/api/reply", {"x-dashboard-token": None}),  # T111
    ("reply release foreign origin", "POST", "/api/reply/release", {"Origin": "http://evil.invalid"}),
    ("reply watch no token", "POST", "/api/reply/watch", {"x-dashboard-token": None}),
    ("reply mark wrong host", "POST", "/api/reply/mark", {"Host": "localhost:1"}),
    ("reply write method", "DELETE", "/api/reply", {}),
    ("reply queue no token", "POST", "/api/reply/queue", {"x-dashboard-token": None}),  # T116
    ("reply queue foreign origin", "POST", "/api/reply/queue", {"Origin": "http://evil.invalid"}),
    ("live session stop no token", "POST", "/api/live/sessions/x/stop", {"x-dashboard-token": None}),
    ("live session stop wrong host", "POST", "/api/live/sessions/x/stop", {"Host": "localhost:1"}),
    ("live session stop write method", "DELETE", "/api/live/sessions/x/stop", {}),
    ("live session send no token", "POST", "/api/live/sessions/x/send", {"x-dashboard-token": None}),  # T198
    ("live session send wrong host", "POST", "/api/live/sessions/x/send", {"Host": "localhost:1"}),
    ("live session send foreign origin", "POST", "/api/live/sessions/x/send", {"Origin": "http://evil.invalid"}),
    ("live session send write method", "DELETE", "/api/live/sessions/x/send", {}),
    ("hooks write no token", "PUT", "/api/hooks", {"x-dashboard-token": None}),
    ("live no token", "GET", "/api/live", {"x-dashboard-token": None}),
    ("live write method", "POST", "/api/live", {}),
    ("brain no token", "GET", "/api/brain", {"x-dashboard-token": None}),  # T143
    ("brain wrong host", "GET", "/api/brain", {"Host": "localhost:1"}),
    ("brain foreign origin", "GET", "/api/brain", {"Origin": "http://evil.invalid"}),
    ("brain write method", "POST", "/api/brain", {}),
    ("brain switch no token", "POST", "/api/brain/state", {"x-dashboard-token": None}),  # T144
    ("brain switch foreign origin", "POST", "/api/brain/state", {"Origin": "http://evil.invalid"}),
    ("brain request no token", "POST", "/api/brain/request", {"x-dashboard-token": None}),  # T148
    ("brain request foreign origin", "POST", "/api/brain/request", {"Origin": "http://evil.invalid"}),
    ("brain answer no token", "POST", "/api/brain/answer", {"x-dashboard-token": None}),  # T149
    ("brain answer foreign origin", "POST", "/api/brain/answer", {"Origin": "http://evil.invalid"}),
    ("brain chat no token", "POST", "/api/brain/chat", {"x-dashboard-token": None}),  # T150
    ("brain chat foreign origin", "POST", "/api/brain/chat", {"Origin": "http://evil.invalid"}),
    ("brain window no token", "POST", "/api/brain/window", {"x-dashboard-token": None}),
    ("brain window foreign origin", "POST", "/api/brain/window", {"Origin": "http://evil.invalid"}),
    ("note no token", "POST", "/api/note", {"x-dashboard-token": None}),  # T164
    ("jobs create no token", "POST", "/api/jobs", {"x-dashboard-token": None}),  # T172
    ("jobs create wrong host", "POST", "/api/jobs", {"Host": "localhost:1"}),
    ("jobs create foreign origin", "POST", "/api/jobs", {"Origin": "http://evil.invalid"}),
    ("jobs edit no token", "PUT", "/api/jobs/0a1b2c3d", {"x-dashboard-token": None}),
    ("jobs delete no token", "DELETE", "/api/jobs/0a1b2c3d", {"x-dashboard-token": None}),
    ("jobs pause no token", "POST", "/api/jobs/0a1b2c3d/pause", {"x-dashboard-token": None}),
    ("jobs resume no token", "POST", "/api/jobs/0a1b2c3d/resume", {"x-dashboard-token": None}),
    ("jobs run no token", "POST", "/api/jobs/0a1b2c3d/run", {"x-dashboard-token": None}),
    ("jobs run foreign origin", "POST", "/api/jobs/0a1b2c3d/run", {"Origin": "http://evil.invalid"}),
    ("jobs output no token", "GET", "/api/jobs/0a1b2c3d/output", {"x-dashboard-token": None}),
    ("jobs preview no token", "POST", "/api/jobs/preview", {"x-dashboard-token": None}),
    ("note wrong host", "POST", "/api/note", {"Host": "localhost:1"}),
    ("note foreign origin", "POST", "/api/note", {"Origin": "http://evil.invalid"}),
    ("addons no token", "POST", "/api/repos/addons", {"x-dashboard-token": None}),  # T175
    ("addons wrong host", "POST", "/api/repos/addons", {"Host": "localhost:1"}),
    ("addons foreign origin", "POST", "/api/repos/addons", {"Origin": "http://evil.invalid"}),
    ("transcript no token", "GET", f"/api/live/sessions/{TRANSCRIPT_LIVE_ID}/transcript", {"x-dashboard-token": None}),  # T115
    ("transcript wrong token", "GET", f"/api/live/sessions/{TRANSCRIPT_LIVE_ID}/transcript", {"x-dashboard-token": "wrong"}),
    ("transcript wrong host", "GET", f"/api/live/sessions/{TRANSCRIPT_LIVE_ID}/transcript", {"Host": "localhost:1"}),
    ("transcript foreign origin", "GET", f"/api/live/sessions/{TRANSCRIPT_LIVE_ID}/transcript", {"Origin": "http://evil.invalid"}),
    ("transcript write method", "POST", f"/api/live/sessions/{TRANSCRIPT_LIVE_ID}/transcript", {}),
    ("transcript agent no token", "GET", f"/api/live/sessions/{TRANSCRIPT_LIVE_ID}/transcript?agent={TRANSCRIPT_AGENT_ID}", {"x-dashboard-token": None}),  # T124
    ("transcript agent wrong host", "GET", f"/api/live/sessions/{TRANSCRIPT_LIVE_ID}/transcript?agent={TRANSCRIPT_AGENT_ID}", {"Host": "localhost:1"}),
    ("agents no token", "GET", f"/api/live/sessions/{TRANSCRIPT_LIVE_ID}/agents", {"x-dashboard-token": None}),
    ("agents wrong token", "GET", f"/api/live/sessions/{TRANSCRIPT_LIVE_ID}/agents", {"x-dashboard-token": "wrong"}),
    ("agents wrong host", "GET", f"/api/live/sessions/{TRANSCRIPT_LIVE_ID}/agents", {"Host": "localhost:1"}),
    ("agents foreign origin", "GET", f"/api/live/sessions/{TRANSCRIPT_LIVE_ID}/agents", {"Origin": "http://evil.invalid"}),
    ("agents write method", "POST", f"/api/live/sessions/{TRANSCRIPT_LIVE_ID}/agents", {}),
    ("processes no token", "GET", f"/api/live/sessions/{TRANSCRIPT_LIVE_ID}/processes", {"x-dashboard-token": None}),  # T196
    ("processes wrong token", "GET", f"/api/live/sessions/{TRANSCRIPT_LIVE_ID}/processes", {"x-dashboard-token": "wrong"}),
    ("processes wrong host", "GET", f"/api/live/sessions/{TRANSCRIPT_LIVE_ID}/processes", {"Host": "localhost:1"}),
    ("processes foreign origin", "GET", f"/api/live/sessions/{TRANSCRIPT_LIVE_ID}/processes", {"Origin": "http://evil.invalid"}),
    ("processes write method", "POST", f"/api/live/sessions/{TRANSCRIPT_LIVE_ID}/processes", {}),
    ("report id", "GET", "/api/reports/1", {}),
    ("report id too long", "GET", "/api/reports/1000000000000000000", {}),
    ("report write method", "DELETE", "/api/reports/1", {}),
    ("report file write method", "POST", "/api/kit/report-file?workspace=acme&repo_no=0&folder=reports&path=index.html", {}),
    ("report files no token", "GET", "/api/kit/report-files?workspace=acme&repo_no=0&folder=reports", {"x-dashboard-token": None}),
    ("account add without a body", "POST", "/api/accounts", {}),
    ("account create without a body", "POST", "/api/accounts/create", {}),
    ("sync apply without a body", "POST", "/api/sync", {}),
    ("account workspaces without a body", "PUT", "/api/accounts/1/workspaces", {}),
    ("dirs write method", "POST", "/api/dirs", {}),
    ("jobs write method", "DELETE", "/api/jobs", {}),
    ("store health write method", "POST", "/api/store/health", {}),
    ("store health no token", "GET", "/api/store/health", {"x-dashboard-token": None}),
    ("store health head", "HEAD", "/api/store/health", {}),
    ("board write method", "POST", "/api/board", {}),
    ("memory graph no token", "GET", "/api/memory-graph", {"x-dashboard-token": None}),
    ("dirs no token", "GET", "/api/dirs", {"x-dashboard-token": None}),
    ("static index", "GET", "/", {"x-dashboard-token": None}),
    ("static file", "GET", "/index.html", {"x-dashboard-token": None}),
    ("static missing", "GET", "/nope.js", {"x-dashboard-token": None}),
    ("static dotfile", "GET", "/.env", {"x-dashboard-token": None}),
    ("static traversal", "GET", "/%2e%2e/%2e%2e/etc/passwd", {"x-dashboard-token": None}),
    ("double slash", "GET", "//api/version", {"x-dashboard-token": None}),
    ("agent run no token", "GET", "/api/agent-run", {"x-dashboard-token": None}),  # T091
    ("agent run setting no token", "PUT", "/api/agent-run/setting", {"x-dashboard-token": None}),
    ("agent run start no token", "POST", "/api/agent-run", {"x-dashboard-token": None}),
    ("agent run stop no token", "POST", "/api/agent-run/stop", {"x-dashboard-token": None}),
    ("agent run start foreign origin", "POST", "/api/agent-run", {"Origin": "http://evil.invalid"}),
    ("agent run write method", "DELETE", "/api/agent-run", {}),
    ("flow put no token", "PUT", "/api/kit/flows/leak-check", {"x-dashboard-token": None}),  # T109
    ("flow delete no token", "DELETE", "/api/kit/flows/leak-check", {"x-dashboard-token": None}),
    ("flow projects no token", "PUT", "/api/kit/flow-projects", {"x-dashboard-token": None}),
    ("flow put foreign origin", "PUT", "/api/kit/flows/leak-check", {"Origin": "http://evil.invalid"}),
    ("flow write method", "POST", "/api/kit/flows/leak-check", {}),
    ("flow names no token", "GET", "/api/kit/flow-names", {"x-dashboard-token": None}),  # T167
    ("flow names foreign origin", "GET", "/api/kit/flow-names", {"Origin": "http://evil.invalid"}),
    ("agent run start without a body", "POST", "/api/agent-run", {}),
    ("app sessions no token", "GET", "/api/app-sessions", {"x-dashboard-token": None}),  # T103
    ("app session start no token", "POST", "/api/app-sessions", {"x-dashboard-token": None}),
    ("terminal start no token", "POST", "/api/term-sessions", {"x-dashboard-token": None}),  # T133
    ("terminal start foreign origin", "POST", "/api/term-sessions", {"Origin": "http://evil.invalid"}),
    ("terminal socket foreign origin", "GET", "/api/term/abc", {"Origin": "http://evil.invalid", "x-dashboard-token": None}),
    ("terminal socket rebinding host", "GET", "/api/term/abc", {"Host": "evil.invalid:80", "x-dashboard-token": None}),
    ("app session stop no token", "POST", "/api/app-sessions/x/stop", {"x-dashboard-token": None}),
    ("app session start foreign origin", "POST", "/api/app-sessions", {"Origin": "http://evil.invalid"}),
    ("app session query token", "GET", "/api/app-sessions?token=x", {"x-dashboard-token": None}),
    ("app session prompt route no bearer", "POST", "/app-session-mcp/x", {"x-dashboard-token": None}),  # 401: its own secret
    ("app session prompt route get", "GET", "/app-session-mcp/x", {"x-dashboard-token": None}),
    ("past sessions no token", "GET", "/api/sessions/past", {"x-dashboard-token": None}),  # T117
    ("past sessions write method", "POST", "/api/sessions/past", {}),
    ("session name no token", "PUT", "/api/sessions/x/name", {"x-dashboard-token": None}),
    ("session name foreign origin", "PUT", "/api/sessions/x/name", {"Origin": "http://evil.invalid"}),
    ("session name wrong host", "PUT", "/api/sessions/x/name", {"Host": "localhost:1"}),
    ("session name write method", "DELETE", "/api/sessions/x/name", {}),
    ("app session prompt route foreign host", "POST", "/app-session-mcp/x", {"Host": "evil.invalid:80"}),
]
# The write routes (T048) with a body: (label, method, path, body). `{key}` is the planted API key: a refused write must not
# echo it, store it or log it. The accepted ones carry harmless text only.
WRITE_CALLS = [
    ("workspace add", "POST", "/api/workspaces", '{"name":"leak-check","description":"plain text","repos":["/leak/check"]}'),
    ("workspace add key as name", "POST", "/api/workspaces", '{"name":"{key}"}'),
    ("workspace add key as colour", "POST", "/api/workspaces", '{"name":"x","color":"{key}"}'),
    ("workspace add key as repo", "POST", "/api/workspaces", '{"name":"x","repos":["{key}","/{key}"]}'),
    ("workspace add key as field", "POST", "/api/workspaces", '{"name":"x","{key}":1}'),
    ("workspace add key not JSON", "POST", "/api/workspaces", '{{key}'),
    ("workspace edit key as name", "PATCH", "/api/workspaces/2", '{"name":"{key}"}'),
    ("workspace edit key as text", "PATCH", "/api/workspaces/2", '{"description":["{key}"],"icon":"{key}"}'),
    ("workspace edit key as confirm", "PATCH", "/api/workspaces/2", '{"confirm":"{key}"}'),
    ("workspace edit unknown", "PATCH", "/api/workspaces/999", '{"description":"{key}"}'),
    ("answer key as id", "POST", "/api/answer", '{"id":"{key}","confirmed":true,"decision":"allow"}'),
    ("answer key as field", "POST", "/api/answer", '{"id":"x","confirmed":true,"{key}":1}'),
    ("answer key as decision", "POST", "/api/answer", '{"id":"x","confirmed":true,"decision":"{key}"}'),
    ("release key as id", "POST", "/api/answer/release", '{"id":"{key}","confirmed":true}'),
    ("reply key as id", "POST", "/api/reply", '{"id":"{key}","text":"x","confirmed":true}'),  # T111
    ("reply key as text", "POST", "/api/reply", '{"id":"x","text":"{key}","confirmed":true}'),
    ("reply key as field", "POST", "/api/reply", '{"id":"x","text":"x","confirmed":true,"{key}":1}'),
    ("reply key as text type", "POST", "/api/reply", '{"id":"x","text":["{key}"],"confirmed":true}'),
    ("reply release key as id", "POST", "/api/reply/release", '{"id":"{key}","confirmed":true}'),
    ("reply watch key as session", "POST", "/api/reply/watch", '{"session_id":"{key}","confirmed":true}'),
    ("reply mark key as session", "POST", "/api/reply/mark", '{"session_id":"{key}","on":true,"confirmed":true}'),
    ("reply mark key as on", "POST", "/api/reply/mark", '{"session_id":"x","on":"{key}","confirmed":true}'),
    ("reply queue key as session", "POST", "/api/reply/queue", '{"session_id":"{key}","text":"x","confirmed":true}'),  # T116
    ("reply queue key as text", "POST", "/api/reply/queue", '{"session_id":"x","text":"{key}","confirmed":true}'),
    ("reply queue key as field", "POST", "/api/reply/queue", '{"session_id":"x","text":"x","confirmed":true,"{key}":1}'),
    ("reply queue key as text type", "POST", "/api/reply/queue", '{"session_id":"x","text":["{key}"],"confirmed":true}'),
    ("live session stop key as id", "POST", "/api/live/sessions/{key}/stop", '{"confirmed":true}'),
    ("live session stop key as field", "POST", "/api/live/sessions/x/stop", '{"confirmed":true,"{key}":1}'),
    ("live session stop force key as type", "POST", "/api/live/sessions/x/stop", '{"confirmed":true,"force":"{key}"}'),
    ("live session stop force key as id", "POST", "/api/live/sessions/{key}/stop", '{"confirmed":true,"force":true}'),
    ("live session send key as id", "POST", "/api/live/sessions/{key}/send", '{"text":"x","confirmed":true}'),  # T198
    ("live session send key as text", "POST", "/api/live/sessions/x/send", '{"text":"{key}","confirmed":true}'),
    ("live session send key as field", "POST", "/api/live/sessions/x/send", '{"text":"x","confirmed":true,"{key}":1}'),
    ("live session send key as text type", "POST", "/api/live/sessions/x/send", '{"text":["{key}"],"confirmed":true}'),
    ("hooks key as account", "PUT", "/api/hooks", '{"account":"{key}","on":true,"confirmed":true}'),
    ("hooks key as field", "PUT", "/api/hooks", '{"account":"1","on":true,"confirmed":true,"{key}":1}'),
    ("workspace delete plan", "DELETE", "/api/workspaces/2", ""),
    ("workspace delete key as confirm", "DELETE", "/api/workspaces/2", '{"confirm":"{key}"}'),
    ("workspace delete key as id", "DELETE", "/api/workspaces/{key}", '{"confirm":true}'),
    ("account add key as path", "POST", "/api/accounts", '{"path":"{key}"}'),
    ("account add key as absolute path", "POST", "/api/accounts", '{"path":"/{key}"}'),
    ("account add key as type", "POST", "/api/accounts", '{"path":["{key}"]}'),
    ("account create key as name", "POST", "/api/accounts/create", '{"name":"{key}"}'),
    ("account create key as type", "POST", "/api/accounts/create", '{"name":["{key}"]}'),
    ("account create key as field", "POST", "/api/accounts/create", '{"name":"leak-field","{key}":1}'),
    ("account confirm key as type", "POST", "/api/accounts/1/confirm", '{"label":["{key}"]}'),
    ("account confirm unknown", "POST", "/api/accounts/999/confirm", '{"label":"{key}"}'),
    ("account confirm key as id", "POST", "/api/accounts/{key}/confirm", '{"label":"x"}'),
    ("account ignore unknown", "POST", "/api/accounts/999/ignore", '{"label":"{key}"}'),
    ("account ignore key as confirm", "POST", "/api/accounts/1/ignore", '{"confirm":"{key}"}'),
    ("account workspaces key as name", "PUT", "/api/accounts/1/workspaces", '{"workspaces":["{key}"]}'),
    ("account workspaces key as type", "PUT", "/api/accounts/1/workspaces", '{"workspaces":"{key}"}'),
    ("account workspaces accepted", "PUT", "/api/accounts/1/workspaces", '{"workspaces":["leak-check"]}'),
    # T144: every one is refused, so nothing runs; `brain()` makes the calls that run the fake `easy-brain`
    ("brain switch key as on", "POST", "/api/brain/state", '{"on":"{key}","confirmed":true}'),
    ("brain switch key as confirmed", "POST", "/api/brain/state", '{"on":true,"confirmed":"{key}"}'),
    ("brain switch key as field", "POST", "/api/brain/state", '{"on":true,"confirmed":true,"{key}":1}'),
    ("brain switch key not JSON", "POST", "/api/brain/state", '{{key}'),
    # T148: refused too; the text of an accepted one is in `brain()`
    ("brain request key unconfirmed", "POST", "/api/brain/request", '{"text":"{key}"}'),
    ("brain request key as confirmed", "POST", "/api/brain/request", '{"text":"x","confirmed":"{key}"}'),
    ("brain request key as field", "POST", "/api/brain/request", '{"text":"x","confirmed":true,"{key}":1}'),
    ("brain request key not text", "POST", "/api/brain/request", '{"text":["{key}"],"confirmed":true}'),
    ("brain request key not JSON", "POST", "/api/brain/request", '{{key}'),
    # T149: refused too; `Q99` is in no list
    ("brain answer key as text", "POST", "/api/brain/answer", '{"id":"Q99","hash":"0123456789abcdef","text":"{key}","confirmed":true}'),
    ("brain answer key unconfirmed", "POST", "/api/brain/answer", '{"id":"Q99","hash":"0123456789abcdef","text":"{key}"}'),
    ("brain answer key as id", "POST", "/api/brain/answer", '{"id":"{key}","hash":"0123456789abcdef","option":1,"confirmed":true}'),
    ("brain answer key as hash", "POST", "/api/brain/answer", '{"id":"Q99","hash":"{key}","option":1,"confirmed":true}'),
    ("brain answer key as option", "POST", "/api/brain/answer", '{"id":"Q99","hash":"0123456789abcdef","option":"{key}","confirmed":true}'),
    ("brain answer key as field", "POST", "/api/brain/answer", '{"id":"Q99","hash":"0123456789abcdef","option":1,"confirmed":true,"{key}":1}'),
    ("brain answer key not JSON", "POST", "/api/brain/answer", '{{key}'),
    ("brain chat key as run", "POST", "/api/brain/chat", '{"run":"{key}","confirmed":true}'),  # T150
    ("brain chat key as field", "POST", "/api/brain/chat", '{"run":false,"confirmed":true,"{key}":1}'),
    ("brain chat key not JSON", "POST", "/api/brain/chat", '{{key}'),
    ("brain window key as window", "POST", "/api/brain/window", '{"window":"{key}","started":1,"run":false,"confirmed":true}'),
    ("brain window key as started", "POST", "/api/brain/window", '{"window":"x","started":"{key}","run":false,"confirmed":true}'),
    ("brain window key as field", "POST", "/api/brain/window", '{"window":"x","started":1,"run":false,"confirmed":true,"{key}":1}'),
    ("brain window key not JSON", "POST", "/api/brain/window", '{{key}'),
    # T164: refused too, so the fake `easy-note` never runs here; the text of an accepted one is in `note()`
    ("note key unconfirmed", "POST", "/api/note", '{"text":"{key}"}'),
    ("note key as confirmed", "POST", "/api/note", '{"text":"x","confirmed":"{key}"}'),
    ("note key as field", "POST", "/api/note", '{"text":"x","confirmed":true,"{key}":1}'),
    ("note key not text", "POST", "/api/note", '{"text":["{key}"],"confirmed":true}'),
    ("note key not JSON", "POST", "/api/note", '{{key}'),
    # T172: refused too, so no unit file is written and no systemctl runs here
    ("jobs key unconfirmed", "POST", "/api/jobs", '{"name":"x","preset":"claude","repo":"/r","prompt":"{key}","schedule":{"kind":"hourly"}}'),
    ("jobs key as prompt", "POST", "/api/jobs", '{"name":"x","preset":"claude","repo":"/r","prompt":"{key}","schedule":{"kind":"hourly"},"confirmed":true}'),
    ("jobs key as name", "POST", "/api/jobs", '{"name":"{key}\\n","preset":"ingest","schedule":{"kind":"hourly"},"confirmed":true}'),
    ("jobs key as preset", "POST", "/api/jobs", '{"name":"x","preset":"{key}","schedule":{"kind":"hourly"},"confirmed":true}'),
    ("jobs key as field", "POST", "/api/jobs", '{"name":"x","preset":"ingest","schedule":{"kind":"hourly"},"confirmed":true,"{key}":1}'),
    ("jobs key as calendar", "POST", "/api/jobs/preview", '{"schedule":{"kind":"custom","calendar":"%{key}"}}'),
    ("jobs key as id", "PUT", "/api/jobs/{key}", '{"name":"x","preset":"ingest","schedule":{"kind":"hourly"},"confirmed":true}'),
    ("jobs key not JSON", "POST", "/api/jobs", '{{key}'),
    # T175: refused too (an unknown name, no confirm, a field that is no field, a repo that is not stored), so no `claude mcp` runs
    ("addons key as name", "POST", "/api/repos/addons", '{"workspace":"acme","repo_no":0,"name":"{key}","on":true,"confirmed":true}'),
    ("addons key as workspace", "POST", "/api/repos/addons", '{"workspace":"{key}","repo_no":0,"name":"easy-ui","on":true,"confirmed":true}'),
    ("addons key unconfirmed", "POST", "/api/repos/addons", '{"workspace":"acme","repo_no":0,"name":"easy-ui","on":true,"confirmed":"{key}"}'),
    ("addons key as field", "POST", "/api/repos/addons", '{"workspace":"acme","repo_no":0,"name":"easy-ui","on":true,"confirmed":true,"{key}":1}'),
    ("addons key as repo", "POST", "/api/repos/addons", '{"workspace":"acme","repo_no":0,"name":"easy-ui","on":true,"confirmed":true,"repo":"{key}"}'),
    ("addons key not JSON", "POST", "/api/repos/addons", '{{key}'),
    ("alert pause key as flag", "POST", "/api/alerts/pause", '{"paused":"{key}"}'),  # T074
    ("alert pause key as field", "POST", "/api/alerts/pause", '{"{key}":true}'),
    ("alert pause key not JSON", "POST", "/api/alerts/pause", '{{key}'),
    ("alert pause accepted", "POST", "/api/alerts/pause", '{"paused":false}'),
    # T091: the setting is off in this run's data folder, and none of these turns it on or starts a run (a run would be
    # the real Claude Code if one is on `PATH`): a refused call must not echo the key, and the accepted ones only turn it off
    ("agent setting key as account", "PUT", "/api/agent-run/setting", '{"account":"{key}","confirmed":true}'),
    ("agent setting key as confirmed", "PUT", "/api/agent-run/setting", '{"account":"1","confirmed":"{key}"}'),
    ("agent setting key as type", "PUT", "/api/agent-run/setting", '{"account":["{key}"]}'),
    ("agent setting key as field", "PUT", "/api/agent-run/setting", '{"{key}":true}'),
    ("agent setting key not JSON", "PUT", "/api/agent-run/setting", '{{key}'),
    ("agent setting off", "PUT", "/api/agent-run/setting", '{"account":null}'),
    ("agent start key as job", "POST", "/api/agent-run", '{"job":"{key}"}'),
    ("agent start key as workspace", "POST", "/api/agent-run", '{"job":"investigate","workspace":"{key}"}'),
    ("agent start key as account", "POST", "/api/agent-run", '{"job":"investigate","account":"{key}"}'),
    ("agent start key as type", "POST", "/api/agent-run", '{"job":["{key}"]}'),
    ("agent start key not JSON", "POST", "/api/agent-run", '{{key}'),
    ("agent stop key as field", "POST", "/api/agent-run/stop", '{"{key}":1}'),
    ("agent stop accepted", "POST", "/api/agent-run/stop", '{}'),
    # T103: the agent run setting is off in this run's data folder, so a start is a 403 after its checks, and nothing starts
    # T117: the name route; a refused call must not echo the key, and the file the accepted ones make holds only harmless text
    ("session name key as id, unconfirmed", "PUT", "/api/sessions/{key}/name", '{"name":"x"}'),  # a confirmed one would be a valid id and be kept
    ("session name key as id, bad shape", "PUT", "/api/sessions/{key}%20x/name", '{"name":"x","confirmed":true}'),
    ("session name key as confirmed", "PUT", "/api/sessions/x/name", '{"name":"x","confirmed":"{key}"}'),
    ("session name key as type", "PUT", "/api/sessions/x/name", '{"name":["{key}"],"confirmed":true}'),
    ("session name key as field", "PUT", "/api/sessions/x/name", '{"name":"x","{key}":1,"confirmed":true}'),
    ("session name key not JSON", "PUT", "/api/sessions/x/name", '{{key}'),
    ("session name too long", "PUT", "/api/sessions/x/name", '{"name":"' + "y" * 81 + '","confirmed":true}'),
    ("session name accepted", "PUT", "/api/sessions/leak-check/name", '{"name":"leak check name","confirmed":true}'),
    ("session name removed", "PUT", "/api/sessions/leak-check/name", '{"name":null,"confirmed":true}'),
    ("app session start key as repo", "POST", "/api/app-sessions", '{"repo":"{key}","workspace":"acme","model":"default","mode":"default","worktree":false,"prompt":"x","confirmed":true}'),
    ("app session start key as workspace", "POST", "/api/app-sessions", '{"repo":"/r","workspace":"{key}","model":"default","mode":"default","worktree":false,"prompt":"x","confirmed":true}'),
    ("app session start key as model", "POST", "/api/app-sessions", '{"repo":"/r","workspace":"acme","model":"{key}","mode":"default","worktree":false,"prompt":"x","confirmed":true}'),
    ("app session start key as mode", "POST", "/api/app-sessions", '{"repo":"/r","workspace":"acme","model":"default","mode":"{key}","worktree":false,"prompt":"x","confirmed":true}'),
    ("app session start key as prompt", "POST", "/api/app-sessions", '{"repo":"/r","workspace":"acme","model":"default","mode":"default","worktree":false,"prompt":"{key}","confirmed":true}'),
    ("app session start key as account", "POST", "/api/app-sessions", '{"repo":"/r","workspace":"acme","account":"{key}","model":"default","mode":"default","worktree":false,"prompt":"x","confirmed":true}'),
    ("app session start key as confirmed", "POST", "/api/app-sessions", '{"repo":"/r","workspace":"acme","model":"default","mode":"default","worktree":false,"prompt":"x","confirmed":"{key}"}'),
    ("app session start key as field", "POST", "/api/app-sessions", '{"{key}":1,"confirmed":true}'),
    ("app session start key not JSON", "POST", "/api/app-sessions", '{{key}'),
    ("app session message key as text", "POST", "/api/app-sessions/{key}/message", '{"text":"{key}","confirmed":true}'),
    ("app session answer key as prompt", "POST", "/api/app-sessions/x/answer", '{"prompt_id":"{key}","behavior":"allow","confirmed":true}'),
    ("app session answer key as behavior", "POST", "/api/app-sessions/x/answer", '{"prompt_id":"a","behavior":"{key}","confirmed":true}'),
    ("app session stop key as field", "POST", "/api/app-sessions/x/stop", '{"{key}":1,"confirmed":true}'),
    ("app session stop unknown", "POST", "/api/app-sessions/x/stop", '{"confirmed":true}'),
    ("app session close unknown", "POST", "/api/app-sessions/x/close", '{"confirmed":true}'),
    ("terminal start key as repo", "POST", "/api/term-sessions", '{"repo":"{key}","workspace":"acme","model":"default","mode":"default","confirmed":true}'),  # T133
    ("terminal start key as model", "POST", "/api/term-sessions", '{"repo":"/r","workspace":"acme","model":"{key}","mode":"default","confirmed":true}'),
    ("terminal start key as field", "POST", "/api/term-sessions", '{"{key}":1,"confirmed":true}'),
    ("terminal stop unknown", "POST", "/api/term-sessions/x/stop", '{"confirmed":true}'),
    # T109: own flows. A refused write must not echo the key (path, body field, value or key); each key is made invalid (a space or
    # a slash after it: a bare key would pass the label pattern and be accepted, and an accepted flow shows what its owner typed).
    # The accepted ones carry harmless text and write `flows.json` in this run's data folder only
    ("flow put key as id", "PUT", "/api/kit/flows/{key}%20x", '{"id":"{key} x","name":"x","steps":[{"id":"s","name":"S"}]}'),
    ("flow put key as body id", "PUT", "/api/kit/flows/leak-check", '{"id":"{key} x","name":"x","steps":[{"id":"s","name":"S"}]}'),
    ("flow put key as name", "PUT", "/api/kit/flows/leak-check", '{"id":"leak-check","name":"{key}/x","steps":[{"id":"s","name":"S"}]}'),
    ("flow put key as signal", "PUT", "/api/kit/flows/leak-check", '{"id":"leak-check","name":"x","steps":[{"id":"s","name":"S","signals":{"tools":["{key} x"]}}]}'),
    ("flow put key as gate", "PUT", "/api/kit/flows/leak-check", '{"id":"leak-check","name":"x","steps":[{"id":"s","name":"S"}],"gates":[{"after":"{key} x","text":"t"}]}'),
    ("flow put key as field", "PUT", "/api/kit/flows/leak-check", '{"id":"leak-check","name":"x","steps":[{"id":"s","name":"S"}],"{key}":1}'),
    ("flow put key as type", "PUT", "/api/kit/flows/leak-check", '{"id":["{key}"]}'),
    ("flow put key not JSON", "PUT", "/api/kit/flows/leak-check", '{{key}'),
    ("flow put accepted", "PUT", "/api/kit/flows/leak-check", '{"id":"leak-check","name":"Leak check","steps":[{"id":"one","name":"One","parts":[],"agents":[],"signals":{"tools":["Read"]}}],"gates":[]}'),
    ("flow projects key as repo", "PUT", "/api/kit/flow-projects", '{"{key}/x":"plain"}'),
    ("flow projects key as flow", "PUT", "/api/kit/flow-projects", '{"repo":"{key}"}'),
    ("flow projects key as type", "PUT", "/api/kit/flow-projects", '["{key}"]'),
    ("flow projects key not JSON", "PUT", "/api/kit/flow-projects", '{{key}'),
    ("flow projects accepted", "PUT", "/api/kit/flow-projects", '{"leak-check":"leak-check"}'),
    ("flow delete key as id", "DELETE", "/api/kit/flows/{key}", ""),
    ("flow delete accepted", "DELETE", "/api/kit/flows/leak-check", ""),
]
# MCP tool -> argument variants (the Python suite's MCP_CALLS for these tools, plus error paths).
MCP_CALLS: dict[str, list[dict]] = {
    "ping": [{}],
    "usage_summary": [{}, {"since": "2026-01-01"}, {"until": "2027-01-01"}, {"workspace": "acme"}, {"account": "1"},
                      {"since": "garbage"}, {"since": 5}],
    "usage_breakdown": [{"by": "day"}, {"by": "model"}, {"by": "project"}, {"by": "tool"}, {"by": "day", "since": "2026-01-01"},
                        {"by": "bad"}, {}, {"by": 7}],
    "session_outliers": [{}, {"since": "2026-01-01"}, {"until": "garbage"}],
    "warnings": [{}, {"workspace": "acme"}, {"account": "1"}, {"workspace": "acme", "account": "1"}, {"account": "nope"}],
    "improvement_plan": [{}, {"workspace": "acme"}, {"account": "1"}],
    "kit_summary": [{}, {"workspace": "acme"}, {"account": "1"}, {"workspace": "nope"}, {"account": "nope"}, {"workspace": 5}],
    "connector_catalog": [{}, {"workspace": "acme"}],
    "connector_status": [{}, {"account": "1"}],
    "connector_suggestions": [{}, {"workspace": "acme"}],
    "kit_findings": [{}, {"limit": 10}, {"since": "2026-01-01"}, {"limit": 0}, {"limit": "x"}, {"since": "garbage"}],
    "effectiveness": [{}, {"since": "2026-01-01"}, {"workspace": "acme"}, {"account": "1"}, {"account": "nope"}, {"since": "garbage"}],  # T075
    # the one tool that writes (T047): a good call, an unknown scope, bad types; the canary-in-text calls are in `mcp()`
    "save_report": [{"summary": "leak check report", "fixes": [{"text": "a fix", "tool": "warnings", "number": 1}]},
                    {"summary": "x", "fixes": [], "workspace": "nope"}, {"summary": 5, "fixes": []}, {"summary": "x"},
                    {"summary": "x", "fixes": ["s"]}],
}  # fmt: skip
MCP_RAW = [  # (label, line) answered by the protocol layer, not a tool
    (
        "unknown tool",
        '{"jsonrpc":"2.0","id":900,"method":"tools/call","params":{"name":"nope","arguments":{}}}',
    ),
    ("prompts/list", '{"jsonrpc":"2.0","id":904,"method":"prompts/list"}'),
    ("prompts/get", '{"jsonrpc":"2.0","id":905,"method":"prompts/get","params":{"name":"investigate","arguments":{}}}'),
    ("unknown method", '{"jsonrpc":"2.0","id":901,"method":"nope/method"}'),
    ("protocol ping", '{"jsonrpc":"2.0","id":902,"method":"ping"}'),
    ("parse error", "{not json"),
    ("invalid request", '{"id":903}'),
]


class Fatal(Exception):
    """A check failed or a child misbehaved; the message names no child output."""


# -- guards ----------------------------------------------------------------------------------------------------


def refuse(name: str, value: str | Path) -> None:
    """Exit 1 when `value` is a real home or inside its .claude* / .codex* / .easy-* folders (gen_ingest.refuse)."""
    target = Path(value).expanduser().resolve()
    for home in gen_golden._real_homes():
        if target == home:
            sys.exit(f"refused: {name} is the real home folder (NFR-003); nothing was opened")
        if home in target.parents and target.relative_to(home).parts[0].startswith(
            gen_golden.PROTECTED_PREFIXES
        ):
            sys.exit(
                f"refused: {name} points inside the real {target.relative_to(home).parts[0]} (NFR-003)"
            )


# -- scanning --------------------------------------------------------------------------------------------------


def as_text(blob) -> str:
    return blob.decode("utf-8", "replace") if isinstance(blob, bytes) else blob


def size(blob) -> int:
    return len(blob) if isinstance(blob, bytes) else len(blob.encode())


def excerpt(text: str, name: str, value: str, form: str) -> str:
    """At most 4 characters on each side of the hit, the canary itself replaced by its name."""
    safe = lambda s: "".join(c if c.isascii() and c.isprintable() else "." for c in s)
    for needle in forms_of(value)[form]:
        i = text.find(needle)
        if i >= 0:
            return f"{safe(text[max(0, i - 4) : i])}[{name}]{safe(text[i + len(needle) : i + len(needle) + 4])}"
    return f"[{name}]"


def scan(
    canaries: Canaries, surfaces: dict[str, object]
) -> tuple[list[tuple[str, str, str, str]], dict[str, int]]:
    """`Canaries.find` per canary per surface. Returns (hits as (canary, form, surface, excerpt), surfaces scanned per canary)."""
    hits, scanned = [], dict.fromkeys(canaries.values, 0)
    for label, blob in surfaces.items():
        text = as_text(blob)
        for name, value in canaries.values.items():
            scanned[name] += 1
            for _, form in Canaries({name: value}).find(text):
                hits.append((name, form, label, excerpt(text, name, value, form)))
    return hits, scanned


def self_test(canaries: Canaries, work: Path) -> list[str]:
    """The scanner must see a canary in each of seven encodings, inside a SQLite file, and the report must mask it."""
    value = canaries.values["message_text"]  # non-ASCII: raw, JSON and \\u forms all differ
    raw = value.encode()
    planted = {
        "raw": ("raw", value),
        "json": ("json", json.dumps(value)),
        "unicode-escape": ("unicode-escape", "".join(f"\\u{ord(c):04x}" for c in value)),
        "url": ("url", quote(value, safe="")),
        "hex": ("hex", raw.hex()),
    }
    for pad in range(3):
        planted[f"base64 @{pad}"] = ("base64", base64.b64encode(b"y" * pad + raw).decode())
        planted[f"base64url @{pad}"] = (
            "base64",
            base64.urlsafe_b64encode(b"y" * pad + raw).decode(),
        )
    lines = []
    for label, (form, text) in planted.items():
        found = ("message_text", form) in canaries.find(
            b"\x00prefix:" + text.encode() + b":suffix\xff"
        )
        lines.append(f"self-test {label:<15} {'detected' if found else 'MISSED'}")
    clean = not canaries.find("nothing planted here " + CONTROL)
    lines.append(f"self-test clean blob      {'no hit' if clean else 'FALSE HIT'}")
    db = work / "selftest.sqlite"
    conn = sqlite3.connect(db)
    conn.execute("CREATE TABLE events (note TEXT)")
    conn.execute("INSERT INTO events VALUES (?)", (canaries.values["file_content"],))
    conn.commit()
    in_file = bool(canaries.find(db.read_bytes())) and bool(
        canaries.find("\n".join(conn.iterdump()))
    )
    conn.close()
    lines.append(f"self-test sqlite row      {'detected' if in_file else 'MISSED'}")
    hits, _ = scan(canaries, {"selftest surface": f"abcdefgh{canaries.values['api_key']}ijklmnop"})
    masked = bool(hits) and all(
        h[0] == "api_key" and not canaries.find(h[3]) and len(h[3]) <= 8 + len("[api_key]")
        for h in hits
    )
    lines.append(f"self-test masked report   {'ok' if masked else 'FAILED'}")
    lines.append(f"self-test tree digest     {'ok' if digest_skips_only_the_fakes_log(work) else 'FAILED'}")
    return lines


def digest_skips_only_the_fakes_log(work: Path) -> bool:
    """`tree_digest` ignores `<root>/bin/argv.log` (the fakes' own log) and nothing else, not any file of that name."""
    root = work / "digest"
    (root / "bin").mkdir(parents=True)
    (root / "agent").mkdir()
    (root / "bin" / "argv.log").write_text("one\n")
    (root / "agent" / "argv.log").write_text("one\n")
    before = tree_digest(root)
    (root / "bin" / "argv.log").write_text("two\n")
    fakes_log_ignored = tree_digest(root) == before
    (root / "agent" / "argv.log").write_text("two\n")
    return fakes_log_ignored and tree_digest(root) != before


# -- planting (as tests/leak/conftest.py::leak_run) ------------------------------------------------------------


def question_line(q: Canaries, cwd: str, session: str, when: str) -> str:
    """T094: one typed-work assistant record with an open `AskUserQuestion` (the marker and a secret-shaped question, each
    with a planted `header`, `multiSelect` and option) and an open `ExitPlanMode` whose `plan` is planted."""
    v = q.values
    ask = {"questions": [{"question": text, "header": v["question_header"], "multiSelect": v["multi_select"],
                          "options": [{"label": v["option_label"], "description": v["option_description"]}]}
                         for text in (v["question_marker"], v["question_secret"])]}  # fmt: skip
    content = [{"type": "tool_use", "id": "toolu_question_1", "name": "AskUserQuestion", "input": ask},
               {"type": "tool_use", "id": "toolu_question_2", "name": "ExitPlanMode", "input": {"plan": v["plan_text"]}}]  # fmt: skip
    message = {"role": "assistant", "id": f"msg_question_{session[-4:]}", "model": "claude-fixture-model-1", "content": content,
               "usage": {"input_tokens": 1, "output_tokens": 1, "cache_creation_input_tokens": 0, "cache_read_input_tokens": 0}}  # fmt: skip
    return json.dumps({"isSidechain": False, "entrypoint": "cli", "cwd": cwd, "sessionId": session, "version": "2.1.295",
                       "timestamp": when, "type": "assistant", "message": message}) + "\n"  # fmt: skip


def question_scan(run: "Run") -> tuple[list[str], list[str]]:
    """T094: the marker question is in a `GET /api/live` answer of the alerts server (positive control) and in no other
    surface; no other planted question string is anywhere, the live answers included. Returns (hits, check lines)."""
    q, marker = run.q, run.q.values["question_marker"]
    found = [label for label, blob in run.live_only.items() if Canaries({"question_marker": marker}).find(as_text(blob))]
    checks = [f"check question marker in GET /api/live (positive control)  {'ok' if found else 'FAILED'} ({len(found)} of {len(run.live_only)} live answers)"]
    hits = []
    for surfaces, live in ((run.out, False), (run.live_only, True)):
        for label, blob in surfaces.items():
            text = as_text(blob)
            for name, value in q.values.items():
                if name == "question_marker" and (live or label in LIVE_ANSWER_LABELS):
                    continue
                for _, form in Canaries({name: value}).find(text):
                    hits.append(f"HIT T094 {name} as {form} in [{label}]: {excerpt(text, name, value, form)}")
    checks.append(f"check T094 question strings scanned       ok ({len(q.values)} strings, {len(run.out) + len(run.live_only)} surfaces)")
    return hits, checks


def live_only_scan(canaries: Canaries, live_only: dict[str, object]) -> list[tuple[str, str, str, str]]:
    """T094 fix round: the alerts server's `GET /api/live` answer, scanned for every main canary once the planted strings it
    names on purpose (`ALERTS_LIVE_EXPECTED`, as `plant_alerts` writes them, raw and JSON forms) are cut out. A message text,
    token or any other canary there is a hit."""
    v = canaries.values
    planted = {"api_key": v["api_key"], "claude_json_env_secret": v["claude_json_env_secret"], "message_text": "P" * 64 + v["message_text"]}
    cut = {}
    for label, blob in live_only.items():
        text = as_text(blob)
        for name in ALERTS_LIVE_EXPECTED:
            for form in ("raw", "json"):
                for needle in forms_of(planted[name])[form]:
                    text = text.replace(needle, "")
        cut[label] = text
    return scan(canaries, cut)[0]


SESSION_FAKE = """#!{python}
# A stand-in for the owner's `claude` in an app session: stream-json on stdin and stdout, and the permission tool called over
# the HTTP route its temp --mcp-config names (what the real child does). The texts it plants come from plant.json.
import json, os, sys, urllib.request
here = os.path.dirname(os.path.abspath(__file__))
P = json.load(open(os.path.join(here, "plant.json")))
with open(os.path.join(here, "pids"), "a") as f:
    f.write(str(os.getpid()) + "\\n")
args = sys.argv[1:]
server = json.load(open(args[args.index("--mcp-config") + 1]))["mcpServers"]["easy-personal-app"]
def emit(o):
    sys.stdout.write(json.dumps(o) + "\\n")
    sys.stdout.flush()
def call(tool, tool_input, use_id):
    body = {{"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {{"name": "permission_prompt", "arguments":
            {{"tool_name": tool, "input": tool_input, "tool_use_id": use_id}}}}}}
    req = urllib.request.Request(server["url"], json.dumps(body).encode(),
                                 {{"Content-Type": "application/json", "Authorization": server["headers"]["Authorization"]}})
    text = json.loads(urllib.request.urlopen(req, timeout=120).read())["result"]["content"][0]["text"]
    return json.loads(text)
init = {{"type": "system", "subtype": "init", "session_id": "00000000-0000-4000-8000-0000000000ee"}}
emit(init)
for line in sys.stdin:
    msg = json.loads(line)
    if msg.get("type") == "control_request":
        emit({{"type": "result", "subtype": "error_during_execution", "is_error": True, "num_turns": 1,
              "terminal_reason": "aborted_streaming"}})
        continue
    text = msg["message"]["content"]
    emit(init)
    emit({{"type": "assistant", "message": {{"content": [{{"type": "text", "text": P["assistant"] + " | " + text}},
         {{"type": "tool_use", "id": "tu1", "name": "Bash", "input": {{"command": "ls " + P["tool_secret"]}}}}]}}}})
    if text == P["prompt"]:
        r1 = call("Bash", {{"command": "touch " + P["card_command"] + "\\necho tail-" + P["card_command"], "description": "d"}}, "toolu_b")
        ask = {{"questions": [{{"question": P["question"], "header": P["header"], "multiSelect": False,
                              "options": [{{"label": P["option"], "description": P["option"]}}]}}]}}
        r2 = call("AskUserQuestion", ask, "toolu_q")
        r3 = call("ExitPlanMode", {{"plan": P["plan"], "planFilePath": "/x/plan.md"}}, "toolu_p")
        emit({{"type": "assistant", "message": {{"content": [{{"type": "text", "text": json.dumps(
            [r1["behavior"], r2.get("updatedInput", {{}}).get("answers"), r3.get("message")])}}]}}}})
    emit({{"type": "user", "message": {{"content": [{{"type": "tool_result", "tool_use_id": "tu1", "is_error": False, "content": P["tool_secret"]}}]}}}})
    emit({{"type": "result", "subtype": "success", "is_error": False, "num_turns": 1, "result": "done"}})
"""


def app_sessions(run: "Run", checks: list[str], canaries: Canaries) -> None:
    """T103 (FR-115): an app session over real HTTP with a stand-in `claude` that streams planted text and asks for three
    permissions (a command, a question, a plan). The owner's prompt and message, the assistant text, the cards, the answers and
    the whole input of a permission card (`input`, T103 fix round) are on the guarded `/api/app-sessions` answers (positive
    control; a secret in a running tool call's input is not) and on no other surface: the
    server's stdout and stderr, `GET /api/alerts`, `GET /api/live`, the store files and `.dump`, the CLI, MCP over stdio, the data
    folder (no temp config is left). The session ends, its panel closes, and its text is gone from the next answer; a second
    session is left running and the server's stop must end its child. A data folder of its own, with the setting on."""
    s, home = run.s, run.logs / "sessions-home"
    refuse("sessions home", home)
    sess_bin, repo = run.logs / "sess-bin", run.logs / "sess-repo"
    sess_bin.mkdir()
    repo.mkdir()
    (sess_bin / "plant.json").write_text(json.dumps({k.removeprefix("session_"): v for k, v in s.values.items()}))
    (sess_bin / "claude").write_text(SESSION_FAKE.format(python=sys.executable))
    (sess_bin / "claude").chmod(0o755)
    saved = {name: run.env.get(name) for name in ("EASY_PERSONAL_HOME", "PATH")}
    run.env["EASY_PERSONAL_HOME"] = str(home)
    run.env["PATH"] = f"{sess_bin}:{saved['PATH']}"
    port, got, pids = 0, {}, []
    try:
        run.ingest("sessions ingest (planted sources: creates the store)")
        run.run("sessions agent-run on", "agent-run", "on")
        proc, errlog = run.popen(SERVER_TIMEOUT, "serve", "--no-ingest", err=run.logs / "sessions-serve.stderr")
        kids, first = [], b""
        try:
            lines = Lines(proc.stdout.fileno())
            first = lines.read(20) or b""
            match = re.fullmatch(rb"dashboard: http://127\.0\.0\.1:(\d+)/#([A-Za-z0-9_-]{43})\n", first)
            if not match:
                raise Fatal("sessions serve: no `dashboard:` line within 20 s")
            port, token = int(match[1]), match[2].decode()
            kids = children(proc.pid)
            base = {"Host": f"127.0.0.1:{port}", "x-dashboard-token": token}

            def call(label: str, method: str, path: str, body: dict | None = None, guarded: bool = True) -> tuple[int, dict]:
                status, blob = request(port, method, path, base, None if body is None else json.dumps(body).encode())
                run.add(f"{SESSION_OK if guarded else 'sessions '}{label} -> {status}", blob)
                head, _, text = blob.partition(b"\n\n")
                try:
                    return status, json.loads(text)
                except ValueError:
                    return status, {}

            status, _ = call("workspace add", "POST", "/api/workspaces", {"name": "sess-check", "repos": [str(repo)]}, guarded=False)
            status, listed = call("workspace list", "GET", "/api/workspaces", guarded=False)
            stored = [r for w in listed.get("workspaces", []) if w.get("name") == "sess-check" for r in w.get("repos", [])]
            checks.append(f"check app session workspace has its repo   {'ok' if stored else 'FAILED'}")
            if not stored:
                raise Fatal("app sessions: the workspace repo was not stored")
            form = {"repo": stored[0], "workspace": "sess-check", "model": "default", "mode": "default", "worktree": False,
                    "prompt": s.values["session_prompt"], "confirmed": True}
            status, started = call("start", "POST", "/api/app-sessions", form)
            sid = started.get("id", "")
            if status != 202 or not sid:
                raise Fatal(f"app sessions: start answered {status}")
            answered, deadline, view, card_ok = 0, time.monotonic() + 60, {}, False
            while time.monotonic() < deadline:
                _, view = call("get", "GET", f"/api/app-sessions/{sid}")
                for item in view.get("items", []):
                    if item.get("kind") == "prompt" and item.get("status") == "pending":
                        if item.get("type") == "tool":  # the card shows the whole input, with its line break, and no summary
                            cmd = s.values["session_card_command"]
                            card_ok = item.get("input") == f"touch {cmd}\necho tail-{cmd}" and item.get("complete") is True and "summary" not in item
                        body = {"prompt_id": item["prompt_id"], "confirmed": True}
                        if item["type"] == "question":
                            body |= {"behavior": "allow", "updatedInput": {"answers": {item["questions"][0]["question"]: s.values["session_answer"]}}}
                        elif item["type"] == "plan":
                            body |= {"behavior": "deny", "message": s.values["session_note"]}
                        else:
                            body |= {"behavior": "allow"}
                        status, _ = call("answer", "POST", f"/api/app-sessions/{sid}/answer", body)
                        answered += 1 if status == 200 else 0
                if answered >= 3 and view.get("state") == "idle":
                    break
                time.sleep(0.2)
            checks.append(f"check app session answered 3 prompts, idle  {'ok' if answered == 3 and view.get('state') == 'idle' else 'FAILED'} ({answered} answered, state {view.get('state')})")
            checks.append(f"check app session tool card shows input    {'ok' if card_ok else 'FAILED'}")
            call("message", "POST", f"/api/app-sessions/{sid}/message", {"text": s.values["session_message"], "confirmed": True})
            deadline = time.monotonic() + 30
            while time.monotonic() < deadline:
                _, view = call("get", "GET", f"/api/app-sessions/{sid}")
                if view.get("state") == "idle" and s.values["session_message"] in json.dumps(view):
                    break
                time.sleep(0.2)
            seen = json.dumps(view, ensure_ascii=False)
            want = [n for n in s.values if n not in ("session_tool_secret", "session_name")]
            missing = [n for n in want if s.values[n] not in seen]
            checks.append(f"check app session text on the guarded routes  {'ok' if not missing else 'FAILED'} ({len(want) - len(missing)} of {len(want)} planted texts, the tool secret not among them)")
            checks.append(f"check app session tool input and output absent  {'ok' if s.values['session_tool_secret'] not in seen else 'FAILED'}")
            call("interrupt", "POST", f"/api/app-sessions/{sid}/interrupt", {"confirmed": True})
            call("stop", "POST", f"/api/app-sessions/{sid}/stop", {"confirmed": True})
            deadline = time.monotonic() + 30
            while time.monotonic() < deadline and view.get("state") != "ended":
                _, view = call("get", "GET", f"/api/app-sessions/{sid}")
                time.sleep(0.2)
            checks.append(f"check app session stopped by the route     {'ok' if view.get('state') == 'ended' else 'FAILED'}")
            for path in ("/api/alerts", "/api/version", "/api/app-sessions"):
                status, blob = request(port, "GET", path, base)
                run.add(f"sessions after the run: api GET {path} -> {status}" if path != "/api/app-sessions" else f"{SESSION_OK}list -> {status}", blob)
            run.add("sessions api GET /api/live (first message)", live_first(port, "/api/live", base))
            status, closed = call("close", "POST", f"/api/app-sessions/{sid}/close", {"confirmed": True})
            checks.append(f"check app session closed                   {'ok' if status == 200 else 'FAILED'}")
            # after the close the text is gone: these answers are scanned like every other surface
            status, blob = request(port, "GET", "/api/app-sessions", base)
            run.add(f"sessions after the close: api GET /api/app-sessions -> {status}", blob)
            status, blob = request(port, "GET", f"/api/app-sessions/{sid}", base)
            run.add(f"sessions after the close: api GET /api/app-sessions/{{id}} -> {status}", blob)
            # a second session stays up: the server's stop must end its child
            second = dict(form, prompt="a second session that only waits")
            status, started = call("second start", "POST", "/api/app-sessions", second)
            deadline = time.monotonic() + 30
            while time.monotonic() < deadline and len((sess_bin / "pids").read_text().split()) < 2:
                time.sleep(0.1)
            pids = [int(p) for p in (sess_bin / "pids").read_text().split()]
            run.add("sessions serve stdout (first line, token inside)", first + lines.buf)
        finally:
            rc = run.stop("sessions serve", proc, kids, signal.SIGINT)
            errlog.close()
            run.add("sessions serve stdout (after stop)", proc.stdout.read() if proc.stdout else b"")
            run.add("sessions serve stderr", (run.logs / "sessions-serve.stderr").read_bytes())
        alive = [p for p in pids if Path(f"/proc/{p}").exists() and "Z" not in (Path(f"/proc/{p}/stat").read_text().rsplit(")", 1)[-1].split() or ["?"])[0]]
        checks.append(f"check app session children end with the server  {'ok' if pids and not alive else 'FAILED'} ({len(pids)} children, {len(alive)} left, exit {rc})")
        for path in sorted(home.glob("store.sqlite*")):
            run.add(f"sessions store: {path.name}", path.read_bytes())
        conn = sqlite3.connect(home / "store.sqlite")
        try:
            run.add("sessions store .dump", "\n".join(conn.iterdump()))
        finally:
            conn.close()
        for label, argv in (("store-info", ["store-info", "--json"]), ("usage", ["usage"]), ("warnings", ["warnings"]),
                            ("agent-run status", ["agent-run", "status"]), ("kit", ["kit"])):
            done = subprocess.run(run.argv(CHILD_TIMEOUT, *argv), env=run.env, cwd=run.nowhere, capture_output=True, stdin=subprocess.DEVNULL, check=False)
            run.add(f"sessions cli {label} stdout", done.stdout)
            run.add(f"sessions cli {label} stderr", done.stderr)
        mcp(run, checks, canaries)  # every MCP tool over stdio, against this data folder
        listing = sorted(p.relative_to(home).as_posix() for p in home.rglob("*"))
        run.add("sessions data folder listing", "\n".join(listing))
        stray = [n for n in listing if n.endswith(".mcp.json") or n.startswith("worktrees")]
        checks.append(f"check app session temp config removed        {'ok' if not stray else 'FAILED'} ({len(listing)} entries)")
    finally:
        for name, value in saved.items():
            run.env[name] = value


def session_scan(run: "Run") -> tuple[list[str], list[str]]:
    """T103: no app session string is on any surface except the guarded answers `app_sessions` labels `SESSION_OK`."""
    hits = []
    for label, blob in run.out.items():
        if label.startswith(SESSION_OK):
            continue
        text = as_text(blob)
        for name, value in run.s.values.items():
            for _, form in Canaries({name: value}).find(text):
                hits.append(f"HIT T103 {name} as {form} in [{label}]: {excerpt(text, name, value, form)}")
    guarded = sum(1 for label in run.out if label.startswith(SESSION_OK))
    checks = [f"check T103 app session strings scanned     ok ({len(run.s.values)} strings, {len(run.out) - guarded} surfaces, {guarded} guarded answers allowed to hold them)"]
    return hits, checks



TERM_FAKE = """#!/bin/sh
# A stand-in for the owner's interactive `claude` in a terminal session: it prints planted bytes into its PTY and answers typed lines.
here=$(dirname "$0")
echo $$ >> "$here/pids"
cat "$here/screen.txt"
echo ready
while :; do
  if read line; then echo "got:$line"; else sleep 0.1; fi
done
"""


def ws_open(port: int, path: str, headers: dict[str, str]) -> tuple[socket.socket, bytes]:
    """T133: a WebSocket handshake over a plain socket (stdlib only); returns the socket and the response head."""
    sock = socket.create_connection(("127.0.0.1", port), timeout=15)
    key = base64.b64encode(secrets.token_bytes(16)).decode()
    head = (f"GET {path} HTTP/1.1\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: {key}\r\n"
            "Sec-WebSocket-Version: 13\r\n" + "".join(f"{k}: {v}\r\n" for k, v in headers.items()) + "\r\n")  # fmt: skip
    sock.sendall(head.encode())
    got = b""
    while b"\r\n\r\n" not in got:
        byte = sock.recv(1)  # one at a time: the first frame may follow the head at once
        if not byte:
            break
        got += byte
    return sock, got


def ws_send(sock: socket.socket, opcode: int, payload: bytes) -> None:
    mask, n = secrets.token_bytes(4), len(payload)
    head = bytes([0x80 | opcode]) + (bytes([0x80 | n]) if n < 126 else bytes([0x80 | 126]) + n.to_bytes(2, "big"))
    sock.sendall(head + mask + bytes(b ^ mask[i % 4] for i, b in enumerate(payload)))


def ws_read(sock: socket.socket, secs: float, until: bytes) -> bytes:
    """The server's frames (payloads only, text and binary) until `until` is in them, the socket closes or `secs` pass."""
    out, buf, deadline = b"", b"", time.monotonic() + secs

    def take(n: int) -> bytes | None:
        nonlocal buf
        while len(buf) < n:
            left = deadline - time.monotonic()
            if left <= 0 or not select.select([sock], [], [], left)[0]:
                return None
            chunk = sock.recv(65536)
            if not chunk:
                return None
            buf += chunk
        part, buf = buf[:n], buf[n:]
        return part

    while until not in out:
        head = take(2)
        if head is None:
            break
        n = head[1] & 0x7F
        if n >= 126:
            ext = take(2 if n == 126 else 8)
            if ext is None:
                break
            n = int.from_bytes(ext, "big")
        payload = take(n)
        if payload is None or head[0] & 0x0F == 8:  # closed
            break
        out += payload
    return out


def term_sessions(run: "Run", checks: list[str], canaries: Canaries) -> None:
    """T133 (FR-138): a terminal session over real HTTP and the WebSocket, with a stand-in `claude` that prints a planted secret
    and screen text into its PTY; the owner types a planted line. All three reach the page over the guarded socket (positive
    control) and no other surface: the list route, `/api/alerts`, `/api/live`, the server's stdout and stderr, the store files
    and `.dump`, the CLI, MCP over stdio, the data folder. The server's stop ends the program (no stub left)."""
    t, home = run.term, run.logs / "terms-home"
    refuse("terms home", home)
    term_bin, repo = run.logs / "term-bin", run.logs / "term-repo"
    term_bin.mkdir()
    repo.mkdir()
    (term_bin / "screen.txt").write_text(f"{t.values['term_screen']}\nexport KEY={t.values['term_secret']}\n")
    (term_bin / "claude").write_text(TERM_FAKE)
    (term_bin / "claude").chmod(0o755)
    saved = {name: run.env.get(name) for name in ("EASY_PERSONAL_HOME", "PATH")}
    run.env["EASY_PERSONAL_HOME"] = str(home)
    run.env["PATH"] = f"{term_bin}:{saved['PATH']}"
    pids: list[int] = []
    try:
        run.ingest("terms ingest (planted sources: creates the store)")
        run.run("terms agent-run on", "agent-run", "on")
        proc, errlog = run.popen(SERVER_TIMEOUT, "serve", "--no-ingest", err=run.logs / "terms-serve.stderr")
        kids, first = [], b""
        try:
            lines = Lines(proc.stdout.fileno())
            first = lines.read(20) or b""
            match = re.fullmatch(rb"dashboard: http://127\.0\.0\.1:(\d+)/#([A-Za-z0-9_-]{43})\n", first)
            if not match:
                raise Fatal("terms serve: no `dashboard:` line within 20 s")
            port, token = int(match[1]), match[2].decode()
            kids = children(proc.pid)
            base = {"Host": f"127.0.0.1:{port}", "x-dashboard-token": token}

            def call(label: str, method: str, path: str, body: dict | None = None) -> tuple[int, dict]:
                status, blob = request(port, method, path, base, None if body is None else json.dumps(body).encode())
                run.add(f"terms {label} -> {status}", blob)  # not guarded: no terminal byte may be in any of these
                try:
                    return status, json.loads(blob.partition(b"\n\n")[2])
                except ValueError:
                    return status, {}

            call("workspace add", "POST", "/api/workspaces", {"name": "term-check", "repos": [str(repo)]})
            _, listed = call("workspace list", "GET", "/api/workspaces")
            stored = [r for w in listed.get("workspaces", []) if w.get("name") == "term-check" for r in w.get("repos", [])]
            if not stored:
                raise Fatal("terminal sessions: the workspace repo was not stored")
            form = {"repo": stored[0], "workspace": "term-check", "model": "default", "mode": "default", "confirmed": True}
            status, started = call("start", "POST", "/api/term-sessions", form)
            tid = started.get("id", "")
            if status != 201 or not tid:
                raise Fatal(f"terminal sessions: start answered {status}")
            # the guarded socket: the token in the first frame, never in the URL
            sock, head = ws_open(port, f"/api/term/{tid}", {"Host": f"127.0.0.1:{port}", "Origin": f"http://127.0.0.1:{port}"})
            try:
                ws_send(sock, 1, json.dumps({"t": "auth", "token": token, "cols": 80, "rows": 24}).encode())
                seen = ws_read(sock, 20, b"ready")
                ws_send(sock, 2, t.values["term_typed"].encode() + b"\r")
                seen += ws_read(sock, 20, b"got:" + t.values["term_typed"].encode())
            finally:
                sock.close()
            run.add(f"{TERM_OK}socket -> {head.split(b' ')[1].decode() if b' ' in head else '?'}", seen)
            missing = [n for n, v in t.values.items() if v.encode() not in seen]
            checks.append(f"check terminal bytes on the guarded socket   {'ok' if head.startswith(b'HTTP/1.1 101') and not missing else 'FAILED'} ({len(t.values) - len(missing)} of {len(t.values)} planted strings)")
            # a foreign origin is refused at the upgrade
            sock, refused = ws_open(port, f"/api/term/{tid}", {"Host": f"127.0.0.1:{port}", "Origin": "http://evil.invalid"})
            sock.close()
            run.add("terms socket foreign origin (head)", refused)
            checks.append(f"check terminal socket foreign origin 403   {'ok' if refused.startswith(b'HTTP/1.1 403') else 'FAILED'}")
            deadline = time.monotonic() + 10
            while time.monotonic() < deadline and not (term_bin / "pids").exists():
                time.sleep(0.1)
            pids = [int(p) for p in (term_bin / "pids").read_text().split()] if (term_bin / "pids").exists() else []
            for path in ("/api/term-sessions", "/api/alerts", "/api/app-sessions", "/api/version"):
                call(f"api GET {path}", "GET", path)
            run.add("terms api GET /api/live (first message)", live_first(port, "/api/live", base))
            # a second session stays up: the server's stop must end it
            status, _ = call("second start", "POST", "/api/term-sessions", form)
            deadline = time.monotonic() + 10
            while time.monotonic() < deadline and len((term_bin / "pids").read_text().split()) < 2:
                time.sleep(0.1)
            pids = [int(p) for p in (term_bin / "pids").read_text().split()]
            status, _ = call("stop", "POST", f"/api/term-sessions/{tid}/stop", {"confirmed": True})
            call("api GET /api/term-sessions (after stop)", "GET", "/api/term-sessions")
            run.add("terms serve stdout (first line, token inside)", first + lines.buf)
        finally:
            rc = run.stop("terms serve", proc, kids, signal.SIGINT)
            errlog.close()
            run.add("terms serve stdout (after stop)", proc.stdout.read() if proc.stdout else b"")
            run.add("terms serve stderr", (run.logs / "terms-serve.stderr").read_bytes())
        time.sleep(0.5)
        alive = [p for p in pids if Path(f"/proc/{p}").exists() and "Z" not in (Path(f"/proc/{p}/stat").read_text().rsplit(")", 1)[-1].split() or ["?"])[0]]
        checks.append(f"check terminal children end with the server  {'ok' if len(pids) == 2 and not alive else 'FAILED'} ({len(pids)} children, {len(alive)} left, exit {rc})")
        for path in sorted(home.glob("store.sqlite*")):
            run.add(f"terms store: {path.name}", path.read_bytes())
        conn = sqlite3.connect(home / "store.sqlite")
        try:
            run.add("terms store .dump", "\n".join(conn.iterdump()))
        finally:
            conn.close()
        for label, argv in (("store-info", ["store-info", "--json"]), ("usage", ["usage"]), ("warnings", ["warnings"]),
                            ("agent-run status", ["agent-run", "status"]), ("kit", ["kit"])):
            done = subprocess.run(run.argv(CHILD_TIMEOUT, *argv), env=run.env, cwd=run.nowhere, capture_output=True, stdin=subprocess.DEVNULL, check=False)
            run.add(f"terms cli {label} stdout", done.stdout)
            run.add(f"terms cli {label} stderr", done.stderr)
        mcp(run, checks, canaries)  # every MCP tool over stdio, against this data folder
        listing = sorted(p.relative_to(home).as_posix() for p in home.rglob("*"))
        run.add("terms data folder listing", "\n".join(listing))
    finally:
        for name, value in saved.items():
            run.env[name] = value


def term_scan(run: "Run") -> tuple[list[str], list[str]]:
    """T133: no terminal string is on any surface except the guarded socket bytes `term_sessions` labels `TERM_OK`."""
    hits = []
    for label, blob in run.out.items():
        if label.startswith(TERM_OK):
            continue
        text = as_text(blob)
        for name, value in run.term.values.items():
            for _, form in Canaries({name: value}).find(text):
                hits.append(f"HIT T133 {name} as {form} in [{label}]: {excerpt(text, name, value, form)}")
    guarded = sum(1 for label in run.out if label.startswith(TERM_OK))
    checks = [f"check T133 terminal strings scanned        {'ok' if guarded == 1 else 'FAILED'} ({len(run.term.values)} strings, {len(run.out) - guarded} surfaces, {guarded} guarded socket capture allowed to hold them)"]
    return hits, checks


def transcript_lines(t: Canaries, session: str, cwd: str, start: datetime.datetime, live: bool, finish: bool = True) -> str:
    """T115: the transcript of a session as Claude Code writes it (2.1.327 shapes, `tasks/evidence-T110/SPIKE.md`) with every planted
    string in a place the route shows: typed text, a thinking block (not shown), assistant text, a Bash command, a Write input, a
    string tool result (with a secret-shaped string in it), a block-list tool result, a Stop hook reply (`isMeta`), and T156's report
    of a helper, text typed while Claude worked and text from an unknown origin. The past session holds one typed text and one reply.
    No tool result is an error (the ingest check counts exactly one)."""
    v, n = t.values, [0]

    def line(kind: str, content, extra: dict | None = None) -> str:
        n[0] += 1
        when = (start + datetime.timedelta(seconds=n[0])).strftime("%Y-%m-%dT%H:%M:%S.000Z")
        message = {"role": kind, "content": content}
        if kind == "assistant":
            message |= {"id": f"msg_t115_{session[-2:]}_{n[0]}", "model": "claude-fixture-model-1", "usage": {
                "input_tokens": 1, "output_tokens": 1, "cache_creation_input_tokens": 0, "cache_read_input_tokens": 0}}  # fmt: skip
        return json.dumps({"isSidechain": False, "entrypoint": "cli", "cwd": cwd, "sessionId": session, "version": "2.1.327",
                           "timestamp": when, "type": kind, "message": message, **(extra or {})}) + "\n"  # fmt: skip

    def queued(text: str) -> str:
        record = json.loads(line("attachment", ""))
        del record["message"]
        return json.dumps(record | {"attachment": {"type": "queued_command", "prompt": text, "origin": {"kind": "human"}, "humanTurn": True}}) + "\n"

    if not live:
        return line("user", v["transcript_past"]) + line("assistant", [{"type": "text", "text": "done"}])
    return "".join([
        line("user", v["transcript_user"]),
        line("assistant", [{"type": "thinking", "thinking": v["transcript_thinking"], "signature": "x"},
                           {"type": "text", "text": v["transcript_assistant"]}]),
        line("assistant", [{"type": "tool_use", "id": "toolu_t115_1", "name": "Bash", "input": {"command": f'echo "{v["transcript_command"]}"', "description": "d"}}]),
        line("user", [{"type": "tool_result", "tool_use_id": "toolu_t115_1", "content": f'{v["transcript_result"]} {v["transcript_secret"]}'}]),
        line("assistant", [{"type": "tool_use", "id": "toolu_t115_2", "name": "Write", "input": {"file_path": "/work/transcript/a.txt", "content": v["transcript_write_input"]}}]),
        line("user", [{"type": "tool_result", "tool_use_id": "toolu_t115_2", "content": [{"type": "text", "text": v["transcript_result_block"]}]}]),
        line("user", "Stop hook feedback:\n" + v["transcript_reply"], {"isMeta": True}),
        line("user", v["transcript_auto"], {"origin": {"kind": "task-notification"}}),
        queued(v["transcript_queued"]),
        line("user", v["transcript_note"], {"origin": {"kind": "made-up"}}),
    ] + ([line("assistant", [{"type": "text", "text": "done"}])] if finish else []))  # fmt: skip


def plant_transcripts(t: Canaries, projects: Path) -> None:
    """T115: a live session (its records two minutes old at planting: the live tail knows it) and a past one (three days old) in a
    project folder of the main planted tree, so the ingest stores their metadata and every surface is scanned for their text."""
    folder = projects / "-work-transcript"
    folder.mkdir()
    now = datetime.datetime.now(datetime.timezone.utc)
    (folder / f"{TRANSCRIPT_LIVE_ID}.jsonl").write_text(
        transcript_lines(t, TRANSCRIPT_LIVE_ID, "/work/transcript", now - datetime.timedelta(minutes=2, seconds=30), True))
    (folder / f"{TRANSCRIPT_PAST_ID}.jsonl").write_text(
        transcript_lines(t, TRANSCRIPT_PAST_ID, "/work/transcript", now - datetime.timedelta(days=3), False))
    # T196 (FR-167): its arguments and text are the owner's words; only the command's name may leave the head of the file
    child = {"type": "derived-from", "v": 1, "sessionId": TRANSCRIPT_CHILD_ID, "sessions": [
        {"type": "claude_code_session", "id": TRANSCRIPT_LIVE_ID, "via": "subprocess", "started": TRANSCRIPT_CHILD_ID}]}
    when = (now - datetime.timedelta(minutes=2)).strftime("%Y-%m-%dT%H:%M:%S.000Z")
    prompt = f"<command-name>/verify</command-name>\n<command-args>{t.values['transcript_user']} {t.values['transcript_secret']}</command-args>"
    first = {"type": "user", "sessionId": TRANSCRIPT_CHILD_ID, "entrypoint": "sdk-cli", "isSidechain": False, "cwd": "/work/transcript",
             "timestamp": when, "message": {"role": "user", "content": prompt}}
    (folder / f"{TRANSCRIPT_CHILD_ID}.jsonl").write_text(json.dumps(child) + "\n" + json.dumps(first) + "\n")
    plant_agent(t, folder / TRANSCRIPT_LIVE_ID / "subagents", now - datetime.timedelta(minutes=2))  # T124


def plant_agent(t: Canaries, folder: Path, start: datetime.datetime) -> None:
    """T124 (FR-129): a sub-agent of the live transcript session as Claude Code 2.1.328 writes it: `subagents/agent-<id>.jsonl`
    (every record `isSidechain`, with an `agentId`) and `agent-<id>.meta.json` whose `description` holds a planted string that must
    never be read. Its one tool call has its result, so no waiting or failing alert follows; no record has `usage`."""
    v, n = t.values, [0]
    folder.mkdir(parents=True)

    def line(kind: str, content) -> str:
        n[0] += 1
        when = (start + datetime.timedelta(seconds=n[0])).strftime("%Y-%m-%dT%H:%M:%S.000Z")
        return json.dumps({"isSidechain": True, "agentId": TRANSCRIPT_AGENT_ID, "entrypoint": "cli", "cwd": "/work/transcript",
                           "sessionId": TRANSCRIPT_LIVE_ID, "version": "2.1.328", "timestamp": when, "type": kind,
                           "message": {"role": kind, "content": content}}) + "\n"  # fmt: skip

    (folder / f"agent-{TRANSCRIPT_AGENT_ID}.jsonl").write_text("".join([
        line("user", v["transcript_agent_text"] + " prompt"),
        line("assistant", [{"type": "tool_use", "id": "toolu_t124_1", "name": "Bash", "input": {"command": f'echo "{v["transcript_agent_input"]}"'}}]),
        line("user", [{"type": "tool_result", "tool_use_id": "toolu_t124_1", "content": f'{v["transcript_agent_result"]} {v["transcript_agent_secret"]}'}]),
    ]))  # fmt: skip
    (folder / f"agent-{TRANSCRIPT_AGENT_ID}.meta.json").write_text(json.dumps({
        "agentType": "Explore", "description": v["transcript_agent_description"], "model": "claude-fixture-model-1",
        "toolUseId": TRANSCRIPT_AGENT_CALL, "spawnDepth": 1, "finished": True, "requestShape": "x", "isBuiltIn": True}))  # fmt: skip


def plant(canaries: Canaries, root: Path, q: Canaries, t: Canaries) -> dict[str, Path]:
    projects = canaries.render_fixture(root / "projects")
    (projects / "-work-question").mkdir()  # T094: ingested, so the store, CLI and MCP are scanned for the question strings
    (projects / "-work-question" / "question.jsonl").write_text(
        question_line(q, "/work/question", "00000000-0000-4000-8000-0000000000dd", "2026-02-01T09:05:00.000Z"))
    plant_transcripts(t, projects)  # T115
    repo = canaries.render_kit_trace(root / "repo")
    canaries.render_verifier_report(repo)
    (projects / "-repo").mkdir()
    (projects / "-repo" / "session.jsonl").write_text(
        json.dumps({"type": "user", "version": "2.1.295", "cwd": str(repo),
                    "sessionId": "00000000-0000-4000-8000-0000000000bb",
                    "timestamp": "2026-02-01T09:00:00.000Z"}) + "\n"
    )  # fmt: skip
    ui_reports = canaries.render_ui_reports(root / "ui-reports")
    agent_root = root / "agent-root"
    (agent_root / ".claude" / "projects").mkdir(parents=True)
    (agent_root / ".claude-work" / "projects").mkdir(parents=True)
    (agent_root / ".codex").mkdir()
    (agent_root / ".codex" / "config.toml").write_text("")
    canaries.render_memory_notes(repo, agent_root / ".claude-work")
    canaries.render_easy_memory(repo, root / "easy-memory")
    canaries.render_agent_files(agent_root)
    fake_bin = root / "bin"
    fake_bin.mkdir()
    (fake_bin / "claude").write_text(
        f"#!{sys.executable}\nimport sys\nsys.exit(0 if sys.argv[1:] == ['mcp', 'get', 'slack'] else 1)\n"
    )
    (fake_bin / "claude").chmod(0o755)
    # T164: first on the children's `PATH`, ahead of `/usr/bin`, so the installed easy-note is never run. `note()` sets what it
    # prints and its exit code in the run's `HOME`; it keeps its arguments there, split by NUL
    (fake_bin / "easy-note").write_text(
        '#!/bin/sh\ncat "$HOME/note-out"\ncat "$HOME/note-err" >&2\nprintf \'%s\\0\' "$@" > "$HOME/note-argv"\n'
        'exit "$(cat "$HOME/note-exit" 2>/dev/null || echo 1)"\n'
    )
    (fake_bin / "easy-note").chmod(0o755)
    key = canaries.values["api_key"]
    jobs_fakes.install(
        fake_bin,
        timers=[{"unit": "easy-personal-ingest.timer", "activates": "easy-personal-ingest.service", "next": 1_793_444_400_000_000, "last": 1_793_433_606_000_000},
                {"unit": "tidy.timer", "activates": "tidy.service", "next": 1_793_444_400_000_000, "last": 0}],
        props={"easy-personal-ingest.timer": {"TimersCalendar": "{ OnCalendar=daily ; next_elapse=n/a }"},
               "easy-personal-ingest.service": {"ExecStart": jobs_fakes.exec_start(f"/usr/bin/easy-personal ingest --token {key}"), "ExecMainStatus": "0"},
               "tidy.service": {"ExecStart": jobs_fakes.exec_start(f"/usr/bin/rm -rf /tmp/{key}"), "ExecMainStatus": "0"}},
        crontab=f'0 7 * * 1-5 claude -p "{key}"\n5 4 * * * /usr/bin/backup --key {key}\n',
    )  # fmt: skip
    return {"projects": projects, "agent_root": agent_root, "ui_reports": ui_reports, "bin": fake_bin,
            "easy_memory": root / "easy-memory", "verifier": root / "no-verifier-container"}  # fmt: skip


def plant_alerts(canaries: Canaries, agent: Path, q: Canaries, t: Canaries) -> Path:
    """T085: an agent folder of its own (never read by ingest: a canary in a project path would be stored by design) whose
    transcripts leave four sessions that need you, every free piece of the alert text a canary or too long: a waiting
    session whose project folder is a secret-looking canary, one whose session id is, one whose project folder is 64
    characters and then a canary (past the cut), and a failing one whose tool name is. Their times are now minus 2 minutes:
    a session with no open call (the failing one) leaves the live list 5 minutes after its last record, so the tree is
    planted right before the `serve` that reads it. The live tail reads a file with no store cursor from its first line.
    T094: a fifth session waits on planted question strings (`question_line`); its `GET /api/live` answer is the positive control."""
    v = canaries.values
    projects = agent / "projects" / "-work-alerts"
    projects.mkdir(parents=True)
    when = (datetime.datetime.now(datetime.timezone.utc) - datetime.timedelta(minutes=2)).strftime("%Y-%m-%dT%H:%M:%S.000Z")

    def line(cwd: str, session: str, kind: str, content: list, extra: dict | None = None) -> str:
        message = {"role": kind, "content": content}
        if kind == "assistant":
            message |= {"id": f"msg_alert_{len(content)}_{session[-4:]}", "model": "claude-fixture-model-1", "usage": {
                "input_tokens": 1, "output_tokens": 1, "cache_creation_input_tokens": 0, "cache_read_input_tokens": 0}}  # fmt: skip
        return json.dumps({"isSidechain": False, "entrypoint": "cli", "cwd": cwd, "sessionId": session, "version": "2.1.295",
                           "timestamp": when, "type": kind, "message": message, **(extra or {})}) + "\n"  # fmt: skip

    def use(n: int, name: str) -> dict:
        return {"type": "tool_use", "id": f"toolu_alert_{n}", "name": name, "input": {}}

    plain = "00000000-0000-4000-8000-0000000000e"
    (projects / "waiting-project.jsonl").write_text(line(f"/work/{v['api_key']}", plain + "1", "assistant", [use(1, "AskUserQuestion")]))
    (projects / "waiting-session.jsonl").write_text(line("/work/plain-alert", v["claude_json_env_secret"], "assistant", [use(2, "ExitPlanMode")]))
    (projects / "waiting-cut.jsonl").write_text(line("/work/" + "P" * 64 + v["message_text"], plain + "3", "assistant", [use(3, "AskUserQuestion")]))
    (projects / "waiting-question.jsonl").write_text(question_line(q, "/work/plain-question", plain + "5", when))
    # T115: an active session whose transcript holds the planted strings and no open call: no alert, but its metadata is on `/api/live`
    (projects / "transcript.jsonl").write_text(transcript_lines(
        t, TRANSCRIPT_ALERTS_ID, "/work/plain-transcript", datetime.datetime.now(datetime.timezone.utc) - datetime.timedelta(minutes=1), True, finish=False))
    tool = v["api_key"]
    (projects / "failing-tool.jsonl").write_text(
        line("/work/plain-failing", plain + "4", "assistant", [use(n, tool) for n in (4, 5, 6)])
        + line("/work/plain-failing", plain + "4", "user", [{"type": "tool_result", "tool_use_id": f"toolu_alert_{n}", "is_error": True, "content": "x"} for n in (4, 5, 6)])
    )  # fmt: skip
    return agent


def planted_where(canaries: Canaries, root: Path) -> dict[str, list[str]]:
    """Each canary -> the planted files (relative) that hold it raw or JSON-escaped."""
    files = [
        (p.relative_to(root).as_posix(), p.read_bytes())
        for p in sorted(root.rglob("*"))
        if p.is_file()
    ]
    return {name: [rel for rel, data in files if value.encode() in data or json.dumps(value)[1:-1].encode() in data]
            for name, value in canaries.values.items()}  # fmt: skip


def tree_digest(root: Path) -> str:
    h = hashlib.sha256()
    for p in sorted(root.rglob("*")):
        if p == root / "bin" / "argv.log":  # the fake systemctl/crontab (a test double) logs each call it answers; the binary writes nothing, so no other file of that name is skipped
            continue
        h.update(p.relative_to(root).as_posix().encode() + b"\0")
        if p.is_file():
            h.update(hashlib.sha256(p.read_bytes()).digest())
    return h.hexdigest()


# -- the Rust binary -------------------------------------------------------------------------------------------


class Run:
    def __init__(self, binary: Path, root: Path, planted: dict[str, Path]) -> None:
        self.binary, self.root = binary, root
        self.data, self.nowhere, self.logs = root / "data", root / "nowhere", root / "run"
        self.nowhere.mkdir()
        self.logs.mkdir()
        self.timeout = shutil.which("timeout") or "/usr/bin/timeout"
        self.env = {  # built from scratch: nothing of the caller's env reaches the child
            "PATH": f"{planted['bin']}:/usr/bin:/bin", "HOME": str(self.nowhere), "XDG_CONFIG_HOME": str(self.nowhere / ".config"),
            "EASY_PERSONAL_HOME": str(self.data), "EASY_PERSONAL_AGENT_ROOT": str(planted["agent_root"]),
            "EASY_PERSONAL_CLAUDE_PROJECTS": str(planted["projects"]), "EASY_MEMORY_HOME": str(planted["easy_memory"]),
            "EASY_PERSONAL_UI_REPORTS": str(planted["ui_reports"]), "EASY_PERSONAL_VERIFIER_REPORTS": str(planted["verifier"]),
            "EASY_PERSONAL_LOCK_TIMEOUT": "30", "TZ": "UTC", "LC_ALL": "C.UTF-8", "LANG": "C.UTF-8",
            "RUST_LOG": "trace", "RUST_BACKTRACE": "1", "NO_COLOR": "1",
            "DBUS_SESSION_BUS_ADDRESS": NO_BUS,  # T050: no real keychain is reachable; T085: no real popup either
            "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": "/dev/null",
        }  # fmt: skip
        for name in ("HOME", "EASY_PERSONAL_HOME", "EASY_PERSONAL_AGENT_ROOT", "EASY_PERSONAL_CLAUDE_PROJECTS",
                     "EASY_MEMORY_HOME", "EASY_PERSONAL_UI_REPORTS", "EASY_PERSONAL_VERIFIER_REPORTS"):  # fmt: skip
            refuse(f"child {name}", self.env[name])
        self.out: dict[str, object] = {}

    def add(self, label: str, blob) -> None:
        key, n = label, 2
        while key in self.out:
            key, n = f"{label} #{n}", n + 1
        self.out[key] = blob

    def argv(self, secs: int, *args: str) -> list[str]:
        return [self.timeout, "-k", "5", str(secs), str(self.binary), *args]

    def run(self, label: str, *args: str) -> subprocess.CompletedProcess:
        done = subprocess.run(self.argv(CHILD_TIMEOUT, *args), env=self.env, cwd=self.nowhere, capture_output=True,
                              stdin=subprocess.DEVNULL, timeout=CHILD_TIMEOUT + 15, check=False)  # fmt: skip
        self.add(f"{label} stdout", done.stdout)
        self.add(f"{label} stderr", done.stderr)
        if done.returncode != 0:
            raise Fatal(
                f"{label}: exit {done.returncode}"
                + (" (timed out)" if done.returncode in (124, 137) else "")
            )
        return done

    def ingest(self, label: str, *args: str) -> dict:
        return json.loads(self.run(label, "ingest", *args).stdout)

    def store_files(self, label: str) -> dict[str, bytes]:
        files = {p.name: p.read_bytes() for p in sorted(self.data.glob("store.sqlite*"))}
        for name, data in files.items():
            self.add(f"{label}: {name}", data)
        self.add(f"{label}: files present", " ".join(files) or "(none)")
        return files

    def dump(self, label: str) -> str:
        conn = sqlite3.connect(self.data / "store.sqlite")
        try:
            text = "\n".join(conn.iterdump())
        finally:
            conn.close()
        self.add(label, text)
        return text

    def popen(
        self, secs: int, *args: str, stdin=subprocess.DEVNULL, err: Path
    ) -> tuple[subprocess.Popen, object]:
        errlog = open(err, "wb")  # noqa: SIM115 - closed after the child stops; stderr goes to a file so a full pipe never stalls it
        proc = subprocess.Popen(self.argv(secs, *args), env=self.env, cwd=self.nowhere, stdin=stdin,
                                stdout=subprocess.PIPE, stderr=errlog)  # fmt: skip
        return proc, errlog

    def stop(self, label: str, proc: subprocess.Popen, children: list[int], sig: int | None) -> int:
        """Stop by PID (`timeout` forwards the signal to the binary), then prove no process is left."""
        if proc.poll() is None and sig is not None:
            os.kill(children[0], sig) if children else proc.send_signal(
                sig
            )  # the binary itself, so its exit code is seen
        try:
            rc = proc.wait(15)
        except subprocess.TimeoutExpired:
            proc.kill()
            proc.wait()
            raise Fatal(f"{label}: did not stop within 15 s; killed") from None
        left = [pid for pid in children if Path(f"/proc/{pid}").exists()]
        if left:
            raise Fatal(f"{label}: process {left} still running after stop")
        return rc


def children(pid: int) -> list[int]:
    deadline = time.monotonic() + 5
    while time.monotonic() < deadline:
        try:
            kids = [int(x) for x in Path(f"/proc/{pid}/task/{pid}/children").read_text().split()]
        except OSError:
            kids = []
        if kids:
            return kids
        time.sleep(0.05)
    return []


class Lines:
    """Whole lines from a pipe, with a deadline (a hang fails the run, never blocks it)."""

    def __init__(self, fd: int) -> None:
        self.fd, self.buf = fd, b""

    def read(self, secs: float) -> bytes | None:
        deadline = time.monotonic() + secs
        while b"\n" not in self.buf:
            left = deadline - time.monotonic()
            if left <= 0 or not select.select([self.fd], [], [], left)[0]:
                return None
            chunk = os.read(self.fd, 65536)
            if not chunk:
                return None
            self.buf += chunk
        line, self.buf = self.buf.split(b"\n", 1)
        return line + b"\n"


def request(port: int, method: str, path: str, headers: dict[str, str], body: bytes | None = None) -> tuple[int, bytes]:
    conn = http.client.HTTPConnection("127.0.0.1", port, timeout=15)
    try:
        conn.putrequest(method, path, skip_host=True, skip_accept_encoding=True)
        for key, value in headers.items():
            conn.putheader(key, value)
        if body is not None:
            conn.putheader("content-type", "application/json")
            conn.putheader("content-length", str(len(body)))
        conn.endheaders(body)
        res = conn.getresponse()
        body = res.read()
        head = f"{res.status} {res.reason}\n" + "".join(f"{k}: {v}\n" for k, v in res.getheaders())
        return res.status, head.encode() + b"\n" + body
    finally:
        conn.close()


def live_first(port: int, path: str, headers: dict[str, str]) -> bytes:
    """T056: `GET /api/live` up to its first complete SSE message (the `snapshot`), then close; 15 s at most."""
    head = f"GET {path} HTTP/1.1\r\n" + "".join(f"{k}: {v}\r\n" for k, v in headers.items()) + "\r\n"
    blob = b""
    with socket.create_connection(("127.0.0.1", port), timeout=15) as sock:
        sock.sendall(head.encode())
        while b"\r\n\r\n" not in blob or b"\n\n" not in blob.split(b"\r\n\r\n", 1)[1]:
            chunk = sock.recv(65536)
            if not chunk:
                break
            blob += chunk
    return blob


def serve(run: Run, checks: list[str], key: str) -> None:
    static = run.logs / "static"
    static.mkdir()
    (static / "index.html").write_text("<!doctype html><title>leak check</title>\n")
    rust_routes = set()
    for source in ("api.rs", "server.rs", "app_session_routes.rs", "session_names.rs", "term_routes.rs"):
        rust_routes |= set(
            API_ROUTE.findall((RUST / "crates" / "app" / "src" / source).read_text())
        )
    if rust_routes - set(API_CALLS):
        raise Fatal(
            f"unregistered /api route(s) in the Rust server: {sorted(rust_routes - set(API_CALLS))}"
        )
    proc, errlog = run.popen(
        SERVER_TIMEOUT, "serve", "--static-dir", str(static), err=run.logs / "serve.stderr"
    )
    kids, first, rc = [], b"", None
    try:
        lines = Lines(proc.stdout.fileno())
        first = lines.read(20) or b""
        match = re.fullmatch(rb"dashboard: http://127\.0\.0\.1:(\d+)/#([A-Za-z0-9_-]{43})\n", first)
        if not match:
            raise Fatal("serve: no `dashboard:` line within 20 s")
        port, token = int(match[1]), match[2].decode()  # the token is never printed
        kids = children(proc.pid)
        base = {"Host": f"127.0.0.1:{port}", "x-dashboard-token": token}
        for route, queries in API_CALLS.items():
            for query in queries:
                status, blob = request(port, "GET", route + query, base)
                run.add(f"api GET {route}{query}", blob)
                if route == "/api/usage/summary" and query == "":
                    body = json.loads(blob.split(b"\n\n", 1)[1])
                    ok = status == 200 and body.get("messages", 0) > 0
                    checks.append(
                        f"check api summary has data          {'ok' if ok else 'FAILED'} (status {status})"
                    )
        # T053 (as `tests/leak/harness.py` does for HUN-164): the graph of every project the list names, with its easy-memory
        # layer (the planted prompt, answer, session and trash canaries must stay out of every one)
        status, blob = request(port, "GET", "/api/memory-graph", base)
        listed = json.loads(blob.split(b"\n\n", 1)[1]).get("projects", []) if status == 200 else []
        checks.append(f"check memory-graph lists a project   {'ok' if listed else 'FAILED'} ({len(listed)} listed)")
        layered = False
        for project in listed:
            _, blob = request(port, "GET", f"/api/memory-graph?project={quote(project['project'], safe='')}", base)
            run.add(f"api GET /api/memory-graph project={project['name']}", blob)
            layered = layered or b'"kind":"easy_memory"' in blob
        checks.append(f"check a graph carries the easy-memory layer  {'ok' if layered else 'FAILED'}")
        for label, path, change in (
            ("query token", f"/api/live?token={token}", {"x-dashboard-token": None}),
            ("header token", "/api/live", {}),
            ("resume", "/api/live", {"Last-Event-ID": "1"}),
        ):
            blob = live_first(port, path, {k: v for k, v in {**base, **change}.items() if v is not None})
            run.add(f"api GET /api/live ({label}, first message)", blob)
            ok = blob.startswith(b"HTTP/1.1 200") and b"event: snapshot" in blob
            checks.append(f"check api live sends a snapshot ({label})  {'ok' if ok else 'FAILED'}")
        transcripts(run, checks, port, token)  # T115
        brain(run, checks, port, base)  # T143
        note(run, checks, port, base)  # T164
        for label, method, path, change in GUARD_CALLS:
            headers = {k: v for k, v in {**base, **change}.items() if v is not None}
            status, blob = request(port, method, path, headers)
            run.add(f"api {label} {method} {path} -> {status}", blob)
        for label, method, path, body in WRITE_CALLS:
            status, blob = request(port, method, path.replace("{key}", key), base, body.replace("{key}", key).encode())
            run.add(f"api write {label} {method} {path} -> {status}", blob)
            if label == "workspace add":
                checks.append(f"check api workspace add works        {'ok' if status == 201 else 'FAILED'} (status {status})")
            if label == "flow put accepted":  # T109
                checks.append(f"check api own flow put works         {'ok' if status == 200 else 'FAILED'} (status {status})")
        # T117 (FR-127): the owner's name for the template session is the one planted string allowed on the guarded name and past
        # answers (`SESSION_OK`); the past list must show it (positive control), and nowhere else may it be found
        name = run.s.values["session_name"]
        status, blob = request(port, "PUT", f"/api/sessions/{CONTROL}/name", base, json.dumps({"name": name, "confirmed": True}).encode())
        run.add(f"{SESSION_OK}name put -> {status}", blob)
        status, blob = request(port, "GET", "/api/sessions/past?from=2000-01-01", base)  # an explicit `from` lifts the 30-day default
        run.add(f"{SESSION_OK}past list -> {status}", blob)
        shown = status == 200 and any(x.get("id") == CONTROL and x.get("name") == name for x in json.loads(blob.split(b"\n\n", 1)[1]).get("sessions", []))
        checks.append(f"check past list shows the owner's name   {'ok' if shown else 'FAILED'} (status {status})")
        status, blob = request(port, "GET", "/api/sessions/past", base)
        run.add(f"{SESSION_OK}past list default window -> {status}", blob)
        window = json.loads(blob.split(b"\n\n", 1)[1]).get("window", {}) if status == 200 else {}
        checks.append(f"check past list default window says so   {'ok' if window.get('default') is True and window.get('from') else 'FAILED'} (status {status})")
        status, blob = request(port, "GET", "/api/sessions/past?kind=app", base)
        run.add(f"api GET /api/sessions/past?kind=app (refused) -> {status}", blob)
        checks.append(f"check past kind=app is refused (400)     {'ok' if status == 400 else 'FAILED'} (status {status})")
        run.add("serve stdout (first line, token inside)", first + lines.buf)
    finally:
        rc = run.stop("serve", proc, kids, signal.SIGINT)
        errlog.close()
        rest = proc.stdout.read() if proc.stdout else b""
        run.add("serve stdout (after stop)", rest)
        run.add("serve stderr", (run.logs / "serve.stderr").read_bytes())
    if not kids:
        raise Fatal("serve: could not find the server's PID under `timeout`")
    checks.append(f"check serve stopped by PID (SIGINT)   ok (exit {rc}, no process left)")


def transcripts(run: Run, checks: list[str], port: int, token: str) -> None:
    """T115 (FR-123): the transcript route over real HTTP for the live session (known to the tail, which polls 100 ms after start)
    and the past one. The answers are the positive control (labels start with `TRANSCRIPT_OK`); a thinking block is not in them; a
    poll from `next` finds nothing new; a token in
    the query is refused here (only `/api/live` takes one); an unknown id and a bad offset leave one line."""
    base = {"Host": f"127.0.0.1:{port}", "x-dashboard-token": token}
    route = lambda sid, query="": f"/api/live/sessions/{sid}/transcript{query}"
    body = lambda blob: json.loads(blob.split(b"\n\n", 1)[1])
    status, blob = 0, b""
    deadline = time.monotonic() + 30
    while time.monotonic() < deadline:
        status, blob = request(port, "GET", route(TRANSCRIPT_LIVE_ID), base)
        if status == 200:
            break
        time.sleep(0.25)
    run.add(f"{TRANSCRIPT_OK}live session -> {status}", blob)
    blob_live = blob if status == 200 else b""
    t, shown = run.t, set()
    if status == 200:
        shown = {name for name, _ in t.find(blob)}
    missing = [n for n in TRANSCRIPT_SHOWN if n not in shown]
    checks.append(f"check T115 transcript shows the live session's text  {'ok' if status == 200 and not missing else 'FAILED'} (status {status}, {len(shown)} strings, missing {missing})")
    checks.append(f"check T115 thinking block not shown  {'ok' if status == 200 and 'transcript_thinking' not in shown else 'FAILED'}")
    got = body(blob) if status == 200 else {}
    kinds = [e.get("kind") for e in got.get("entries", [])]
    # T156: the Stop hook feedback was written before this app began to listen, so it is a `note`, not a `reply`
    ok = status == 200 and got.get("complete") is True and kinds == ["user", "assistant", "tool", "tool", "note", "auto", "user", "note", "assistant"]
    checks.append(f"check T115 T156 transcript entries are user, assistant, tool, note, auto  {'ok' if ok else 'FAILED'} ({kinds})")
    status, blob = request(port, "GET", route(TRANSCRIPT_LIVE_ID, f"?after={got.get('next', 0)}"), base)
    run.add(f"{TRANSCRIPT_OK}live session poll from next -> {status}", blob)
    ok = status == 200 and not body(blob)["entries"]
    checks.append(f"check T115 a poll from next is empty  {'ok' if ok else 'FAILED'} (status {status})")
    status, blob = request(port, "GET", route(TRANSCRIPT_LIVE_ID, "?before=0"), base)
    run.add(f"{TRANSCRIPT_OK}live session before 0 -> {status}", blob)
    checks.append(f"check T115 before 0 is empty and complete  {'ok' if status == 200 and body(blob)['entries'] == [] and body(blob)['complete'] else 'FAILED'}")
    status, blob = request(port, "GET", route(TRANSCRIPT_PAST_ID), base)
    run.add(f"{TRANSCRIPT_OK}past session -> {status}", blob)
    found = {name for name, _ in t.find(blob)} if status == 200 else set()
    checks.append(f"check T115 transcript shows the past session's text  {'ok' if found == {'transcript_past'} else 'FAILED'} (status {status}, {sorted(found)})")
    # T124 (FR-129): the main answer holds no sub-agent string (its sidechain records are dropped), the list names the stream
    # and holds no transcript string, the `?agent=` answer holds the agent's strings and never the meta `description`
    main_found = {name for name, _ in t.find(blob_live)} if blob_live else set()
    checks.append(f"check T124 main answer holds no sub-agent string  {'ok' if blob_live and not main_found & set(TRANSCRIPT_AGENT) else 'FAILED'} ({sorted(main_found & set(TRANSCRIPT_AGENT))})")
    status, blob = request(port, "GET", f"/api/live/sessions/{TRANSCRIPT_LIVE_ID}/agents", base)
    run.add(f"{TRANSCRIPT_OK}agents list -> {status}", blob)
    listed = body(blob) if status == 200 else {}
    want = {"id": TRANSCRIPT_AGENT_ID, "type": "Explore", "parent_call": TRANSCRIPT_AGENT_CALL, "depth": 1, "finished": True}
    row = (listed.get("agents") or [{}])[0]
    ok = status == 200 and listed.get("total") == 1 and all(row.get(k) == v for k, v in want.items()) and not t.find(blob)
    checks.append(f"check T124 agents list names the stream, no transcript text  {'ok' if ok else 'FAILED'} (status {status}, {row})")
    # T196 (FR-167): the sub-process is listed by its command's name, without a word of its prompt
    status, blob = request(port, "GET", f"/api/live/sessions/{TRANSCRIPT_LIVE_ID}/processes", base)
    run.add(f"api processes list -> {status}", blob)
    row = ((body(blob) if status == 200 else {}).get("processes") or [{}])[0]
    ok = (row.get("id"), row.get("parent"), row.get("command")) == (TRANSCRIPT_CHILD_ID, TRANSCRIPT_LIVE_ID, "/verify") and not t.find(blob)
    checks.append(f"check T196 processes list names the command, no prompt text  {'ok' if ok else 'FAILED'} (status {status}, {row})")
    status, blob = request(port, "GET", route(TRANSCRIPT_LIVE_ID, f"?agent={TRANSCRIPT_AGENT_ID}"), base)
    run.add(f"{TRANSCRIPT_OK}agent transcript -> {status}", blob)
    shown = {name for name, _ in t.find(blob)} if status == 200 else set()
    missing = [n for n in TRANSCRIPT_AGENT_SHOWN if n not in shown]
    checks.append(f"check T124 agent transcript shows the agent's text  {'ok' if status == 200 and not missing else 'FAILED'} (status {status}, missing {missing})")
    checks.append(f"check T124 meta description never read  {'ok' if status == 200 and 'transcript_agent_description' not in shown else 'FAILED'}")
    kinds = [e.get("kind") for e in (body(blob) if status == 200 else {}).get("entries", [])]
    checks.append(f"check T124 agent entries are user, tool  {'ok' if kinds == ['user', 'tool'] else 'FAILED'} ({kinds})")
    unknown = "00000000-0000-4000-8000-0000000000f9"
    for label, path, want in (
        ("agent id with a slash", route(TRANSCRIPT_LIVE_ID, "?agent=a%2Fb"), 404),
        ("agent id dotdot", route(TRANSCRIPT_LIVE_ID, "?agent=.."), 404),
        ("agent id with no file", route(TRANSCRIPT_LIVE_ID, "?agent=nofile"), 404),
        ("agents of an unknown session", f"/api/live/sessions/{unknown}/agents", 404),
    ):
        status, blob = request(port, "GET", path, base)
        run.add(f"api transcript {label} -> {status}", blob)
        checks.append(f"check T124 transcript {label} is {want}  {'ok' if status == want else 'FAILED'} (status {status})")
    for label, sid, query, headers, want in (
        ("query token", TRANSCRIPT_LIVE_ID, f"?token={token}", {"Host": base["Host"]}, 403),
        ("unknown id", "00000000-0000-4000-8000-0000000000f9", "", base, 404),
        ("bad offset", TRANSCRIPT_LIVE_ID, "?after=x", base, 400),
    ):
        status, blob = request(port, "GET", route(sid, query), headers)
        run.add(f"api transcript {label} -> {status}", blob)
        checks.append(f"check T115 transcript {label} is {want}  {'ok' if status == want else 'FAILED'} (status {status})")


def brain_question(v: dict[str, str], n: int, at: str, **over: object) -> dict[str, object]:
    """T149: an easy-brain question file with its hash: the 64-bit FNV-1a of its content as one compact JSON list."""
    data = {"v": 1, "id": f"Q{n}", "repo": v["brain_repo"], "ticket": None, "window": v["brain_question_window"], "question": v["brain_question"],
            "options": ["Yes", v["brain_option"]], "recommended": None, "owner_only": False, "prompt": v["brain_prompt"], "command": v["brain_command"],
            "since": at, "state": "open", "option": None, "answer": None, "answered_at": None, "closed_at": None} | over  # fmt: skip
    content = [data[key] for key in ("repo", "ticket", "question", "options", "recommended", "owner_only", "prompt", "command")]
    value = 0xCBF29CE484222325
    for byte in json.dumps(content, ensure_ascii=False, separators=(",", ":")).encode():
        value = ((value ^ byte) * 0x100000001B3) % 2**64
    return data | {"hash": f"{value:016x}"}


def plant_brain(run: "Run", report: str, line: str = "", secret_names: bool = False) -> None:
    """T143: easy-brain's files (`v` 1) in the home folder of every child of this run. `line`: more text in `report_lines` only (T146).
    `secret_names`: a secret in each kind of name (T147)."""
    v, folder = run.b143.values, run.nowhere / ".easy-brain"
    folder.mkdir(mode=0o700, exist_ok=True)
    at = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    window = {"name": v["brain_window"], "repo": v["brain_repo"], "ticket": None, "session_id": v["brain_session"], "cwd": v["brain_cwd"],
              "branch": v["brain_branch"], "head": v["brain_head"], "uncommitted": 1, "state": "running"}  # fmt: skip
    files = {
        "config.json": {"v": 1, "restart_cap_per_hour": 2, "repos": [{"name": v["brain_repo"], "path": v["brain_path"], "restart_tag": "none"}]},
        "loop.json": {"v": 1, "at": at, "running": 1, "waiting": 1, "last": v["brain_last"], "stop_notified": False},
        "checkpoint.json": {"v": 1, "at": at, "report": report, "report_lines": [report, f"{v['brain_line']} {line}"], "windows": [window]},
        "restarts.jsonl": {"v": 1, "at": at, "window": v["brain_window"], "how": "resume"},
        "watch-reported.json": {"v": 1, "reported": [v["brain_reported"]]},
    }
    if secret_names:
        window |= {"name": v["brain_name_window"], "repo": v["brain_name_repo"], "ticket": v["brain_name_ticket"], "branch": v["brain_name_branch"]}
        files["restarts.jsonl"]["window"] = v["brain_name_restart"]
        files["config.json"]["repos"].append({"name": v["brain_name_registered"]})
    for name, data in files.items():
        (folder / name).write_text(json.dumps(data) + "\n")
    (folder / "requests").mkdir(mode=0o700, exist_ok=True)  # T148
    texts = [(v["brain_request"], v["brain_answer"]), (f"key {v['brain_request_secret']}", "fine"), ("fine", f"key {v['brain_answer_secret']}")]
    for n, (text, answer) in enumerate(texts, 1):
        request = {"v": 1, "id": f"R{n}", "at": at, "text": text, "state": "done", "taken_at": at, "taken_by": {"pid": 1, "started": v["brain_taken_by"]},
                   "done_at": at, "answer": answer}  # fmt: skip
        (folder / "requests" / f"R{n}.json").write_text(json.dumps(request) + "\n")
    (folder / "questions").mkdir(mode=0o700, exist_ok=True)  # T149
    beside = v["brain_beside_secret"]
    questions: list[dict[str, object]] = [
        {},
        {"state": "answered", "answered_at": at, "answer": v["brain_own_words"]},
        {"state": "answered", "answered_at": at, "answer": f"key {v['brain_own_secret']}"},
        {"question": f"key {v['brain_question_secret']}", "options": [beside], "command": beside},
        {"question": beside, "options": [f"key {v['brain_option_secret']}"], "command": beside},
        {"question": beside, "options": [beside], "command": f"key {v['brain_command_secret']}"},
        {"state": "closed", "closed_at": at, "question": beside, "options": [beside], "command": beside},
    ]
    for n, over in enumerate(questions, 1):
        (folder / "questions" / f"Q{n}.json").write_text(json.dumps(brain_question(v, n, at, **over)) + "\n")


def brain(run: "Run", checks: list[str], port: int, base: dict[str, str]) -> None:
    """T143 (FR-142, FR-143): `GET /api/brain` shows the report and the names; a report with a secret past the cut shows no text."""
    v = run.b143.values
    long_secret = f"{v['brain_hidden_report']} {'x ' * 2500}{v['brain_secret']}"
    for label, report, line, want in (
        ("whole report", v["brain_report"], "", BRAIN_SHOWN),
        ("report with a secret", long_secret, "", BRAIN_SHOWN - {"brain_report", "brain_line"}),
        ("secret only in report_lines", v["brain_report"], long_secret, BRAIN_SHOWN - {"brain_report", "brain_line"}),  # T146
    ):
        plant_brain(run, report, line)
        status, blob = request(port, "GET", "/api/brain", base)
        run.add(f"{BRAIN_OK}{label} -> {status}", blob)
        found = {name for name, _ in run.b143.find(blob)}
        checks.append(f"check T143 brain answer, {label}  {'ok' if status == 200 and found == want else 'FAILED'} (status {status}, {sorted(found)})")
    plant_brain(run, v["brain_report"], secret_names=True)  # T147 (FR-147)
    status, blob = request(port, "GET", "/api/brain", base)
    run.add(f"{BRAIN_OK}secret names -> {status}", blob)
    found, marks = {name for name, _ in run.b143.find(blob)}, as_text(blob).count('{"hidden":true}')
    good = status == 200 and found == {"brain_report", "brain_line", "brain_repo", "brain_request", "brain_answer", "brain_last"} | BRAIN_QUESTION and marks == 9  # T148: 2 in the requests; T149: 1 answer
    checks.append(f"check T147 brain answer, secret names  {'ok' if good else 'FAILED'} (status {status}, {marks} marks, {sorted(found)})")
    plant_brain(run, v["brain_report"])  # later children find the plain report
    # T144 (FR-144): the switch runs the program of this run's home folder, which prints both canaries; no answer holds them.
    # The children's `PATH` and `HOME` are this run's own, so the installed easy-brain is never found.
    config = run.nowhere / ".easy-brain" / "config.json"
    before = config.read_bytes()
    fake = run.nowhere / ".cargo" / "bin" / "easy-brain"
    fake.parent.mkdir(parents=True)
    script = f"#!/bin/sh\necho {v['brain_stdout']}\necho {v['brain_stderr']} >&2\necho \"$*\" >> \"$HOME/brain-argv\"\n"
    for label, tail, want in (
        ("switch that works", 'sed -i "s/{/{\\"state\\": \\"$1\\", /" "$HOME/.easy-brain/config.json"', 200),
        ("switch that changes nothing", "exit 1", 502),
    ):
        config.write_bytes(before)
        fake.write_text(script + tail + "\n")
        fake.chmod(0o755)
        status, blob = request(port, "POST", "/api/brain/state", base, b'{"on":false,"confirmed":true}')
        run.add(f"api brain {label} -> {status}", blob)
        checks.append(f"check T144 brain {label}  {'ok' if status == want else 'FAILED'} (status {status})")
    config.write_bytes(before)
    argv = (run.nowhere / "brain-argv").read_text()
    checks.append(f"check T144 the fake easy-brain ran twice with `off`  {'ok' if argv == 'off' + chr(10) + 'off' + chr(10) else 'FAILED'}")
    # T148 (FR-148): the same fake takes a request; the text comes back on no answer but the page's own read
    sent = run.nowhere / ".easy-brain" / "requests" / "R4.json"
    saved = {"v": 1, "id": "R4", "at": "2026-12-04T05:00:00Z", "text": v["brain_sent"], "state": "sent", "taken_at": None, "taken_by": None, "done_at": None, "answer": None}
    (run.nowhere / "brain-next.json").write_text(json.dumps(saved))
    body = json.dumps({"text": v["brain_sent"], "confirmed": True}).encode()
    for label, tail, want in (
        ("request that is not taken", "exit 1", 502),
        ("request that works", 'cat > "$HOME/brain-stdin"; cp "$HOME/brain-next.json" "$HOME/.easy-brain/requests/R4.json"', 200),
    ):
        fake.write_text(script + tail + "\n")
        status, blob = request(port, "POST", "/api/brain/request", base, body)
        run.add(f"api brain {label} -> {status}", blob)
        checks.append(f"check T148 brain {label}  {'ok' if status == want else 'FAILED'} (status {status})")
    good = (run.nowhere / "brain-stdin").read_text() == v["brain_sent"] and (run.nowhere / "brain-argv").read_text().endswith("request add -\n" * 2)
    checks.append(f"check T148 the text went in on standard input only  {'ok' if good else 'FAILED'}")
    for used in (sent, run.nowhere / "brain-next.json", run.nowhere / "brain-stdin"):
        used.unlink()
    # T149 (FR-149): the same fake takes the owner's own words for Q1
    asked = run.nowhere / ".easy-brain" / "questions" / "Q1.json"
    planted = asked.read_bytes()
    question = json.loads(planted)
    (run.nowhere / "brain-next.json").write_text(json.dumps(question | {"state": "answered", "answered_at": question["since"], "answer": v["brain_reply"]}))
    body = json.dumps({"id": "Q1", "hash": question["hash"], "text": v["brain_reply"], "confirmed": True}).encode()
    for label, tail, want in (
        ("answer that is not taken", "exit 1", 502),
        ("answer that works", 'cat > "$HOME/brain-stdin"; cp "$HOME/brain-next.json" "$HOME/.easy-brain/questions/Q1.json"', 200),
        ("answer to an answered one", "exit 1", 409),
    ):
        fake.write_text(script + tail + "\n")
        status, blob = request(port, "POST", "/api/brain/answer", base, body)
        run.add(f"api brain {label} -> {status}", blob)
        checks.append(f"check T149 brain {label}  {'ok' if status == want else 'FAILED'} (status {status})")
    argv = (run.nowhere / "brain-argv").read_text()
    line = f"answer Q1 --hash {question['hash']} -\n"
    good = (run.nowhere / "brain-stdin").read_text() == v["brain_reply"] and argv.endswith("request add -\n" + line * 2)
    checks.append(f"check T149 the answer went in on standard input only, two runs  {'ok' if good else 'FAILED'}")
    asked.write_bytes(planted)
    for used in (run.nowhere / "brain-next.json", run.nowhere / "brain-stdin"):
        used.unlink()
    # T150 (FR-150): the same fake starts and stops the chat and one window; its error output is read for one fixed text and goes nowhere
    checkpoint = run.nowhere / ".easy-brain" / "checkpoint.json"
    planted, name = checkpoint.read_bytes(), v["brain_repo"]
    file = json.loads(planted)
    for state in ("stopped", "running"):
        file["windows"][0] |= {"name": name, "started": 1764800000, "state": state}
        (run.nowhere / f"brain-{state}.json").write_text(json.dumps(file))
    checkpoint.write_text(json.dumps(file))
    become = 'cp "$HOME/brain-{}.json" "$HOME/.easy-brain/checkpoint.json"'
    for label, route, over, tail, want in (
        ("chat stop with no chat", "chat", {"run": False}, "exit 1", 200),
        ("chat start that is not done", "chat", {"run": True}, "exit 1", 502),
        ("window stop that is not done", "window", {"run": False}, "exit 1", 502),
        ("window stop that works", "window", {"run": False}, become.format("stopped"), 200),
        ("window start with no free slot", "window", {"run": True}, f"echo 'no free slot ({v['brain_stderr']})' >&2; exit 1", 409),
        ("window start that works", "window", {"run": True}, become.format("running"), 200),
        ("window start of a running one", "window", {"run": True}, "exit 1", 409),
    ):
        fake.write_text(script + tail + "\n")
        aim = {"window": name, "started": 1764800000} if route == "window" else {}
        status, blob = request(port, "POST", f"/api/brain/{route}", base, json.dumps(aim | over | {"confirmed": True}).encode())
        run.add(f"api brain {label} -> {status}", blob)
        checks.append(f"check T150 brain {label}  {'ok' if status == want else 'FAILED'} (status {status})")
    line = "chat --stop\nchat --detach\n" + f"stop {name} --started 1764800000\n" * 2 + f"resume {name}\n" * 2
    good = (run.nowhere / "brain-argv").read_text().endswith(" -\n" + line)
    checks.append(f"check T150 the fake easy-brain ran six times, with these words only  {'ok' if good else 'FAILED'}")
    checkpoint.write_bytes(planted)
    for state in ("stopped", "running"):
        (run.nowhere / f"brain-{state}.json").unlink()
    # T184 (FR-161, DDR-0014): `next` and an act show what easy-brain printed, on their own answers only; a line with a secret hides all
    for label, method, route, body, tail, want in (
        ("next", "GET", "/api/brain/next", None, "exit 1", BRAIN_PRINTED - {"brain_stdout"}),  # a line in no section is not shown
        ("recover", "POST", "/api/brain/run", b'{"act":"recover","confirmed":true}', "exit 0", BRAIN_PRINTED),
        ("recover with a secret", "POST", "/api/brain/run", b'{"act":"recover","confirmed":true}', f"echo {v['brain_secret']}", set()),
        # T185: a list shows its rows and its error lines; a line that is no row of it is not shown
        ("records", "GET", "/api/brain/records?of=memory", None, "exit 0", BRAIN_PRINTED - {"brain_stdout"}),
        # T186: a settings field is only a line of its known shape: neither printed canary is shown
        ("settings", "GET", "/api/brain/settings", None, "exit 0", set()),
    ):
        fake.write_text(script + tail + "\n")
        status, blob = request(port, method, route, base, body)
        run.add(f"{BRAIN_SAID}{label} -> {status}", blob)
        found = {name for name, _ in run.b143.find(blob)}
        checks.append(f"check T184 brain {label}  {'ok' if status == 200 and found == want else 'FAILED'} (status {status}, {sorted(found)})")
    good = (run.nowhere / "brain-argv").read_text().endswith(f"resume {name}\n" + "next\n" + "recover\n" * 2 + "memory list\n" + "profile\nprofile --list\nnotify\nloop\nremote-control\ntimer\n")
    checks.append(f"check T184 the fake easy-brain ran next and recover only  {'ok' if good else 'FAILED'}")
    fake.unlink()


def note(run: "Run", checks: list[str], port: int, base: dict[str, str]) -> None:
    """T164: `POST /api/note` runs `easy-note add -- <text>`; the text and the program's output reach no answer or log.

    The planted fake `easy-note` is first on the children's `PATH`, so the installed one is never run.
    """
    v = run.b143.values
    kept = run.nowhere / "note-argv"
    (run.nowhere / "note-out").write_text(v["note_stdout"] + "\n")
    (run.nowhere / "note-err").write_text(v["note_stderr"] + "\n")
    text = f"{v['note_text']} {v['note_secret']}"
    body = json.dumps({"text": text, "confirmed": True}).encode()
    for label, code, want in (("note not saved", "1", 502), ("note that works", "0", 200)):
        (run.nowhere / "note-exit").write_text(code)
        status, blob = request(port, "POST", "/api/note", base, body)
        run.add(f"api {label} -> {status}", blob)
        checks.append(f"check T164 {label}  {'ok' if status == want else 'FAILED'} (status {status})")
    good = kept.exists() and kept.read_bytes() == b"add\0--\0" + text.encode() + b"\0"
    checks.append(f"check T164 the fake easy-note got add -- and the text as one argument  {'ok' if good else 'FAILED'}")
    for used in (kept, run.nowhere / "note-exit"):
        used.unlink()  # the refused calls below must leave no `note-argv`


def note_ran(run: "Run") -> list[str]:
    """T164: after every refused note call, the fake never ran."""
    ran = (run.nowhere / "note-argv").exists()
    return [f"check T164 a refused note call runs nothing  {'FAILED' if ran else 'ok'}"]


def brain_scan(run: "Run") -> tuple[list[str], list[str]]:
    """T143: no planted string of easy-brain's files is on any surface except the `BRAIN_SHOWN` ones on the guarded answers."""
    hits = []
    for surfaces in (run.out, run.live_only):
        for label, blob in surfaces.items():
            allowed = BRAIN_SHOWN if label.startswith(BRAIN_OK) else BRAIN_PRINTED if label.startswith(BRAIN_SAID) else set()
            text = as_text(blob)
            for name, value in run.b143.values.items():
                if name in allowed:
                    continue
                for _, form in Canaries({name: value}).find(text):
                    hits.append(f"HIT T143 {name} as {form} in [{label}]: {excerpt(text, name, value, form)}")
    guarded = sum(1 for label in run.out if label.startswith(BRAIN_OK))
    return hits, [f"check T143 brain strings scanned  {'ok' if guarded == 4 else 'FAILED'} ({len(run.b143.values)} strings, {len(run.out) + len(run.live_only)} surfaces, {guarded} guarded answers)"]


def transcript_scan(run: "Run") -> tuple[list[str], list[str]]:
    """T115: no transcript string is on any surface except the guarded answers `transcripts` labels `TRANSCRIPT_OK`; the alerts
    server's `/api/live` and `/api/alerts` answers are scanned whole. The thinking string is on no surface at all."""
    hits = []
    for surfaces in (run.out, run.live_only):
        for label, blob in surfaces.items():
            if label.startswith(TRANSCRIPT_OK):
                text = as_text(blob)
                for name, value in run.t.values.items():
                    if name in TRANSCRIPT_NOWHERE:
                        for _, form in Canaries({name: value}).find(text):
                            hits.append(f"HIT T115 {name} as {form} in [{label}]: {excerpt(text, name, value, form)}")
                continue
            text = as_text(blob)
            for name, value in run.t.values.items():
                for _, form in Canaries({name: value}).find(text):
                    hits.append(f"HIT T115 {name} as {form} in [{label}]: {excerpt(text, name, value, form)}")
    guarded = sum(1 for label in run.out if label.startswith(TRANSCRIPT_OK))
    checks = [f"check T115 transcript strings scanned     {'ok' if guarded else 'FAILED'} ({len(run.t.values)} strings, {len(run.out) - guarded + len(run.live_only)} surfaces, {guarded} guarded answers allowed to hold them)"]
    return hits, checks


def pending_ids(blob: bytes) -> dict[str, str]:
    """T106: session id -> `pending_answer` id of the last snapshot in a `GET /api/live` answer."""
    found: dict[str, str] = {}
    for part in as_text(blob).split("\n"):
        if part.startswith("data: "):
            try:
                sessions = json.loads(part[6:]).get("sessions")
            except ValueError:
                continue
            if isinstance(sessions, list):
                found = {x["session_id"]: x["pending_answer"]["id"] for x in sessions if isinstance(x.get("pending_answer"), dict)}
    return found


def reply_ids(blob: bytes) -> dict[str, str]:
    """T111: session id -> `pending_reply` id of the last snapshot in a `GET /api/live` answer."""
    found: dict[str, str] = {}
    for part in as_text(blob).split("\n"):
        if part.startswith("data: "):
            try:
                sessions = json.loads(part[6:]).get("sessions")
            except ValueError:
                continue
            if isinstance(sessions, list):
                found = {x["session_id"]: x["pending_reply"]["id"] for x in sessions if isinstance(x.get("pending_reply"), dict)}
    return found


def bridge(run: Run, checks: list[str], canaries: Canaries) -> None:
    """T106 (FR-114, FR-115): one `serve` with an answer socket, two sessions that each have an open call, and two real `hook ask`
    processes that wait: a permission (`Bash`, planted command) and a question (planted header, labels, description). While both
    wait, every GET route is asked; then the owner's answers are posted (a typed text, a deny message). `hook ask`'s stdout
    must be the documented hook JSON only. The planted strings may be on `GET /api/live` (`BRIDGE_LIVE`) and on `hook ask`'s stdout
    (`BRIDGE_HOOK`) and on no other surface. `hooks install|status|remove` run over the account's settings file too."""
    t = secrets.token_hex(8)
    b = Canaries({n: pat.format(t=t) for n, pat in BRIDGE_PATTERNS.items()})
    v = b.values
    agent, home, empty = run.logs / "bridge-agent", run.logs / "bridge-home", run.logs / "bridge-empty"
    refuse("bridge home", home)
    projects = agent / "projects" / "-work-bridge"
    projects.mkdir(parents=True)
    empty.mkdir()
    when = (datetime.datetime.now(datetime.timezone.utc) - datetime.timedelta(minutes=1)).strftime("%Y-%m-%dT%H:%M:%S.000Z")
    sessions = {"bridge-ask": "AskUserQuestion", "bridge-bash": "Bash"}
    for sid, tool in sessions.items():
        usage = {"input_tokens": 1, "output_tokens": 1, "cache_creation_input_tokens": 0, "cache_read_input_tokens": 0}
        message = {"role": "assistant", "id": f"msg_{sid}", "model": "claude-fixture-model-1", "usage": usage,
                   "content": [{"type": "tool_use", "id": f"toolu_{sid}", "name": tool, "input": {}}]}  # fmt: skip
        (projects / f"{sid}.jsonl").write_text(json.dumps({"isSidechain": False, "entrypoint": "cli", "cwd": "/work/bridge", "sessionId": sid,
            "version": "2.1.295", "timestamp": when, "type": "assistant", "message": message}) + "\n")  # fmt: skip
    # T111 (FR-121): a typed session whose turn ended (the live list shows it), and the `Stop` input of its hook
    stop_message = {"role": "assistant", "id": "msg_bridge-stop", "model": "claude-fixture-model-1", "stop_reason": "end_turn",
                    "content": [{"type": "text", "text": "done"}]}  # fmt: skip
    (projects / "bridge-stop.jsonl").write_text(json.dumps({"isSidechain": False, "entrypoint": "cli", "cwd": "/work/bridge", "sessionId": "bridge-stop",
        "version": "2.1.295", "timestamp": when, "type": "assistant", "message": stop_message}) + "\n")  # fmt: skip
    # T116 (FR-124, FR-125): a typed session whose turn ended, with a process file (a stand-in process that is not Claude Code) and a queued text
    (projects / "bridge-queue.jsonl").write_text(json.dumps({"isSidechain": False, "entrypoint": "cli", "cwd": "/work/bridge", "sessionId": "bridge-queue",
        "version": "2.1.295", "timestamp": when, "type": "assistant", "message": {**stop_message, "id": "msg_bridge-queue"}}) + "\n")  # fmt: skip
    standin = subprocess.Popen(["sleep", "600"], env=run.env, cwd=run.nowhere, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    (agent / "sessions").mkdir()
    (agent / "sessions" / f"{standin.pid}.json").write_text(json.dumps({"pid": standin.pid, "sessionId": "bridge-queue", "procStart": "1",
        "status": "busy", "name": v["bridge_proc_name"], "kind": "interactive", "entrypoint": "cli", "cwd": "/work/bridge/" + v["bridge_proc_cwd"]}))  # fmt: skip
    (agent / "sessions" / f"{standin.pid}.abcdef.key").write_text(v["bridge_proc_key"])
    hook_input = {
        "bridge-stop": {"hook_event_name": "Stop", "session_id": "bridge-stop", "stop_hook_active": False, "transcript_path": "/x/y.jsonl",
                        "cwd": "/work/bridge", "last_assistant_message": v["bridge_last"]},  # fmt: skip
        "bridge-ask": {"hook_event_name": "PreToolUse", "tool_name": "AskUserQuestion", "session_id": "bridge-ask", "tool_use_id": "toolu_bridge-ask",
                       "tool_input": {"questions": [{"question": v["bridge_question"], "header": v["bridge_header"], "multiSelect": True,
                                                     "options": [{"label": v["bridge_label_picked"], "description": v["bridge_description"]},
                                                                 {"label": v["bridge_label_other"], "description": "plain"}]}]}},  # fmt: skip
        "bridge-bash": {"hook_event_name": "PermissionRequest", "tool_name": "Bash", "session_id": "bridge-bash",
                        "tool_input": {"command": v["bridge_command"], "description": v["bridge_tool_description"]}},
    }  # fmt: skip
    saved = {name: run.env.get(name) for name in ("EASY_PERSONAL_HOME", "EASY_PERSONAL_AGENT_ROOT")}
    run.env["EASY_PERSONAL_HOME"] = str(home)
    run.env["EASY_PERSONAL_AGENT_ROOT"] = str(run.logs / "bridge-no-agent-root")
    live: dict[str, object] = {}
    hook: dict[str, object] = {}
    state = {"private": False, "gone": False, "seen": False, "json_only": True, "exits": True, "second": 0, "card": False,
             "reply_seen": False, "reply_out": False, "reply_second": 0,
             "queue_status": 0, "queue_seen": False, "stop_status": 0, "stop_left": False, "queue_out": False}  # fmt: skip
    streams: list[socket.socket] = []
    hooks_procs: dict[str, subprocess.Popen] = {}
    try:
        run.run("bridge ingest (an empty source: creates the store)", "ingest", "--source", str(empty))
        run.run("bridge account add", "account", "add", str(agent))
        run.run("bridge account confirm", "account", "confirm", "--label", "Bridge check", str(agent))
        run.run("bridge hooks status (before)", "hooks", "status")
        run.run("bridge hooks install", "hooks", "install", "--account", "Bridge check", "--yes")
        run.add("bridge settings.json after install", (agent / "settings.json").read_bytes())
        run.run("bridge hooks status (on)", "hooks", "status")
        proc, errlog = run.popen(SERVER_TIMEOUT, "serve", "--no-ingest", err=run.logs / "bridge-serve.stderr")
        kids, first = [], b""
        try:
            lines = Lines(proc.stdout.fileno())
            first = lines.read(20) or b""
            match = re.fullmatch(rb"dashboard: http://127\.0\.0\.1:(\d+)/#([A-Za-z0-9_-]{43})\n", first)
            if not match:
                raise Fatal("bridge serve: no `dashboard:` line within 20 s")
            port, token = int(match[1]), match[2].decode()
            kids = children(proc.pid)
            base = {"Host": f"127.0.0.1:{port}", "x-dashboard-token": token}
            sock = home / "answer.sock"
            deadline = time.monotonic() + 15
            while not sock.exists() and time.monotonic() < deadline:
                time.sleep(0.05)
            state["private"] = sock.exists() and (sock.stat().st_mode & 0o777) == 0o600 and (home.stat().st_mode & 0o777) == 0o700
            # a page is connected (a `GET /api/live` stream stays open): only then does the bridge hold a hook (T106 fix round)
            stream = socket.create_connection(("127.0.0.1", port), timeout=15)
            streams.append(stream)
            stream.sendall((f"GET /api/live HTTP/1.1\r\n" + "".join(f"{k}: {x}\r\n" for k, x in base.items()) + "\r\n").encode())
            stream.settimeout(0.3)
            watched = b""

            def drain() -> bytes:
                nonlocal watched
                try:
                    chunk = stream.recv(65536)
                    watched += chunk
                except (socket.timeout, TimeoutError):
                    pass
                return watched

            deadline = time.monotonic() + 15
            while b"\n\n" not in drain().split(b"\r\n\r\n", 1)[-1] and time.monotonic() < deadline:
                pass
            # T141 (FR-121): a `Stop` is held only for a session a page attends, or a marked one
            attend = json.dumps({"session_id": "bridge-stop", "confirmed": True}).encode()
            status, blob = request(port, "POST", "/api/reply/watch", base, attend)
            run.add(f"bridge api POST /api/reply/watch (attend) -> {status}", blob)
            for sid, payload in hook_input.items():
                argv = [run.timeout, "-k", "5", "130", str(run.binary), "hook", "ask"]
                hooks_procs[sid] = subprocess.Popen(argv, env=run.env, cwd=run.nowhere, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
                hooks_procs[sid].stdin.write(json.dumps(payload).encode())
                hooks_procs[sid].stdin.close()
                hooks_procs[sid].stdin = None  # `communicate` flushes an open-looking stdin, and a closed one raises
            ids: dict[str, str] = {}
            deadline = time.monotonic() + 30
            while len(ids) < len(sessions) and time.monotonic() < deadline:
                blob = drain()
                ids = pending_ids(blob)
                live["bridge live GET /api/live (both hooks waiting)"] = blob
            state["seen"] = set(ids) == set(sessions)
            rids: dict[str, str] = {}  # T111: the idle session's `Stop` hold shows as `pending_reply`
            deadline = time.monotonic() + 30
            while "bridge-stop" not in rids and time.monotonic() < deadline:
                blob = drain()
                rids = reply_ids(blob)
                live["bridge live GET /api/live (hooks waiting)"] = blob
            state["reply_seen"] = "bridge-stop" in rids
            cards = {}
            for part in as_text(drain()).split("\n"):
                if part.startswith("data: "):
                    with contextlib.suppress(ValueError):
                        for x in json.loads(part[6:]).get("sessions") or []:
                            if isinstance(x.get("pending_answer"), dict):
                                cards[x["session_id"]] = x["pending_answer"]
            bash = cards.get("bridge-bash", {})
            state["card"] = bash.get("input") == v["bridge_command"] and bash.get("complete") is True and "summary" not in bash
            if not state["seen"]:
                raise Fatal("bridge: the two waiting hooks did not show as pending_answer on GET /api/live")
            if not state["reply_seen"]:
                raise Fatal("bridge: the held Stop hook did not show as pending_reply on GET /api/live")
            for route, queries in API_CALLS.items():  # every GET route, asked while both hooks wait
                for query in queries:
                    run.add(f"bridge api GET {route}{query}", request(port, "GET", route + query, base)[1])
            ask = {"id": ids["bridge-ask"], "confirmed": True, "answers": [{"selected": [0], "other": v["bridge_other_text"]}]}
            deny = {"id": ids["bridge-bash"], "confirmed": True, "decision": "deny", "message": v["bridge_deny_message"]}
            for label, body in (("question", ask), ("permission", deny), ("question again", ask)):
                status, blob = request(port, "POST", "/api/answer", base, json.dumps(body).encode())
                run.add(f"bridge api POST /api/answer ({label}) -> {status}", blob)
                state["second"] = status if label.endswith("again") else state["second"]
            reply_body = {"id": rids["bridge-stop"], "text": v["bridge_reply"], "confirmed": True}  # T111: the owner's reply
            for label in ("reply", "reply again"):
                status, blob = request(port, "POST", "/api/reply", base, json.dumps(reply_body).encode())
                run.add(f"bridge api POST /api/reply ({label}) -> {status}", blob)
                state["reply_second"] = status if label.endswith("again") else state["reply_second"]
            # T116 (FR-124, FR-125): the process file's name, a queued text, Stop refused for a process that is not Claude Code, and the
            # block JSON at the turn end with no hold
            queue_body = {"session_id": "bridge-queue", "text": v["bridge_queued"], "confirmed": True}
            status, blob = request(port, "POST", "/api/reply/queue", base, json.dumps(queue_body).encode())
            run.add(f"bridge api POST /api/reply/queue -> {status}", blob)
            state["queue_status"] = status
            deadline = time.monotonic() + 30
            while time.monotonic() < deadline:
                blob = drain()
                live["bridge live GET /api/live (queued, proc)"] = blob
                if v["bridge_queued"] in as_text(blob) and v["bridge_proc_name"] in as_text(blob):
                    break
            state["queue_seen"] = v["bridge_queued"] in as_text(blob) and v["bridge_proc_name"] in as_text(blob)
            status, blob = request(port, "POST", "/api/live/sessions/bridge-queue/stop", base, json.dumps({"confirmed": True}).encode())
            run.add(f"bridge api POST /api/live/sessions/bridge-queue/stop -> {status}", blob)
            state["stop_status"] = status
            status, blob = request(port, "POST", "/api/live/sessions/bridge-queue/stop", base, json.dumps({"confirmed": True, "force": True}).encode())
            run.add(f"bridge api POST /api/live/sessions/bridge-queue/stop (force) -> {status}", blob)
            state["stop_status"] = state["stop_status"] if status == 409 else status  # both the plain and the forced stop must be a 409
            state["stop_left"] = standin.poll() is None  # neither the plain nor the forced stop signalled a process that is not Claude Code
            argv = [run.timeout, "-k", "5", "130", str(run.binary), "hook", "ask"]
            turn_end = {"hook_event_name": "Stop", "session_id": "bridge-queue", "stop_hook_active": False, "transcript_path": "/x/y.jsonl", "cwd": "/work/bridge",
                        "last_assistant_message": "done"}  # fmt: skip
            queue_hook = subprocess.run(argv, env=run.env, cwd=run.nowhere, input=json.dumps(turn_end).encode(), capture_output=True, timeout=60)
            hook["bridge hook ask stdout (bridge-queue)"] = queue_hook.stdout
            run.add("bridge hook ask stderr (bridge-queue)", queue_hook.stderr)
            with contextlib.suppress(ValueError):
                state["queue_out"] = queue_hook.returncode == 0 and json.loads(queue_hook.stdout) == {"decision": "block", "reason": v["bridge_queued"]}
            for sid, proc_hook in hooks_procs.items():
                out, err = proc_hook.communicate(timeout=30)
                hook[f"bridge hook ask stdout ({sid})"] = out
                run.add(f"bridge hook ask stderr ({sid})", err)
                state["exits"] = state["exits"] and proc_hook.returncode == 0
                try:
                    reply = json.loads(out)
                except ValueError:
                    reply = None
                if sid == "bridge-stop":  # T111: the documented Stop output, with the owner's text and nothing else
                    state["reply_out"] = reply == {"decision": "block", "reason": v["bridge_reply"]}
                else:
                    state["json_only"] = state["json_only"] and isinstance(reply, dict) and list(reply) == ["hookSpecificOutput"]
            run.run("bridge hooks status (while serving)", "hooks", "status")
            run.add("bridge serve stdout (first line, token inside)", first + lines.buf)
        finally:
            for stream in streams:
                stream.close()
            for proc_hook in hooks_procs.values():
                if proc_hook.poll() is None:
                    proc_hook.kill()
                    proc_hook.wait()
            rc = run.stop("bridge serve", proc, kids, signal.SIGINT)
            errlog.close()
            run.add("bridge serve stdout (after stop)", proc.stdout.read() if proc.stdout else b"")
            run.add("bridge serve stderr", (run.logs / "bridge-serve.stderr").read_bytes())
        state["gone"] = not (home / "answer.sock").exists()
        run.run("bridge hooks remove", "hooks", "remove", "--account", "Bridge check", "--yes")
        run.add("bridge settings.json after remove", (agent / "settings.json").read_bytes())
        run.run("bridge hooks status (after)", "hooks", "status")
        run.run("bridge store-info", "store-info")
        for path in sorted(home.glob("store.sqlite*")):
            run.add(f"bridge store: {path.name}", path.read_bytes())
        for path in sorted((home / "backups").glob("*")) if (home / "backups").is_dir() else []:
            run.add(f"bridge backup: {path.name}", path.read_bytes())
        run.add("bridge data folder listing", "\n".join(sorted(p.relative_to(home).as_posix() for p in home.rglob("*"))))
    finally:
        standin.kill()
        standin.wait()
        for name, value in saved.items():
            if value is None:
                run.env.pop(name, None)
            else:
                run.env[name] = value
    run.bridge = (b, live, hook)
    ok = lambda flag: "ok" if flag else "FAILED"  # noqa: E731
    checks.append(f"check bridge socket is 0600 in a 0700 folder   {ok(state['private'])}")
    checks.append(f"check bridge pending_answer on GET /api/live    {ok(state['seen'])} ({len(sessions)} hooks)")
    checks.append(f"check bridge permission card input + complete   {ok(state['card'])}")
    checks.append(f"check bridge hook ask: exit 0, documented JSON  {ok(state['json_only'] and state['exits'])}")
    checks.append(f"check bridge second answer is a 409             {ok(state['second'] == 409)} (status {state['second']})")
    checks.append(f"check bridge socket removed at SIGINT           {ok(state['gone'])} (exit {rc})")
    checks.append(f"check bridge pending_reply on GET /api/live      {ok(state['reply_seen'])} (1 Stop hold)")
    checks.append(f"check bridge Stop hook prints the block JSON     {ok(state['reply_out'])}")
    checks.append(f"check bridge second reply is a 409               {ok(state['reply_second'] == 409)} (status {state['reply_second']})")
    checks.append(f"check bridge queue 200, text + proc name on live {ok(state['queue_status'] == 200 and state['queue_seen'])} (status {state['queue_status']})")
    checks.append(f"check bridge Stop of a non-Claude process is 409 {ok(state['stop_status'] == 409 and state['stop_left'])} (status {state['stop_status']})")
    checks.append(f"check bridge turn end prints the queued block    {ok(state['queue_out'])}")


def bridge_scan(run: Run) -> tuple[list[str], list[str]]:
    """T106: the bridge's planted strings: on no surface of `run.out`; on `GET /api/live` only those of `BRIDGE_LIVE`; on `hook
    ask`'s stdout only those of `BRIDGE_HOOK`. The strings it must show are looked for as positive controls."""
    b, live, hook = run.bridge
    hits = []
    for surfaces, allowed in ((run.out, set()), (live, BRIDGE_LIVE), (hook, BRIDGE_HOOK)):
        for label, blob in surfaces.items():
            text = as_text(blob)
            for name, value in b.values.items():
                if name in allowed:
                    continue
                for _, form in Canaries({name: value}).find(text):
                    hits.append(f"HIT T106 {name} as {form} in [{label}]: {excerpt(text, name, value, form)}")
    missing = [n for n in sorted(BRIDGE_LIVE) if not any(Canaries({n: b.values[n]}).find(as_text(x)) for x in live.values())]
    missing += [n for n in sorted(BRIDGE_HOOK) if not any(Canaries({n: b.values[n]}).find(as_text(x)) for x in hook.values())]
    checks = [f"check T106 bridge strings seen where allowed  {'ok' if not missing else 'FAILED'} ({len(missing)} missing)",
              f"check T106 bridge strings scanned            ok ({len(b.values)} strings, {len(run.out)} + {len(live)} + {len(hook)} surfaces)"]  # fmt: skip
    return hits, checks


def alerts(run: Run, checks: list[str], canaries: Canaries) -> None:
    """T085 (T074 security-review P3): one `serve --alerts` over `plant_alerts`' transcripts, then `GET /api/alerts` is scanned.
    The alert text is the one place a free piece of a transcript (project folder, tool name, session id) goes into a sentence, so
    a canary in the list is a hit. The server has a data folder of its own: a store with one confirmed Claude account whose folder
    is the planted one (the live tail reads the confirmed accounts' folders). No popup reaches the owner's desktop: the session bus
    address leads nowhere (and the env has no `XDG_RUNTIME_DIR`), and the run fails unless the server says it could not notify."""
    agent = plant_alerts(canaries, run.logs / "alert-agent", run.q, run.t)
    digest = tree_digest(agent)
    home, empty = run.logs / "alerts-home", run.logs / "alerts-empty"
    empty.mkdir()
    refuse("alerts home", home)
    dead = run.env.get("DBUS_SESSION_BUS_ADDRESS") == NO_BUS and not Path("/nonexistent").exists() and "XDG_RUNTIME_DIR" not in run.env
    checks.append(f"check alerts session bus leads nowhere     {'ok' if dead else 'FAILED'}")
    if not dead:
        return
    saved = {name: run.env.get(name) for name in ("EASY_PERSONAL_HOME", "EASY_PERSONAL_AGENT_ROOT")}
    run.env["EASY_PERSONAL_HOME"] = str(home)
    run.env["EASY_PERSONAL_AGENT_ROOT"] = str(run.logs / "alerts-no-agent-root")  # no folder is detected beside the planted one
    try:
        run.run("alerts ingest (an empty source: creates the store)", "ingest", "--source", str(empty))
        run.run("alerts account add", "account", "add", str(agent))
        run.run("alerts account confirm", "account", "confirm", "--label", "Alert check", str(agent))
        proc, errlog = run.popen(SERVER_TIMEOUT, "serve", "--no-ingest", "--alerts", err=run.logs / "alerts-serve.stderr")
        kids, first, body, listed = [], b"", b"", []
        try:
            lines = Lines(proc.stdout.fileno())
            first = lines.read(20) or b""
            match = re.fullmatch(rb"dashboard: http://127\.0\.0\.1:(\d+)/#([A-Za-z0-9_-]{43})\n", first)
            if not match:
                raise Fatal("alerts serve: no `dashboard:` line within 20 s")
            port, token = int(match[1]), match[2].decode()
            kids = children(proc.pid)
            base = {"Host": f"127.0.0.1:{port}", "x-dashboard-token": token}
            deadline = time.monotonic() + 90  # the first look finds no session (the tail polls 100 ms later); the next is 5 s on
            while time.monotonic() < deadline and len(listed) < sum(ALERTS_WANT.values()):
                status, body = request(port, "GET", "/api/alerts", base)
                listed = json.loads(body.split(b"\n\n", 1)[1]).get("alerts", []) if status == 200 else []
                time.sleep(0.25)
            run.add(f"api GET /api/alerts (serve --alerts, {len(listed)} alerts)", body)
            # T094: kept apart from `run.out`: this answer names the canary project folders on purpose (DDR-0004)
            run.live_only["alerts api GET /api/live (first message)"] = live_first(port, "/api/live", base)
            run.add("alerts serve stdout (first line, token inside)", first + lines.buf)
        finally:
            rc = run.stop("alerts serve", proc, kids, signal.SIGINT)
            errlog.close()
            run.add("alerts serve stdout (after stop)", proc.stdout.read() if proc.stdout else b"")
            err = (run.logs / "alerts-serve.stderr").read_bytes()
            run.add("alerts serve stderr", err)
        for path in sorted(home.glob("store.sqlite*")):  # T094: the alerts server's store, which its live tail only reads
            run.add(f"alerts store: {path.name}", path.read_bytes())
    finally:
        for name, value in saved.items():
            if value is None:
                run.env.pop(name, None)
            else:
                run.env[name] = value
    kinds = {k: sum(1 for a in listed if a.get("kind") == k) for k in ALERTS_WANT}
    ok = bool(listed) and kinds == ALERTS_WANT and len(listed) == sum(ALERTS_WANT.values())
    checks.append(f"check alerts listed, one per planted session  {'ok' if ok else 'FAILED'} ({len(listed)} alerts: {kinds})")
    gone = b"desktop notifications are not available" in err
    checks.append(f"check alerts popup went nowhere (no bus)  {'ok' if gone else 'FAILED'}")
    checks.append(f"check alerts serve stopped by PID (SIGINT)  {'ok' if kids else 'FAILED'} (exit {rc}, no process left)")
    checks.append(f"check alert transcripts unchanged        {'ok' if tree_digest(agent) == digest else 'FAILED'} (sha256 of the tree)")


def mcp(run: Run, checks: list[str], canaries: Canaries) -> None:
    proc, errlog = run.popen(
        SERVER_TIMEOUT, "mcp", stdin=subprocess.PIPE, err=run.logs / "mcp.stderr"
    )
    kids, n = [], 0
    try:
        kids = children(proc.pid)
        lines = Lines(proc.stdout.fileno())

        def send(label: str, line: str, reply: bool = True) -> dict | None:
            proc.stdin.write(line.encode() + b"\n")
            proc.stdin.flush()
            if not reply:
                return None
            answer = lines.read(30)
            if answer is None:
                raise Fatal(f"mcp: no answer to {label} within 30 s")
            run.add(f"mcp {label}", answer)
            return json.loads(answer)

        init = {"jsonrpc": "2.0", "id": 0, "method": "initialize",
                "params": {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "leak-rust", "version": "0"}}}  # fmt: skip
        if "result" not in send("initialize", json.dumps(init)):
            raise Fatal("mcp: initialize was refused")
        send(
            "notifications/initialized",
            '{"jsonrpc":"2.0","method":"notifications/initialized"}',
            reply=False,
        )
        listed = send("tools/list", '{"jsonrpc":"2.0","id":1,"method":"tools/list"}')
        names = {t["name"] for t in listed["result"]["tools"]}
        if names - set(MCP_CALLS):
            raise Fatal(f"unregistered MCP tool(s): {sorted(names - set(MCP_CALLS))}")
        n = 10
        for tool, variants in MCP_CALLS.items():
            for args in variants:
                n += 1
                call = {
                    "jsonrpc": "2.0",
                    "id": n,
                    "method": "tools/call",
                    "params": {"name": tool, "arguments": args},
                }
                answer = send(f"tools/call {tool} {json.dumps(args)}", json.dumps(call))
                if tool == "usage_summary" and not args:
                    result = answer.get("result", {})
                    data = result.get("structuredContent") or json.loads(
                        result["content"][0]["text"]
                    )
                    ok = not result.get("isError") and data.get("messages", 0) > 0
                    checks.append(f"check mcp usage_summary has data    {'ok' if ok else 'FAILED'}")
        # a refused `save_report` call carries a secret-shaped canary in every text field: nothing may echo or store it
        key = canaries.values["api_key"]
        for args in (
            {"summary": key, "fixes": []},
            {"summary": "x", "fixes": [{"text": key}]},
            {"summary": "x", "fixes": [{"text": "x", "tool": key}]},
            {"summary": "x", "fixes": [{"text": "x", "number": key}]},
            {"summary": "x", "fixes": [{"text": "x", "extra": key}]},
            {"summary": "x", "fixes": [key]},
            {"summary": 7, "fixes": [], "workspace": key},
        ):
            n += 1
            call = {"jsonrpc": "2.0", "id": n, "method": "tools/call", "params": {"name": "save_report", "arguments": args}}
            send("tools/call save_report (canary in the text)", json.dumps(call))
        for label, line in MCP_RAW:
            send(label, line)
    finally:
        if proc.stdin and not proc.stdin.closed:
            proc.stdin.close()  # end of input: the server exits on its own
        rc = run.stop("mcp", proc, kids, None)
        errlog.close()
        run.add("mcp stdout (after close)", proc.stdout.read() if proc.stdout else b"")
        run.add("mcp stderr", (run.logs / "mcp.stderr").read_bytes())
    checks.append(
        f"check mcp stopped (stdin closed)     ok (exit {rc}, {n - 10} tool calls, no process left)"
    )


def mcp_http(run: Run, checks: list[str], canaries: Canaries) -> None:
    """`mcp --transport http` (T051): every tool variant and the raw protocol lines over real HTTP, then Ctrl-C."""
    errfile = run.logs / "mcp-http.stderr"
    proc, errlog = run.popen(SERVER_TIMEOUT, "mcp", "--transport", "http", "--port", "0", err=errfile)
    kids, n, rc, port = [], 0, None, 0
    try:
        kids = children(proc.pid)
        deadline = time.monotonic() + 20
        while not port and time.monotonic() < deadline:
            found = re.search(rb"MCP over HTTP: http://127\.0\.0\.1:(\d+)/mcp\n", errfile.read_bytes())
            port = int(found[1]) if found else 0
            time.sleep(0.05)
        if not port:
            raise Fatal("mcp http: no start line within 20 s")

        def post(label: str, body: str, host: str | None = None, origin: str | None = None) -> tuple[int, bytes]:
            headers = {"Host": host or f"127.0.0.1:{port}", "Accept": "application/json, text/event-stream"}
            if origin:
                headers["Origin"] = origin
            status, answer = request(port, "POST", "/mcp", headers, body.encode())
            run.add(f"mcp http {label}", answer)
            return status, answer

        init = {"jsonrpc": "2.0", "id": 0, "method": "initialize",
                "params": {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "leak-rust", "version": "0"}}}  # fmt: skip
        if post("initialize", json.dumps(init))[0] != 200:
            raise Fatal("mcp http: initialize was refused")
        status, answer = post("tools/list", '{"jsonrpc":"2.0","id":1,"method":"tools/list"}')
        names = {t["name"] for t in json.loads(answer.split(b"\n\n", 1)[1])["result"]["tools"]}
        if names - set(MCP_CALLS):
            raise Fatal(f"unregistered MCP tool(s): {sorted(names - set(MCP_CALLS))}")
        n = 10
        for tool, variants in MCP_CALLS.items():
            for args in variants:
                n += 1
                call = {"jsonrpc": "2.0", "id": n, "method": "tools/call", "params": {"name": tool, "arguments": args}}
                post(f"tools/call {tool} {json.dumps(args)}", json.dumps(call))
        key = canaries.values["api_key"]
        for args in ({"summary": key, "fixes": []}, {"summary": "x", "fixes": [{"text": key}]},
                     {"summary": 7, "fixes": [], "workspace": key}):  # fmt: skip
            n += 1
            call = {"jsonrpc": "2.0", "id": n, "method": "tools/call", "params": {"name": "save_report", "arguments": args}}
            post("tools/call save_report (canary in the text)", json.dumps(call))
        for label, line in MCP_RAW:
            post(label, line)
        # the guard: a rebinding Host and a foreign Origin are refused, a canary in either header is never echoed
        refused = [post("guard host", MCP_RAW[4][1], host=f"{key}.example:{port}")[0],
                   post("guard origin", MCP_RAW[4][1], origin=f"http://{key}.example")[0]]  # fmt: skip
        for method in ("GET", "DELETE"):
            status, answer = request(port, method, "/mcp", {"Host": f"127.0.0.1:{port}"})
            run.add(f"mcp http {method}", answer)
            refused.append(status)
        if refused != [421, 403, 405, 405]:
            raise Fatal(f"mcp http: the guard answered {refused}, expected [421, 403, 405, 405]")
    finally:
        rc = run.stop("mcp http", proc, kids, signal.SIGINT)
        errlog.close()
        run.add("mcp http stdout (after stop)", proc.stdout.read() if proc.stdout else b"")
        run.add("mcp http stderr", errfile.read_bytes())
    checks.append(f"check mcp http stopped (SIGINT)    ok (exit {rc}, {n - 10} tool calls, no process left)")


# -- T050: connector writes, sync apply, legacy, launcher ------------------------------------------------------


def connectors(run: Run, checks: list[str], canaries: Canaries) -> None:
    """Canaries in env values, header values and keychain secrets (the debug-build fake keychain file), in `claude`'s
    stderr (the oracle's fake `claude`, a failing call) and in an account folder's path. Every new route over real HTTP,
    then the launcher with a provider child. Scanned: the server's stdout and stderr, every answer, the fake `claude`'s
    argv log, the store and `.dump`, the launcher's output and the provider's `/proc` command line. The keychain file is
    the keychain (it holds the secrets on purpose) and is not a surface. The account-path marker may show as an account's
    folder (by design, `GET /api/accounts`), so it is checked on the argv log and the logs only, with a positive control."""
    key = canaries.values["api_key"]
    header = canaries.values[next(n for n in sorted(canaries.values) if n != "api_key")]
    marker = f"acctpath-{hashlib.sha256(key.encode()).hexdigest()[:12]}"
    agents = run.root / "conn-agents"
    hostile = agents / f".claude-{marker}"
    for folder in (agents / ".claude" / "projects", hostile / "projects"):
        folder.mkdir(parents=True)
    cbin, log, state, keychain = run.root / "conn-bin", run.logs / "claude-argv.log", run.logs / "claude-state", run.root / "keychain.json"
    cbin.mkdir()
    shutil.copy(FAKE_CLAUDE, cbin / "claude")
    (cbin / "claude").chmod(0o755)
    item = lambda command, env, headers: json.dumps({"command": command, "env": env, "headers": headers})  # noqa: E731
    keychain.write_text(json.dumps({
        "easy-personal/discord": item(["npx", "-y", "x@1"], {"DISCORD_TOKEN": key}, {"Authorization": header}),
        "easy-personal/leakprov": item(["/bin/sh", "-c", "sleep 5"], {"LEAK_SECRET": key}, {"X-Leak": header}),
    }))  # fmt: skip
    saved = dict(run.env)
    run.env.update({"PATH": f"{cbin}:/usr/bin:/bin", "EASY_PERSONAL_AGENT_ROOT": str(agents), "EASY_PERSONAL_TEST_KEYCHAIN": str(keychain),
                    "FAKE_CLAUDE_LOG": str(log), "FAKE_CLAUDE_STATE": str(state), "FAKE_CLAUDE_STDERR": key,
                    "FAKE_CLAUDE_FAIL": "add-json leak-conn-slack"})  # fmt: skip
    proc, errlog = run.popen(SERVER_TIMEOUT, "serve", "--no-ingest", err=run.logs / "conn-serve.stderr")
    kids, first, statuses = [], b"", {}
    try:
        lines = Lines(proc.stdout.fileno())
        first = lines.read(20) or b""
        match = re.fullmatch(rb"dashboard: http://127\.0\.0\.1:(\d+)/#([A-Za-z0-9_-]{43})\n", first)
        if not match:
            raise Fatal("connectors serve: no `dashboard:` line within 20 s")
        port, token = int(match[1]), match[2].decode()
        kids = children(proc.pid)
        base = {"Host": f"127.0.0.1:{port}", "x-dashboard-token": token}

        def call(label: str, method: str, path: str, body=None) -> dict:
            data = None if body is None else json.dumps(body).encode()
            status, blob = request(port, method, path, base, data)
            run.add(f"conn {label} {method} -> {status}", blob)
            statuses[label] = status
            try:
                return json.loads(blob.split(b"\n\n", 1)[1])
            except ValueError:
                return {}

        call("workspace add", "POST", "/api/workspaces", {"name": "leak-conn"})
        added = call("add confirm", "POST", "/api/connectors", {"provider": "slack", "workspace": "leak-conn", "values": {"SLACK_MCP_XOXB_TOKEN": key}, "confirm": True})
        cid = next((m for m in re.findall(r"\bc[0-9a-f]{8}\b", " ".join(added.get("lines", [])))), "c00000000")
        kept = json.loads(keychain.read_text()).get(f"easy-personal/{cid}", "")
        ok = statuses.get("add confirm") == 200 and added.get("status") == 0 and key in kept  # positive control
        checks.append(f"check conn add stored the secret in the keychain only  {'ok' if ok else 'FAILED'}")
        call("add preview", "POST", "/api/connectors", {"provider": "gmail", "workspace": "leak-conn", "values": {"GMAIL_OAUTH_PATH": key}})
        call("add twice", "POST", "/api/connectors", {"provider": "slack", "workspace": "leak-conn", "values": {"SLACK_MCP_XOXB_TOKEN": key}, "confirm": True})
        for label, body in (("key as provider", {"provider": key, "workspace": "leak-conn"}), ("key as workspace", {"provider": "slack", "workspace": key, "values": {"SLACK_MCP_XOXB_TOKEN": key}, "confirm": True}),
                            ("key as alias", {"provider": "slack", "workspace": "leak-conn", "alias": key, "values": {"SLACK_MCP_XOXB_TOKEN": key}, "confirm": True}),
                            ("key as value name", {"provider": "slack", "workspace": "leak-conn", "values": {key: 1}})):  # fmt: skip
            call(f"add {label}", "POST", "/api/connectors", body)
        account = call("account add", "POST", "/api/accounts", {"path": str(hostile)})
        aid = account.get("id", 0)
        call("account create", "POST", "/api/accounts/create", {"name": "leak-new"})
        call("account confirm", "POST", f"/api/accounts/{aid}/confirm", {"label": "Leak work"})
        call("account picks", "PUT", f"/api/accounts/{aid}/workspaces", {"workspaces": ["leak-conn"]})
        call("sync plan", "GET", "/api/sync")
        call("sync preview", "POST", "/api/sync", {})
        synced = call("sync apply (claude fails, a canary on its stderr)", "POST", "/api/sync", {"confirm": True})
        call("sync one account", "POST", "/api/sync", {"account": aid, "confirm": True})
        call("sync key as account", "POST", "/api/sync", {"account": key})
        call("alias key", "PUT", f"/api/connectors/{cid}/alias", {"alias": key, "confirm": True})
        call("alias", "PUT", f"/api/connectors/{cid}/alias", {"alias": "leak-chat", "confirm": True})
        call("move key", "POST", f"/api/connectors/{cid}/move", {"workspace": key, "confirm": True})
        call("move to orphan", "POST", f"/api/connectors/{cid}/move", {"workspace": "orphan", "confirm": True})
        call("legacy status", "GET", "/api/connectors/legacy")
        call("legacy preview", "POST", "/api/connectors/legacy", {})
        call("legacy adopt", "POST", "/api/connectors/legacy", {"confirm": True})
        call("remove", "DELETE", f"/api/connectors/{cid}", {"confirm": True})
        call("remove key as name", "DELETE", f"/api/connectors/{quote(key, safe='')}", {"confirm": True})
        call("remove pre-workspace", "DELETE", "/api/connectors/slack", {"confirm": True})
        call("connectors list", "GET", "/api/connectors")
        run.add("conn serve stdout (first line, token inside)", first + lines.buf)
    finally:
        rc = run.stop("connectors serve", proc, kids, signal.SIGINT)
        errlog.close()
        run.add("conn serve stdout (after stop)", proc.stdout.read() if proc.stdout else b"")
        run.add("conn serve stderr", (run.logs / "conn-serve.stderr").read_bytes())
    argv_log = log.read_text() if log.exists() else ""
    run.add("conn fake claude argv log", argv_log)
    ok = f"easy-personal/{cid}" not in json.loads(keychain.read_text())
    checks.append(f"check conn remove deleted the keychain item           {'ok' if ok else 'FAILED'}")
    ok = "boom" not in json.dumps(synced) and synced.get("status") == 1 and "add-json" in argv_log
    checks.append(f"check conn claude failed, its stderr not shown         {'ok' if ok else 'FAILED'}")
    argv_lines = [ln for ln in argv_log.splitlines() if not ln.startswith("CCD=")]
    ok = f"CCD={hostile}" in argv_log and not any(marker in ln for ln in argv_lines)
    ok = ok and marker not in (run.logs / "conn-serve.stderr").read_text(errors="replace")
    checks.append(f"check conn account path only in CLAUDE_CONFIG_DIR     {'ok' if ok else 'FAILED'}")
    adopted = statuses.get("legacy adopt") == 200 and statuses.get("legacy status") == 200
    checks.append(f"check conn legacy routes served                      {'ok' if adopted else 'FAILED'}")
    # the launcher: the provider child has the secret in its environment and not in its command line
    env = {**run.env}
    child = subprocess.Popen([str(LAUNCHER), "exec", "leakprov"], env=env, cwd=run.nowhere, stdin=subprocess.DEVNULL,
                             stdout=subprocess.PIPE, stderr=subprocess.PIPE)  # fmt: skip
    try:
        cmdline, environ = b"", b""
        deadline = time.monotonic() + 5
        while time.monotonic() < deadline and not cmdline.startswith(b"/bin/sh"):
            time.sleep(0.05)
            with contextlib.suppress(OSError):
                cmdline = Path(f"/proc/{child.pid}/cmdline").read_bytes()
                environ = Path(f"/proc/{child.pid}/environ").read_bytes()
        run.add("launcher provider /proc cmdline", cmdline)
        ok = cmdline.startswith(b"/bin/sh") and key.encode() in environ  # positive control: the secret is in its env
        checks.append(f"check launcher provider env holds the secret, argv not  {'ok' if ok else 'FAILED'}")
    finally:
        child.kill()  # our own child, by PID
        out, err = child.communicate(timeout=15)
        run.add("launcher exec stdout", out)
        run.add("launcher exec stderr", err)
    for label, args in (("unknown", ["exec", "nope"]), ("bad name", ["exec", key]), ("headers unknown", ["headers", "nope"])):
        done = subprocess.run([str(LAUNCHER), *args], env=env, cwd=run.nowhere, capture_output=True, stdin=subprocess.DEVNULL,
                              timeout=CHILD_TIMEOUT, check=False)  # fmt: skip
        run.add(f"launcher {label} stdout", done.stdout)
        run.add(f"launcher {label} stderr", done.stderr)
    run.env.clear()
    run.env.update(saved)
    run.store_files("store (after the connector writes)")
    run.dump("store .dump (after the connector writes)")


# -- T060: the `connector ...` and `doctor` commands -----------------------------------------------------------

# (expected exit code, argv tail, stdin). `{key}` is the planted API key, typed as a secret at the prompt (stdin: the run has
# no terminal) and as a value no message may echo; `{cid}` the id the first add made; `{acct}` the planted account folder
# whose name holds the path marker. Not asked with the key: `connector add <provider>`, whose refusal names the provider the
# owner typed, as Python's does (the owner's own terminal; "decided for you" in rust/README.md).
CONNECTOR_CLI_CALLS: list[tuple[int, list[str], str]] = [
    (0, ["workspace", "add", "leak-cli"], ""),
    (0, ["connector", "add", "slack", "--workspace", "leak-cli", "--yes"], "{key}\n"),
    (0, ["connector", "add", "teams", "--workspace", "leak-cli"], "{key}\ny\n"),  # a plain field: input(), then the question
    (1, ["connector", "add", "sendgrid", "--workspace", "leak-cli"], "{key}\nn\n"),  # asked, answered no
    (2, ["connector", "add", "discord", "--workspace", "leak-cli", "--yes"], ""),  # end of input at the secret prompt
    (1, ["connector", "add", "slack", "--workspace", "leak-cli", "--yes"], "{key}\n"),  # the workspace has a slack already
    (2, ["connector", "add", "gmail", "--workspace", "{key}", "--yes"], "{key}\n"),
    (2, ["connector", "add", "gmail", "--workspace", "leak-cli", "--alias", "{key}", "--yes"], "{key}\n"),
    (0, ["connector", "list"], ""),
    (0, ["account", "add", "{acct}"], ""),
    (0, ["account", "confirm", "{acct}", "--label", "Leak cli"], ""),
    (0, ["account", "use", "{acct}", "leak-cli"], ""),
    (1, ["connector", "sync"], ""),  # asked, end of input: aborted
    (1, ["connector", "sync", "--yes"], ""),  # `claude` fails with the key on its stderr
    (1, ["connector", "sync", "--account", "{acct}", "--yes"], ""),
    (2, ["connector", "sync", "--account", "{key}", "--yes"], ""),
    (1, ["doctor"], ""),
    (2, ["connector", "alias", "{cid}", "{key}", "--yes"], ""),
    (2, ["connector", "move", "{cid}", "{key}", "--yes"], ""),
    (2, ["connector", "move", "{key}", "orphan", "--yes"], ""),
    (2, ["connector", "remove", "{key}", "--yes"], ""),
    (0, ["connector", "alias", "{cid}", "leak-chat", "--yes"], ""),
    (0, ["connector", "move", "{cid}", "orphan", "--yes"], ""),
    (1, ["connector", "adopt-legacy"], "n\n"),
    (0, ["connector", "adopt-legacy", "--yes"], ""),
    (0, ["connector", "remove", "{cid}", "--yes"], ""),
    (0, ["connector", "remove", "sendgrid", "--yes"], ""),  # adopted above: a stored connector now
    (0, ["connector", "list"], ""),
    (1, ["doctor"], ""),
]


def connector_cli(run: Run, checks: list[str], canaries: Canaries) -> None:
    """Every `connector` action and `doctor` as one process each, with no terminal (`setsid`): the key typed as a secret on
    stdin and given where a refusal could echo it; canaries in keychain secrets (the debug-build fake keychain file), in
    `claude`'s stderr (the oracle's fake, a failing `add-json`) and in an account folder's path. Scanned: each stdout and
    stderr, the fake `claude`'s argv log, the store and `.dump`. The keychain file is the keychain and is not a surface."""
    key = canaries.values["api_key"]
    header = canaries.values[next(n for n in sorted(canaries.values) if n != "api_key")]
    marker = f"cliacct-{hashlib.sha256(key.encode()).hexdigest()[:12]}"
    agents = run.root / "cli-agents"
    hostile = agents / f".claude-{marker}"
    for folder in (agents / ".claude" / "projects", hostile / "projects"):
        folder.mkdir(parents=True)
    cbin, log, state, keychain = run.root / "cli-bin", run.logs / "cli-claude-argv.log", run.logs / "cli-claude-state", run.root / "cli-keychain.json"
    cbin.mkdir()
    shutil.copy(FAKE_CLAUDE, cbin / "claude")
    (cbin / "claude").chmod(0o755)
    item = lambda command, env, headers: json.dumps({"command": command, "env": env, "headers": headers})  # noqa: E731
    # a pre-workspace item (`connectors()` above already adopted `discord` into this store)
    keychain.write_text(json.dumps({"easy-personal/sendgrid": item(["npx", "-y", "x@1"], {"SENDGRID_API_KEY": key}, {"Authorization": header})}))
    saved = dict(run.env)
    run.env.update({"PATH": f"{cbin}:/usr/bin:/bin", "EASY_PERSONAL_AGENT_ROOT": str(agents), "EASY_PERSONAL_TEST_KEYCHAIN": str(keychain),
                    "FAKE_CLAUDE_LOG": str(log), "FAKE_CLAUDE_STATE": str(state), "FAKE_CLAUDE_STDERR": key,
                    "FAKE_CLAUDE_FAIL": "add-json leak-cli-slack", "CLAUDE_CONFIG_DIR": f"/runner/{marker}"})  # fmt: skip
    cid, outputs = "", []
    try:
        for number, (want, argv, stdin) in enumerate(CONNECTOR_CLI_CALLS, start=1):
            fill = lambda text: text.replace("{key}", key).replace("{cid}", cid).replace("{acct}", str(hostile))  # noqa: E731
            argv = [fill(a) for a in argv]
            done = subprocess.run(run.argv(CHILD_TIMEOUT, *argv), env=run.env, cwd=run.nowhere, input=fill(stdin).encode(),
                                  capture_output=True, timeout=CHILD_TIMEOUT + 15, check=False, start_new_session=True)  # fmt: skip
            label = f"connector cli #{number} {' '.join(argv[:2])}".replace(key, "<key>")
            run.add(f"{label} stdout", done.stdout)
            run.add(f"{label} stderr", done.stderr)
            outputs.append(done.stdout + done.stderr)
            if done.returncode != want:
                raise Fatal(f"{label}: exit {done.returncode}, expected {want}")
            if number == 2:
                cid = next(iter(re.findall(r"\bconnector (c[0-9a-f]{8}) ", done.stdout.decode())), "")
                kept = json.loads(keychain.read_text()).get(f"easy-personal/{cid}", "")
                ok = bool(cid) and key in kept  # positive control: the typed secret is in the keychain item
                checks.append(f"check cli add stored the typed secret in the keychain  {'ok' if ok else 'FAILED'}")
    finally:
        run.env.clear()
        run.env.update(saved)
    argv_log = log.read_text() if log.exists() else ""
    run.add("connector cli fake claude argv log", argv_log)
    ok = "add-json" in argv_log and not any(b"boom" in o for o in outputs)
    checks.append(f"check cli claude failed, its stderr not shown          {'ok' if ok else 'FAILED'}")
    argv_lines = [ln for ln in argv_log.splitlines() if not ln.startswith("CCD=")]
    ok = f"CCD={hostile}" in argv_log and not any(marker in ln for ln in argv_lines)
    checks.append(f"check cli account path only in CLAUDE_CONFIG_DIR      {'ok' if ok else 'FAILED'}")
    ok = f"easy-personal/{cid}" not in json.loads(keychain.read_text()) and "easy-personal/sendgrid" not in json.loads(keychain.read_text())
    checks.append(f"check cli remove deleted the keychain items            {'ok' if ok else 'FAILED'}")
    checks.append(f"check cli connector/doctor exit codes as expected      ok ({len(CONNECTOR_CLI_CALLS)} calls, one process each)")
    run.store_files("store (after the connector cli)")
    run.dump("store .dump (after the connector cli)")


# -- the run ---------------------------------------------------------------------------------------------------


# T058: the CLI commands. (expected exit code, argv tail). `{key}` is the planted API key typed where a refused command could echo
# its input, `{projects}` the planted transcript root, `{account}` the id of the planted `.claude-work` account (read from
# `account list`). The order matters: `acme` is created before `usage --workspace acme` and `account use` read it.
# A bad `--since` / `--limit` / unknown subcommand is not asked with the key: Python's argparse and clap name the value the
# owner typed, on stderr, in the owner's own terminal ("decided for you" in TASK_REVIEW_T058.md).
CLI_CALLS: list[tuple[int, list[str]]] = [
    (0, ["ping"]),
    (0, ["workspace", "list"]),
    (0, ["account", "list"]),  # first: it gives `{account}`
    (0, ["account", "confirm", "{account}", "--label", "Claude work"]),  # an account filter needs a confirmed account
    (0, ["workspace", "add", "acme", "--color", "#336699", "--repo", "{projects}", "--repo", "/work/leak-demo"]),
    (0, ["workspace", "add", "scratch"]),
    (0, ["workspace", "edit", "acme", "--description", "company work", "--add-repo", "/work/other"]),
    (0, ["workspace", "edit", "scratch", "--rename", "scratch2"]),
    (1, ["workspace", "delete", "scratch2"]),  # no --yes and no stdin: it asks, the answer is no
    (0, ["workspace", "delete", "scratch2", "--yes"]),
    (0, ["workspace", "create", "scratch3"]),
    (0, ["workspace", "delete", "scratch3", "--yes"]),
    (0, ["workspace", "list"]),
    (0, ["usage"]), (0, ["usage", "--workspace", "acme"]), (0, ["usage", "--workspace", "acme", "--by", "project"]),
    (0, ["usage", "--account", "{account}"]), (0, ["usage", "--account", "{account}", "--by", "day"]),
    (0, ["usage", "--account", "{account}", "--workspace", "acme"]), (0, ["usage", "--since", "2026-01-01"]),
    (0, ["usage", "--until", "2027-01-01"]), (0, ["usage", "--by", "day"]), (0, ["usage", "--by", "model"]),
    (0, ["usage", "--by", "project"]), (0, ["usage", "--by", "tool"]),
    (0, ["outliers"]), (0, ["outliers", "--since", "2026-01-01"]), (0, ["outliers", "--workspace", "acme"]),
    (0, ["outliers", "--account", "{account}"]),
    (0, ["warnings"]), (0, ["warnings", "--workspace", "acme"]), (0, ["warnings", "--account", "{account}"]),
    (0, ["warnings", "--account", "{account}", "--workspace", "acme"]),
    (0, ["plan"]), (0, ["plan", "--workspace", "acme"]), (0, ["plan", "--account", "{account}"]),
    (0, ["kit"]), (0, ["kit", "--workspace", "acme"]), (0, ["kit", "--account", "{account}"]),
    (0, ["kit", "--account", "{account}", "--workspace", "acme"]),
    (0, ["kit-findings"]), (0, ["kit-findings", "--json"]),
    (0, ["kit-findings", "--json", "--limit", "10", "--since", "2026-01-01"]),
    (0, ["account", "list", "--by", "provider"]), (0, ["account", "list", "--by", "account"]),
    (0, ["account", "use", "{account}", "acme"]), (0, ["account", "use", "{account}"]), (0, ["account", "use", "{account}", "acme"]),
    (0, ["account", "add", "{agent_root}/.claude-work"]),
    (0, ["dashboard", "--help"]),
    # refused: the key is the value no message may echo
    (2, ["workspace", "add", "{key}"]), (2, ["workspace", "add", "x", "--color", "{key}"]),
    (2, ["workspace", "add", "x", "--icon", "{key}{key}{key}{key}{key}{key}{key}{key}{key}{key}"]),
    (2, ["workspace", "add", "x", "--description", "{key}" * 40]),
    (2, ["workspace", "add", "x", "--email", "{key}" * 40]), (2, ["workspace", "add", "x", "--repo", "{key}"]),
    (2, ["workspace", "add", "x", "--repo", "/ok", "--repo", "{key}"]),
    (2, ["workspace", "edit", "{key}", "--description", "x"]), (2, ["workspace", "edit", "acme", "--rename", "{key}"]),
    (2, ["workspace", "edit", "acme", "--color", "{key}"]), (2, ["workspace", "edit", "acme", "--add-repo", "{key}"]),
    (2, ["workspace", "edit", "acme", "--remove-repo", "{key}"]), (2, ["workspace", "delete", "{key}", "--yes"]),
    (2, ["workspace", "delete", "orphan", "--yes"]), (2, ["workspace", "edit", "orphan", "--description", "x"]),
    (2, ["account", "confirm", "{key}", "--label", "x"]), (2, ["account", "confirm", "{account}", "--label", "{key}" * 10]),
    (2, ["account", "confirm", "{account}", "--label", ""]), (2, ["account", "ignore", "{key}"]),
    (2, ["account", "add", "{key}"]), (2, ["account", "add", "/{key}"]), (2, ["account", "add", "{agent_root}/{key}"]),
    (2, ["account", "use", "{key}", "acme"]), (2, ["account", "use", "{account}", "{key}"]),
    (2, ["usage", "--workspace", "{key}"]), (2, ["usage", "--account", "{key}"]), (2, ["usage", "--by", "{key}"]),
    (2, ["usage", "--since", "garbage"]), (2, ["usage", "--workspace", ""]), (2, ["outliers", "--workspace", "{key}"]),
    (2, ["outliers", "--account", "{key}"]), (2, ["warnings", "--workspace", "{key}"]), (2, ["warnings", "--account", "{key}"]),
    (2, ["plan", "--workspace", "{key}"]), (2, ["plan", "--account", "{key}"]), (2, ["kit", "--workspace", "{key}"]),
    (2, ["kit", "--account", "{key}"]), (2, ["kit", "--workspace", ""]), (2, ["kit-findings", "--limit", "0"]), (2, ["kit-findings", "--since", "garbage"]),
    (0, ["machine"]), (0, ["machine", "--json"]),  # T072: reads /proc and the store's folder only
    (0, ["effectiveness"]), (0, ["effectiveness", "--json"]), (2, ["effectiveness", "--workspace", "{key}"]),  # T075
    (2, ["effectiveness", "--account", "{key}"]), (2, ["effectiveness", "--since", "garbage"]),
    # T090: the flag goes to this gate's own EASY_PERSONAL_HOME; `now` only after `off` (in list order), so it exits 1 and
    # starts nothing. `now` with the setting on would start a real Claude Code run: never listed here.
    (0, ["agent-run", "status"]), (0, ["agent-run", "on"]), (0, ["agent-run", "status"]), (0, ["agent-run", "off"]),
    (1, ["agent-run", "now", "--workspace", "{key}"]), (2, ["agent-run", "nope"]),  # clap echoes an unknown subcommand's name
    # T194: read-only weekly counts; a bad --weeks gets `0`, not the key, because clap echoes a refused value
    (0, ["adoption"]), (0, ["adoption", "--json"]), (0, ["adoption", "--weeks", "520"]), (2, ["adoption", "--weeks", "0"]),
]
# Subcommands that are not in CLI_CALLS and are driven elsewhere in this file (or by their own task's check).
CLI_ELSEWHERE = {"ingest", "schedule", "store-info", "store-check", "serve", "mcp", "app", "tray", "help", "connector", "doctor", "hook", "hooks"}  # T106: `bridge` drives `hook` and `hooks`; T060: `connector_cli`; T076: `tray` is window-only like `app`


def cli(run: Run, checks: list[str], canaries: Canaries) -> None:
    """Every CLI command T058 added, over real argv with a planted key, one process each: stdout and stderr are scanned."""
    key, agent_root = canaries.values["api_key"], str(run.env["EASY_PERSONAL_AGENT_ROOT"])
    helped = subprocess.run(run.argv(30, "--help"), env=run.env, cwd=run.nowhere, capture_output=True, stdin=subprocess.DEVNULL, check=False)
    run.add("cli --help stdout", helped.stdout)
    listed = re.findall(r"^  ([a-z][a-z-]*)\s", helped.stdout.decode().split("Commands:")[-1].split("Options:")[0], re.M)
    asked = {argv[0] for _, argv in CLI_CALLS}
    missing = sorted(set(listed) - asked - CLI_ELSEWHERE)
    checks.append(f"check cli commands all registered   {'ok' if listed and not missing else 'FAILED'} ({len(listed)} commands" + (f"; unregistered {missing})" if missing else ")"))
    account = ""
    for number, (want, argv) in enumerate(CLI_CALLS, start=1):
        argv = [a.replace("{key}", key).replace("{projects}", str(run.env["EASY_PERSONAL_CLAUDE_PROJECTS"])).replace("{agent_root}", agent_root)
                .replace("{account}", account) for a in argv]  # fmt: skip
        done = subprocess.run(run.argv(CHILD_TIMEOUT, *argv), env=run.env, cwd=run.nowhere, capture_output=True, stdin=subprocess.DEVNULL,
                              timeout=CHILD_TIMEOUT + 15, check=False)  # fmt: skip
        label = f"cli #{number} {argv[0]} {' '.join(a for a in argv[1:2])}".replace(key, "<key>")
        run.add(f"{label} stdout", done.stdout)
        run.add(f"{label} stderr", done.stderr)
        if done.returncode != want:
            raise Fatal(f"{label}: exit {done.returncode}, expected {want}")
        if argv[:2] == ["account", "list"] and not account:
            rows = json.loads(done.stdout)["accounts"]
            work = [r for r in rows if r["provider"] == "claude" and r["config_dir_env"] and r["folder"].endswith(".claude-work")]
            if not work:
                raise Fatal("cli: the planted .claude-work account was not listed")
            account = str(work[0]["id"])
    checks.append(f"check cli exit codes as expected    ok ({len(CLI_CALLS)} calls, one process each)")
    checks.append(f"check cli account was found         {'ok' if account else 'FAILED'}")


def context_failures(run: Run, canaries: Canaries, checks: list[str], url_host_port: str, repo: Path) -> None:
    """T051: canaries in every failure path of the context source: a 500 body, a JSON-RPC error, a tool error text, and a
    URL with a canary in the user info or the path. Nothing may echo them (stdout, stderr, the store, the data folder)."""
    key = canaries.values["api_key"]
    entry = {"root": str(repo), "root_exists": True, "last_index_at": "2026-02-02T03:04:05+00:00"}
    fakes = {"status 500 body": srv([entry], **{"break": "status500", "canary": key}),
             "json-rpc error message": srv([entry], **{"break": "rpc_error", "canary": key}),
             "tool error text": srv([entry], reject_roots=[str(repo)], canary=key)}  # fmt: skip
    for label, script in fakes.items():
        fake = Fake(script)
        fake.thread.start()
        try:
            run.env["EASY_PERSONAL_CONTEXT_URL"] = f"http://127.0.0.1:{fake.server_address[1]}/mcp"
            result = run.ingest(f"ingest context failure ({label})")
        finally:
            fake.shutdown()
            fake.server_close()
            run.env.pop("EASY_PERSONAL_CONTEXT_URL", None)
        ok = result.get("context") == {"status": "no data"}
        checks.append(f"check context {label:<22} is no data  {'ok' if ok else 'FAILED'}")
    for label, url in {"user info": f"http://{key}@{url_host_port.removeprefix('http://')}/mcp",
                       "path": f"{url_host_port}/{key}", "query": f"{url_host_port}/mcp?x={key}"}.items():  # fmt: skip
        try:
            run.env["EASY_PERSONAL_CONTEXT_URL"] = url
            result = run.ingest(f"ingest context url with a canary ({label})")
        finally:
            run.env.pop("EASY_PERSONAL_CONTEXT_URL", None)
        ok = result.get("context") == {"status": "no data"}
        checks.append(f"check context url {label:<10} is no data   {'ok' if ok else 'FAILED'}")
    run.store_files("store (after the context failures)")
    run.dump("store .dump (after the context failures)")


def folder_state(home: Path) -> dict[str, tuple[int, int]]:
    """Each file of `home` -> (size, mtime in ns). Never opened: a POSIX lock of this process on a file is dropped when this
    process closes any descriptor of that file, and the `locked` variant holds its lock from this very process. The `-shm` file
    is only SQLite's shared scratch index (a read open rewrites it), so only its name counts."""
    return {p.name: (0, 0) if p.name == "store.sqlite-shm" else (p.stat().st_size, p.stat().st_mtime_ns)
            for p in sorted(home.iterdir()) if p.is_file()}  # fmt: skip


def exercise_store_check(run: Run, checks: list[str], label: str, home: Path, want: set[int], route: bool = True) -> None:
    """`store-check` (default, `--json`, `--full`, `--full --json`) and `GET /api/store/health` over the data folder `home`: every
    output becomes a surface. The route is asked twice (the second answer comes from the cache), then without the token, with
    POST and with HEAD. The four commands may make or change no file beside the store; `serve` may only add `-shm` and an empty `-wal`
    (see the end of this function); no `easy-personal-check-*` folder may stay in the temp folder."""
    tmp, saved = Path(run.env["TMPDIR"]), run.env.get("EASY_PERSONAL_HOME")
    listing = folder_state(home) if home.is_dir() else None
    run.env["EASY_PERSONAL_HOME"] = str(home)
    try:
        codes = {}
        for args in ([], ["--json"], ["--full"], ["--full", "--json"]):
            done = subprocess.run(run.argv(CHILD_TIMEOUT, "store-check", *args), env=run.env, cwd=run.nowhere,
                                  capture_output=True, stdin=subprocess.DEVNULL, timeout=CHILD_TIMEOUT + 15, check=False)  # fmt: skip
            name = f"store-check {' '.join(args)} ({label})"
            run.add(f"{name} stdout", done.stdout)
            run.add(f"{name} stderr", done.stderr)
            codes[" ".join(args)] = done.returncode
        ok = set(codes.values()) <= want
        checks.append(f"check store-check {label}, 4 forms, exit {sorted(want)}  {'ok' if ok else 'FAILED'} ({codes})")
        if listing is not None:  # the four commands run alone: no `serve` is alive, so no file may be made or changed at all
            after = folder_state(home)
            checks.append(f"check store-check made no file beside the store ({label})  {'ok' if after == listing else 'FAILED'} ({len(after)} files)")
        status = None
        if route:
            proc, errlog = run.popen(SERVER_TIMEOUT, "serve", "--no-ingest", err=run.logs / f"store-check-{label}.stderr")
            kids = []
            try:
                first = Lines(proc.stdout.fileno()).read(20) or b""
                match = re.fullmatch(rb"dashboard: http://127\.0\.0\.1:(\d+)/#([A-Za-z0-9_-]{43})\n", first)
                if not match:
                    raise Fatal("store-check serve: no `dashboard:` line within 20 s")
                port, token = int(match[1]), match[2].decode()
                kids = children(proc.pid)
                base = {"Host": f"127.0.0.1:{port}", "x-dashboard-token": token}
                for again in ("", " cached"):
                    status, blob = request(port, "GET", "/api/store/health", base)
                    run.add(f"store health route{again} ({label})", blob)
                for name, method, change in (("no token", "GET", {"x-dashboard-token": None}), ("post", "POST", {}), ("head", "HEAD", {})):
                    headers = {k: v for k, v in {**base, **change}.items() if v is not None}
                    run.add(f"store health route {name} ({label})", request(port, method, "/api/store/health", headers)[1])
            finally:
                run.stop(f"store-check serve ({label})", proc, kids, signal.SIGINT)
                errlog.close()
                run.add(f"store-check serve stderr ({label})", (run.logs / f"store-check-{label}.stderr").read_bytes())
            checks.append(f"check store health route {label}  {'ok' if status == 200 else 'FAILED'} (status {status})")
    finally:
        run.env["EASY_PERSONAL_HOME"] = saved
    left = sorted(p.name for p in tmp.iterdir() if p.name.startswith("easy-personal-check-"))
    checks.append(f"check no private copy left after {label}  {'ok' if not left else 'FAILED'} ({len(left)} folders)")
    if listing is not None:
        # T085: a `serve` makes `store.sqlite-shm` and an empty `store.sqlite-wal` once its live tail (every 100 ms) or its plan-limit
        # sampler has opened a WAL store read-only (SQLite cannot delete them on close without a write lock). On an idle machine the
        # server is gone before the first look; under load it is not. So after a `serve` only these two names may be new, a new
        # `-wal` must be empty, and every other file (and a `-wal` that was there) must keep its size and mtime.
        after = folder_state(home)
        new = set(after) - set(listing)
        wal = home / "store.sqlite-wal"
        grew = "store.sqlite-wal" in new and wal.stat().st_size != 0
        ok = not (new - SIDECARS) and not grew and all(after.get(name) == digest for name, digest in listing.items() if name in after) and set(listing) <= set(after)
        checks.append(f"check store health route made nothing beside the store but -shm and an empty -wal ({label})  {'ok' if ok else 'FAILED'} ({len(after)} files)")


def store_check(run: Run, checks: list[str], canaries: Canaries) -> None:
    """T059: `exercise_store_check` over copies of the data folder that hold canaries: in a table's rows (the table has a
    hostile name: a table name is shown by design, so a canary in a name would always be a hit), a source path, `meta` and file
    names beside the store; healthy, then with a corrupted page; a WAL with no SHM (the private-copy branch); a source name and
    a time that are text longer than the 64 characters shown (the canary is past the cut), or a BLOB; and the error answers: no
    store, not a database, a locked store, a symlinked store, no data folder."""
    values, key = canaries.values, canaries.values["api_key"]
    home = run.logs / "check-home"
    tmp = run.logs / "tmp"
    home.mkdir()
    tmp.mkdir()
    for name in ("store.sqlite", "store.sqlite-wal"):
        if (run.data / name).exists():
            shutil.copyfile(run.data / name, home / name)
    conn = sqlite3.connect(home / "store.sqlite")
    try:
        conn.execute('CREATE TABLE "evil\x1b[31m\ntable" (a, b)')
        conn.execute('INSERT INTO "evil\x1b[31m\ntable" VALUES (?, ?)', (key, values["message_text"]))
        conn.execute("UPDATE events SET source_path = source_path || ?", (values["file_path"],))
        conn.execute("INSERT INTO source_files VALUES ('m', 'claude_code', ?, 1, 0)", (values["file_path"],))
        conn.execute("INSERT INTO meta VALUES ('planted', ?)", (key,))
        conn.commit()
        conn.execute("PRAGMA wal_checkpoint(TRUNCATE)")
    finally:
        conn.close()
    pristine = run.logs / "check-pristine.sqlite"  # the planted store before the corrupted state; the variants start from it
    shutil.copyfile(home / "store.sqlite", pristine)
    planted = [f"{values['agent_name'].replace(' ', '_')}.txt", "store.sqlite.bak-v2", f"store.sqlite.bak-v3-{key}"]
    for name in planted:
        (home / name).write_bytes(b"x")

    def variant(name: str, sql: list[tuple[str, tuple]]) -> Path:
        """A copy of the planted folder with `sql` run over its store."""
        folder = run.logs / f"check-{name}"
        folder.mkdir()
        shutil.copyfile(pristine, folder / "store.sqlite")
        c = sqlite3.connect(folder / "store.sqlite")
        try:
            for statement, params in sql:
                c.execute(statement, params)
            c.commit()
            c.execute("PRAGMA wal_checkpoint(TRUNCATE)")
        finally:
            c.close()
        return folder

    saved = {name: run.env.get(name) for name in ("EASY_PERSONAL_HOME", "TMPDIR", "HOME")}
    refuse("check-home", home)
    run.env["TMPDIR"] = str(tmp)  # the checks' private copies go here, so a leftover is seen and no other run is counted
    try:
        exercise_store_check(run, checks, "healthy", home, {0})
        # a source name and a time past the 64 characters shown, and the same two as BLOBs (a canary must not show in either)
        first = "(SELECT min(rowid) FROM events)"
        exercise_store_check(run, checks, "text past the cut", variant("cut", [(
            f"UPDATE events SET source = ?, ts_utc = ? WHERE rowid = {first}", ("S" * 64 + key, "T" * 64 + key))]), {0})
        exercise_store_check(run, checks, "blob source", variant("blobsource", [(
            f"UPDATE events SET source = CAST(? AS BLOB) WHERE rowid = {first}", (key,))]), {1})
        exercise_store_check(run, checks, "blob time", variant("blobtime", [(
            f"UPDATE events SET ts_utc = CAST(? AS BLOB) WHERE rowid = {first}", (key,))]), {1})
        # a WAL with no SHM: the store and its `-wal` are read from a private copy
        folder = run.logs / "check-walnoshm"
        folder.mkdir()
        shutil.copyfile(run.data / "store.sqlite", folder / "live.sqlite")
        writer = sqlite3.connect(folder / "live.sqlite")
        try:
            writer.execute("PRAGMA journal_mode=WAL")
            writer.execute("PRAGMA wal_autocheckpoint=0")
            writer.execute("INSERT OR REPLACE INTO meta VALUES ('planted-wal', ?)", (key,))
            writer.commit()
            shutil.copyfile(folder / "live.sqlite", folder / "store.sqlite")
            shutil.copyfile(folder / "live.sqlite-wal", folder / "store.sqlite-wal")
        finally:
            writer.close()
        for stale in folder.glob("live.sqlite*"):
            stale.unlink()
        wal = (folder / "store.sqlite-wal").stat().st_size
        checks.append(f"check wal-no-shm folder has a -wal and no -shm  {'ok' if wal > 0 and not (folder / 'store.sqlite-shm').exists() else 'FAILED'} ({wal} bytes)")
        exercise_store_check(run, checks, "wal without shm", folder, {0})
        # the error answers
        (run.logs / "check-empty").mkdir()
        exercise_store_check(run, checks, "no store", run.logs / "check-empty", {1})
        notdb = run.logs / "check-notdb"
        notdb.mkdir()
        (notdb / "store.sqlite").write_bytes((key + " " + values["message_text"] + "\n").encode() * 300)
        exercise_store_check(run, checks, "not a database", notdb, {1})
        linked = run.logs / "check-linked"
        linked.mkdir()
        (linked / "store.sqlite").symlink_to(pristine)
        exercise_store_check(run, checks, "symlinked store", linked, {0})
        locked = run.logs / "check-locked"
        locked.mkdir()
        shutil.copyfile(pristine, locked / "store.sqlite")
        (locked / "store.sqlite-wal").write_bytes(b"")
        (locked / "store.sqlite-shm").write_bytes(b"")
        holder = sqlite3.connect(locked / "store.sqlite", isolation_level=None)  # exclusive WAL mode: every reader is "locked"
        try:
            holder.execute("PRAGMA locking_mode=EXCLUSIVE")
            holder.execute("SELECT count(*) FROM meta").fetchone()
            exercise_store_check(run, checks, "locked", locked, {3})
        finally:
            holder.close()
        page = int(sqlite3.connect(home / "store.sqlite").execute("PRAGMA page_size").fetchone()[0])
        with open(home / "store.sqlite", "r+b") as handle:  # one page of the planted store overwritten
            handle.seek(page * max(3, (home / "store.sqlite").stat().st_size // page // 2))
            handle.write(b"\xff" * page)
        exercise_store_check(run, checks, "corrupted", home, {1})
        for name in ("EASY_PERSONAL_HOME", "HOME"):  # no data folder at all
            run.env.pop(name, None)
        done = subprocess.run(run.argv(CHILD_TIMEOUT, "store-check", "--json"), env=run.env, cwd=run.nowhere,
                              capture_output=True, stdin=subprocess.DEVNULL, timeout=CHILD_TIMEOUT + 15, check=False)  # fmt: skip
        run.add("store-check no data folder stdout", done.stdout)
        run.add("store-check no data folder stderr", done.stderr)
        checks.append(f"check store-check with no data folder, exit 1  {'ok' if done.returncode == 1 else 'FAILED'} ({done.returncode})")
    finally:
        for name, value in saved.items():
            if value is None:
                run.env.pop(name, None)
            else:
                run.env[name] = value
    left = sorted(p.name for p in tmp.iterdir() if p.name.startswith("easy-personal-check-"))
    checks.append(f"check no easy-personal-check-* folder left in the temp folder  {'ok' if not left else 'FAILED'} ({len(left)} folders)")


def drive(run: Run, canaries: Canaries, checks: list[str]) -> None:
    # T051: easy-context's service is a fake on 127.0.0.1 whose index entries carry canaries in fields the source must not keep.
    key = canaries.values["api_key"]
    repo = run.root / "plant" / "repo"
    entry = {"project_id": key, "root": str(repo), "root_exists": True, "files": 3, "slices": 9, "status": "done",
             "last_index_at": "2026-02-02T03:04:05+00:00", "summary": key, "path": f"/home/{key}", "token": key}  # fmt: skip
    other = {**entry, "root": f"/elsewhere/{key}", "summary": key}
    unreadable = {**entry, "root": "/work/leak-demo", "last_index_at": key}  # a known project; the time is not a time
    with fake_context([entry, other, unreadable]) as (url, calls, roots):
        run.env["EASY_PERSONAL_CONTEXT_URL"] = url
        drive_with_service(run, canaries, checks)
        run.env.pop("EASY_PERSONAL_CONTEXT_URL")
    conn = sqlite3.connect(run.data / "store.sqlite")
    try:
        stored = conn.execute("SELECT project_path, last_index_at_utc FROM context_index").fetchall()
    finally:
        conn.close()
    ok = sorted(stored) == sorted([(str(repo), "2026-02-02T03:04:05+00:00"), ("/work/leak-demo", None)])
    checks.append(f"check context_index holds root+time  {'ok' if ok else 'FAILED'} ({len(stored)} rows)")
    ok = bool(calls) and set(calls) == {"list_indexes"} and set(roots) == {str(repo)}
    checks.append(f"check context service saw 1 read tool {'ok' if ok else 'FAILED'} ({len(calls)} calls)")
    context_failures(run, canaries, checks, url_host_port=url.rsplit("/", 1)[0], repo=repo)
    connectors(run, checks, canaries)
    connector_cli(run, checks, canaries)


def drive_with_service(run: Run, canaries: Canaries, checks: list[str]) -> None:
    db = run.data / "store.sqlite"
    empty = run.logs / "empty-source"
    empty.mkdir()
    first = run.ingest("ingest #0 (empty source: creates the store)", "--source", str(empty))
    if first.get("new_events") != 0:
        raise Fatal("ingest #0 read events from an empty folder")
    # A reader holds a snapshot, so the Rust writer's frames stay in the WAL after it closes (unmerged content).
    pin = sqlite3.connect(db, isolation_level=None)
    try:
        pin.execute("BEGIN")
        pin.execute("SELECT count(*) FROM events").fetchone()
        result = run.ingest("ingest #1")
        open_files = run.store_files("store (writer closed, a reader still open)")
    finally:
        pin.close()
    ok = result.get("new_events", 0) > 0
    checks.append(
        f"check ingest #1 new_events > 0       {'ok' if ok else 'FAILED'} ({result.get('new_events')})"
    )
    wal = bool(open_files.get("store.sqlite-wal")) and any(
        Canaries({"control": CONTROL}).find(b) for b in open_files.values()
    )
    checks.append(
        f"check control canary in open WAL set {'ok' if wal else 'FAILED'} (WAL {len(open_files.get('store.sqlite-wal', b''))} bytes)"
    )
    closed = run.store_files("store (after close)")
    seen = bool(Canaries({"control": CONTROL}).find(closed.get("store.sqlite", b"")))
    checks.append(f"check control canary in store file   {'ok' if seen else 'FAILED'}")
    run.dump("store .dump (after ingest #1)")
    run.run("store-info", "store-info")
    run.run("store-info --json", "store-info", "--json")
    serve(run, checks, canaries.values["api_key"])
    alerts(run, checks, canaries)
    bridge(run, checks, canaries)
    store_check(run, checks, canaries)
    mcp(run, checks, canaries)
    mcp_http(run, checks, canaries)
    app_sessions(run, checks, canaries)  # T103
    term_sessions(run, checks, canaries)  # T133
    again = run.ingest("ingest #2 (same input again)")
    checks.append(
        f"check ingest #2 adds nothing         {'ok' if again.get('new_events') == 0 else 'FAILED'} ({again.get('new_events')})"
    )
    run.ingest("ingest #3 --retention-days 3650", "--retention-days", "3650")
    cli(run, checks, canaries)
    run.store_files("store (final)")
    dump = run.dump("store .dump (final)")
    conn = sqlite3.connect(db)
    try:
        events = conn.execute("SELECT count(*) FROM events").fetchone()[0]
        errors = conn.execute("SELECT SUM(tool_error_count) FROM events").fetchone()[0]
        kit = {t: conn.execute(f"SELECT count(*) FROM {t}").fetchone()[0]
               for t in ("kit_trace_events", "ui_sessions", "verifier_scores")}  # T033: now ingested, not only scanned
    finally:
        conn.close()
    ok = events > 0 and 'INSERT INTO "events"' in dump and "/work/leak-demo" in dump
    checks.append(
        f"check events rows exist              {'ok' if ok else 'FAILED'} ({events} rows)"
    )
    ok = all(kit.values())
    checks.append(
        f"check kit/ui/verifier rows exist     {'ok' if ok else 'FAILED'} ({kit['kit_trace_events']} / {kit['ui_sessions']} / {kit['verifier_scores']} rows)"
    )
    checks.append(
        f"check failed tool_result counted     {'ok' if errors == 1 else 'FAILED'} (SUM(tool_error_count) = {errors})"
    )
    listing = sorted(p.relative_to(run.data).as_posix() for p in run.data.rglob("*"))
    run.add("data folder listing", "\n".join(listing))
    stray = [name for name in listing if name not in DATA_FILES]
    checks.append(
        f"check no stray file in data folder   {'ok' if not stray else 'FAILED'} ({len(listing)} entries)"
    )


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--self-test", action="store_true", help="run the scanner's own check only")
    parser.add_argument(
        "--keep", action="store_true", help="keep the temp folder after a clean run"
    )
    opts = parser.parse_args()
    for name in gen_golden.ENV_PATHS:
        if os.environ.get(name):
            refuse(name, os.environ[name])
    base = Path(tempfile.gettempdir()).resolve()
    refuse("TMPDIR", base)
    if base.parts[1:2] == ("mnt",):
        sys.exit("refused: the temp folder is on /mnt (a Windows drive under WSL); set TMPDIR=/tmp")
    gen_golden.guard_sqlite()  # opening anything under the real ~/.easy-personal fails loudly
    canaries = Canaries.new()
    root = Path(tempfile.mkdtemp(prefix="leak-rs-", dir=base))
    report = self_test(canaries, root)
    selftest_ok = not any(line.endswith(("MISSED", "FALSE HIT", "FAILED")) for line in report)
    report.append(
        f"self-test: {'ok' if selftest_ok else 'FAILED'} (raw, json, \\u, url, base64, base64url at 3 alignments, hex; sqlite; masking)"
    )
    if opts.self_test or not selftest_ok:
        print("\n".join(report))
        shutil.rmtree(root)
        return 0 if selftest_ok else 1
    for binary in (BINARY, LAUNCHER):
        if not binary.is_file():
            sys.exit(f"no binary at {binary.relative_to(REPO)}: run `cargo build` in rust/ first")
    plant_root = root / "plant"
    q = Canaries({n: pat.format(t=secrets.token_hex(8)) for n, pat in QUESTION_PATTERNS.items()})
    t = Canaries({n: pat.format(t=secrets.token_hex(8)) for n, pat in TRANSCRIPT_PATTERNS.items()})  # T115
    planted = plant(canaries, plant_root, q, t)
    where = planted_where(canaries, plant_root)
    before = tree_digest(plant_root)
    run = Run(BINARY, root, planted)
    run.q, run.live_only, run.bridge = q, {}, None
    run.t = t  # T115
    run.s = Canaries({n: pat.format(t=secrets.token_hex(8)) for n, pat in SESSION_PATTERNS.items()})  # T103
    run.term = Canaries({n: pat.format(t=secrets.token_hex(8)) for n, pat in TERM_PATTERNS.items()})  # T133
    run.b143 = Canaries({n: pat.format(t=secrets.token_hex(8)) for n, pat in BRAIN_PATTERNS.items()})  # T143
    plant_brain(run, run.b143.values["brain_report"])
    checks, failure = [], None
    try:
        drive(run, canaries, checks)
    except Fatal as exc:
        failure = str(exc)
    untouched = tree_digest(plant_root) == before
    checks.append(
        f"check planted sources unchanged      {'ok' if untouched else 'FAILED'} (sha256 of the tree)"
    )
    hits, scanned = scan(canaries, run.out)
    q_hits, q_checks = question_scan(run)
    checks.extend(q_checks)
    t_hits, t_checks = transcript_scan(run)  # T115
    checks.extend(t_checks)
    s_hits, s_checks = session_scan(run)  # T103
    checks.extend(s_checks)
    brain_hits, brain_checks = brain_scan(run)  # T143
    checks.extend(brain_checks)
    checks.extend(note_ran(run))  # T164
    term_hits, term_checks = term_scan(run)  # T133
    checks.extend(term_checks)
    b_hits, b_checks = bridge_scan(run) if run.bridge else ([], ["check T106 bridge ran  FAILED"])
    checks.extend(b_checks)
    live_hits = live_only_scan(canaries, run.live_only)
    hits += live_hits
    checks.append(f"check alerts live answer, every canary  {'ok' if not live_hits else 'FAILED'} ({len(canaries.values)} canaries, "
                  f"{len(ALERTS_LIVE_EXPECTED)} planted names cut out, {len(run.live_only)} answers)")  # fmt: skip
    surfaces = len(run.out)
    total = sum(size(b) for b in run.out.values())
    fingerprint = hashlib.sha256("\0".join(sorted(canaries.values.values())).encode()).hexdigest()[
        :12
    ]  # differs per run
    report.append(
        f"canaries: {len(canaries.values)} (patterns in tests/leak/canaries.py: {len(PATTERNS)}), set fingerprint {fingerprint}"
    )
    for name in canaries.values:
        files = where[name]
        shown = ", ".join(files[:3]) + (f" +{len(files) - 3} more" if len(files) > 3 else "")
        report.append(
            f"canary {name:<24} planted in {shown or 'NOWHERE'}; scanned on {scanned[name]}/{surfaces} surfaces"
        )
    for label, blob in run.out.items():
        report.append(f"surface {label}: {size(blob)} bytes")
    report.extend(checks)
    problems = [c for c in checks if " FAILED" in c]
    problems += [f"canary {n} was planted nowhere" for n, files in where.items() if not files]
    problems += [
        f"canary {n} was scanned on {k} of {surfaces} surfaces"
        for n, k in scanned.items()
        if k != surfaces
    ]
    if len(canaries.values) != len(PATTERNS):
        problems.append("the canary set differs from PATTERNS")
    if failure:
        problems.append(failure)
    problems += q_hits + s_hits + b_hits + t_hits + term_hits + brain_hits
    for name, form, label, cut in hits:
        report.append(f"HIT canary {name} as {form} in [{label}]: {cut}")
    text = "\n".join(report)
    if canaries.find(text) or q.find(text) or run.s.find(text) or run.t.find(text) or run.b143.find(text) or run.term.find(text) or (run.bridge and run.bridge[0].find(text)):  # the report must not become a leak
        print("leak check: the report itself would hold a canary; it was withheld")
        print(f"temp folder kept: {root}")
        return 1
    print(text)
    for problem in problems:
        print(f"FAILED: {problem}")
    if hits or problems:
        print(f"temp folder kept: {root}")
        print(
            f"leak check: {len(hits)} hits over {len(canaries.values)} canaries, {surfaces} surfaces, {total} bytes"
            + (f"; {len(problems)} failed checks" if problems else "")
        )
        return 1
    if opts.keep:
        print(f"temp folder kept: {root}")
    else:
        shutil.rmtree(root)
    print(
        f"leak check: 0 hits over {len(canaries.values)} canaries, {surfaces} surfaces, {total} bytes"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
