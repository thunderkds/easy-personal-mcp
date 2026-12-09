//! Own flows (T109, FR-119): `GET /api/kit/workflow` with the owner's `flows.json`, `GET /api/kit/flow-names` (T167: the
//! names the editor offers, `easy_personal_core::flow_names`), and the three writes
//! `PUT /api/kit/flows/{id}`, `DELETE /api/kit/flows/{id}` and `PUT /api/kit/flow-projects`. They sit behind the guard in
//! `server.rs` and use the body rules of `writes.rs` (content type 415, size 413, JSON 400).
//!
//! - The file lives in the data folder the store lives in (`EASY_PERSONAL_HOME`, else `~/.easy-personal`): the folder of the
//!   store path the `Api` was given. Nothing is read from a repo (NFR-003) and the store is never opened.
//! - A write reads the current file, makes the edit in `easy_personal_core::workflow`, checks the whole result, and only then
//!   writes a new owner-only file (mode 0600, made 0700 folder when missing) beside the old one and renames it over it, as
//!   the agent run flag is written. One lock around the three steps, so two writes of this process never lose one.
//! - A refused body is 400, an absent flow to delete is 404, and a file that is already invalid (or a symlink) is 409 and is
//!   left as it is. Every text is one line and carries nothing the page sent or the file held (NFR-002).

#![allow(clippy::result_large_err)]

use crate::api::{Api, INTERNAL, UNREADABLE, respond, store_failure};
use crate::session_names::dir_of;
use crate::writes::{fail, parse, raw_body};
use axum::extract::{Path, Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use easy_personal_core::flow_names::flow_names;
use easy_personal_core::store::{self, StoreError};
use easy_personal_core::workflow::{self, OWN_FILE};
use serde_json::Value;
use std::fs::{self, DirBuilder, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::Path as FsPath;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

/// Read-modify-write of `flows.json`, one at a time in this process.
static LOCK: Mutex<()> = Mutex::new(());

const NOT_WRITABLE: &str = "flows.json cannot be written right now";
const NO_FOLDER: &str = "the data folder is not known";

/// Why an edit did not happen.
enum Refusal {
    Bad(String),
    Absent,
}

/// Runs the blocking part off the async workers; a panic says nothing about why.
async fn blocking(work: impl FnOnce() -> Response + Send + 'static) -> Response {
    tokio::task::spawn_blocking(work)
        .await
        .unwrap_or_else(|_| fail(StatusCode::INTERNAL_SERVER_ERROR, INTERNAL))
}

/// `GET /api/kit/workflow`: the built-ins, then the own flows; a missing folder or file is none, a refused file is
/// `own_error` and still 200.
pub(crate) async fn get(State(api): State<Api>) -> Response {
    let dir = dir_of(&api);
    blocking(move || {
        let own = dir.map_or_else(
            || (Vec::new(), serde_json::Map::new(), None),
            |dir| workflow::own_flows(&dir),
        );
        respond(StatusCode::OK, &workflow::json_with(own))
    })
    .await
}

/// `GET /api/kit/flow-names` (T167, FR-120): the names the flow editor offers beside the flows' values, from the kit, the
/// live tail and the store (read-only). No store yet is the kit's and the tail's names; any other store problem is the 503
/// of the other store routes.
pub(crate) async fn names(State(api): State<Api>) -> Response {
    let live = api.live_events();
    blocking(move || {
        let conn = match (api.store_path)().and_then(|path| store::open_checked(&path)) {
            Ok(conn) => Some(conn),
            Err(StoreError::NoStore | StoreError::NoHome) => None,
            Err(error) => {
                let (status, text) = store_failure(error);
                return fail(status, &text);
            }
        };
        match flow_names(conn.as_ref(), &live) {
            Ok(body) => respond(StatusCode::OK, &body),
            Err(_) => fail(StatusCode::SERVICE_UNAVAILABLE, UNREADABLE),
        }
    })
    .await
}

/// A body that is one JSON object.
async fn object_body(req: Request) -> Result<Value, Response> {
    let (_, raw) = raw_body(req).await?;
    match parse(&raw) {
        None => Err(fail(StatusCode::BAD_REQUEST, "body must be JSON")),
        Some(body @ Value::Object(_)) => Ok(body),
        Some(_) => Err(fail(StatusCode::BAD_REQUEST, "body must be a JSON object")),
    }
}

/// `PUT /api/kit/flows/{id}`: creates or replaces one flow; the body is the flow and its `id` equals the path's.
pub(crate) async fn put_flow(
    State(api): State<Api>,
    Path(id): Path<String>,
    req: Request,
) -> Response {
    let flow = match object_body(req).await {
        Ok(flow) => flow,
        Err(answer) => return answer,
    };
    edit(api, move |current| {
        workflow::put_flow(current, &id, &flow).map_err(Refusal::Bad)
    })
    .await
}

/// `DELETE /api/kit/flows/{id}`: removes an own flow and the repos that used it; a built-in or unknown id is a 404.
pub(crate) async fn delete_flow(State(api): State<Api>, Path(id): Path<String>) -> Response {
    edit(api, move |current| {
        workflow::delete_flow(current, &id).ok_or(Refusal::Absent)
    })
    .await
}

/// `PUT /api/kit/flow-projects`: the body is the whole repo -> flow map; it replaces the stored one.
pub(crate) async fn put_projects(State(api): State<Api>, req: Request) -> Response {
    let projects = match object_body(req).await {
        Ok(projects) => projects,
        Err(answer) => return answer,
    };
    edit(api, move |current| {
        workflow::set_projects(current, &projects).map_err(Refusal::Bad)
    })
    .await
}

/// The shared part of a write: lock, read the file (an invalid one is 409), make the edit, store it, answer the new GET body.
async fn edit(
    api: Api,
    change: impl FnOnce(&Value) -> Result<Value, Refusal> + Send + 'static,
) -> Response {
    let Some(dir) = dir_of(&api) else {
        return fail(StatusCode::SERVICE_UNAVAILABLE, NO_FOLDER);
    };
    blocking(move || {
        let _held = LOCK
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let current = match workflow::read_file(&dir) {
            Ok(file) => file.unwrap_or_else(workflow::empty_file),
            Err(line) => return fail(StatusCode::CONFLICT, &line),
        };
        let next = match change(&current) {
            Ok(next) => next,
            Err(Refusal::Bad(line)) => return fail(StatusCode::BAD_REQUEST, &line),
            Err(Refusal::Absent) => return fail(StatusCode::NOT_FOUND, "no such flow"),
        };
        match store(&dir, &next) {
            Ok(()) => respond(StatusCode::OK, &workflow::json_with(workflow::split(&next))),
            Err(_) => fail(StatusCode::INTERNAL_SERVER_ERROR, NOT_WRITABLE),
        }
    })
    .await
}

/// Writes `file` as a new owner-only file in `dir` and renames it over `flows.json`, so a reader sees the old file or the
/// whole new one. The folder is made 0700 when missing. A symlinked `flows.json` never gets here (`read_file` refused it).
fn store(dir: &FsPath, file: &Value) -> io::Result<()> {
    match DirBuilder::new().recursive(true).mode(0o700).create(dir) {
        Err(e) if e.kind() != io::ErrorKind::AlreadyExists => return Err(e),
        _ => {}
    }
    // a name of this write's own: another process (the window beside `serve`) may be writing too
    static N: AtomicU64 = AtomicU64::new(0);
    let new = dir.join(format!(
        "{OWN_FILE}.new.{}.{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let mut out = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW)
        .open(&new)?;
    let written = out
        .write_all(&serde_json::to_vec(file).map_err(io::Error::other)?)
        .and_then(|()| out.sync_all());
    drop(out);
    written
        .and_then(|()| fs::rename(&new, dir.join(OWN_FILE)))
        .inspect_err(|_| {
            let _ = fs::remove_file(&new);
        })
}
