//! T196 (FR-167): what is inside each main session, for the tree of the Live and the Past list: the answer of the core's
//! `families::Index` over the confirmed accounts' `projects` folders, kept a few seconds. The files are read off the
//! runtime workers and nothing is stored or logged.

use crate::api::{Api, error_body};
use crate::app_session::ResumeId;
use crate::transcript_route::{answer, real_roots};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::Response;
use easy_personal_core::families::{Families, Index};
use easy_personal_core::store;
use serde_json::{Value, json};
use std::collections::HashSet;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

/// How old an answer may be, and how often an open live stream asks for a new one.
pub(crate) const FRESH: Duration = Duration::from_secs(3);
/// The most sub-processes `GET /api/live/sessions/{id}/processes` lists.
const PROCESSES_MAX: usize = 200;

#[derive(Default)]
struct Shown {
    families: Arc<Families>,
    /// Moves when a session, a parent or a count changed: the streams then send a snapshot.
    version: u64,
    read: Option<Instant>,
    asked: Option<Instant>,
}

/// The families as last read. Two locks, so a stream that only looks never waits for a scan.
#[derive(Default)]
pub(crate) struct Cache {
    index: Mutex<Index>,
    shown: Mutex<Shown>,
}

fn lock<T>(of: &Mutex<T>) -> MutexGuard<'_, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Cache {
    /// The version and the families as last read; no file is touched.
    pub(crate) fn shown(&self) -> (u64, Arc<Families>) {
        let shown = lock(&self.shown);
        (shown.version, Arc::clone(&shown.families))
    }

    /// Is a stream to ask for a new read? At most one of them each [`FRESH`].
    pub(crate) fn due(&self) -> bool {
        let mut shown = lock(&self.shown);
        let due = shown.asked.is_none_or(|t| t.elapsed() >= FRESH);
        if due {
            shown.asked = Some(Instant::now());
        }
        due
    }

    /// The families, read again when the last answer is older than `age`. Blocking. `conn` gives the confirmed accounts.
    pub(crate) fn read(&self, conn: &rusqlite::Connection, age: Duration) -> Arc<Families> {
        let mut index = lock(&self.index);
        {
            let shown = lock(&self.shown);
            if shown.read.is_some_and(|t| t.elapsed() < age) {
                return Arc::clone(&shown.families);
            }
        }
        let now = Arc::new(index.scan(&real_roots(conn)));
        let mut shown = lock(&self.shown);
        shown.version += u64::from(!shown.families.same_tree(&now));
        shown.families = Arc::clone(&now);
        shown.read = Some(Instant::now());
        now
    }
}

/// The refresh of an open stream; a store that cannot be read keeps the last answer.
pub(crate) fn refresh(api: &Api) {
    if let Some(conn) = (api.store_path)()
        .ok()
        .and_then(|path| store::open_checked(&path).ok())
    {
        api.families.read(&conn, Duration::ZERO);
    }
}

/// `inside`: how many sub-agents (and how many of them run) and sub-processes are in the whole tree of the session; `None` for an empty one.
fn inside(families: &Families, id: &str) -> Option<Value> {
    let c = families.counts(id);
    (c.agents + c.processes > 0).then(|| {
        json!({"agents": c.agents, "agents_running": c.agents_running, "processes": c.processes})
    })
}

/// Adds `inside` to the sessions of a live snapshot. A session whose parent left the list gets the nearest listed one above
/// it as `parent_session`, so it stays in its tree.
pub(crate) fn add_to_snapshot(data: &mut Value, families: &Families) {
    let sessions = || data["sessions"].as_array().into_iter().flatten();
    let listed: HashSet<String> = sessions()
        .filter_map(|s| s["session_id"].as_str().map(str::to_owned))
        .collect();
    for session in data["sessions"].as_array_mut().into_iter().flatten() {
        let Some(id) = session["session_id"].as_str().map(str::to_owned) else {
            continue;
        };
        if let Some(found) = inside(families, &id) {
            session["inside"] = found;
        }
        if session["parent_session"].is_string()
            && let Some(up) = families
                .ancestors(&id)
                .into_iter()
                .find(|up| listed.contains(*up))
        {
            session["parent_session"] = json!(up);
        }
    }
}

/// Adds `inside` (or null) and `parent_session` (the session that started it, or null) to the sessions of a past page.
pub(crate) fn add_to_past(body: &mut Value, families: &Families) {
    for session in body["sessions"].as_array_mut().into_iter().flatten() {
        let Some(id) = session["id"].as_str().map(str::to_owned) else {
            continue;
        };
        session["inside"] = json!(inside(families, &id));
        session["parent_session"] = json!(families.node(&id).and_then(|n| n.parent.as_deref()));
    }
}

/// `GET /api/live/sessions/{id}/processes`: `{processes: [{id, parent, project, command, first, last, agents}], total}`, every
/// sub-process below the session, the newest first by the last write, at most [`PROCESSES_MAX`]. A session with none, and one
/// nobody knows, lists nothing.
pub(crate) async fn processes(State(api): State<Api>, Path(id): Path<String>) -> Response {
    let Some(id) = ResumeId::new(&id) else {
        return answer(StatusCode::NOT_FOUND, &error_body("no such session"));
    };
    let outcome = tokio::task::spawn_blocking(move || {
        let path = (api.store_path)().map_err(crate::api::store_failure)?;
        let conn = store::open_checked(&path).map_err(crate::api::store_failure)?;
        let families = api.families.read(&conn, FRESH);
        let mut found: Vec<_> = families
            .inside(id.as_str())
            .into_iter()
            .filter_map(|id| Some((id, families.node(id)?)))
            .collect();
        found.sort_by(|a, b| (&b.1.last, b.0).cmp(&(&a.1.last, a.0)));
        let total = found.len();
        let list: Vec<Value> = found
            .into_iter()
            .take(PROCESSES_MAX)
            .map(|(id, n)| {
                json!({"id": id, "parent": n.parent, "project": n.project, "command": n.command,
                       "first": n.first, "last": n.last, "agents": n.agents})
            })
            .collect();
        Ok(json!({"processes": list, "total": total}))
    })
    .await;
    match outcome {
        Ok(Ok(body)) => answer(StatusCode::OK, &body),
        Ok(Err((status, text))) => answer(status, &error_body(&text)),
        Err(_) => answer(
            StatusCode::INTERNAL_SERVER_ERROR,
            &error_body(crate::api::INTERNAL),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live_feed::LiveStream;
    use crate::server::router;
    use axum::body::Body;
    use axum::http::Request;
    use easy_personal_core::live::{LiveTail, Root};
    use easy_personal_core::prices::PriceTable;
    use http_body_util::BodyExt;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU32, Ordering};
    use tower::ServiceExt;

    /// 2026-01-20T00:00:00Z.
    const NOW: i64 = 1_768_867_200_000_000;
    const MUM: &str = "5e55c0de-0000-4000-8000-000000000001";
    const KID: &str = "5e55c0de-0000-4000-8000-000000000002";
    const DEEP: &str = "5e55c0de-0000-4000-8000-000000000003";
    const STRAY: &str = "5e55c0de-0000-4000-8000-000000000004";

    struct Temp(PathBuf);

    impl Temp {
        /// A store with one confirmed account whose `projects/p` holds a main session, a `/verify` it started, one that one
        /// started, two sub-agents; a transcript outside the account says it is a child too.
        fn new() -> Temp {
            static N: AtomicU32 = AtomicU32::new(0);
            let dir = std::env::temp_dir().join(format!(
                "easy-personal-rs-t196-{}-{}",
                std::process::id(),
                N.fetch_add(1, Ordering::SeqCst)
            ));
            let _ = std::fs::remove_dir_all(&dir);
            let temp = Temp(dir);
            let p = temp.0.join("projects/p");
            std::fs::create_dir_all(p.join(format!("{MUM}/subagents"))).unwrap();
            for agent in ["a1", "a2"] {
                std::fs::write(
                    p.join(format!("{MUM}/subagents/agent-{agent}.jsonl")),
                    "{}\n",
                )
                .unwrap();
            }
            std::fs::create_dir_all(temp.0.join("away")).unwrap();
            let verify =
                "<command-name>/verify</command-name>\n<command-args>CANARY</command-args>";
            for (dir, id, parent, kind, text) in [
                ("projects/p", MUM, None, "cli", "CANARY hello"),
                ("projects/p", KID, Some(MUM), "sdk-cli", verify),
                ("projects/p", DEEP, Some(KID), "sdk-cli", "CANARY do it"),
                ("away", STRAY, Some(MUM), "sdk-cli", "CANARY"),
            ] {
                let file = temp.0.join(dir).join(format!("{id}.jsonl"));
                std::fs::write(file, transcript(id, parent, kind, text)).unwrap();
            }
            let conn = rusqlite::Connection::open({
                let parity = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../../parity/store-v11.sqlite");
                std::fs::copy(parity, temp.store()).unwrap();
                temp.store()
            })
            .unwrap();
            conn.execute_batch("DELETE FROM events").unwrap();
            conn.execute(
                "INSERT INTO agent_accounts (provider, folder, label, status) VALUES ('claude', ?1, 'T196', 'confirmed')",
                [temp.0.display().to_string()],
            )
            .unwrap();
            for (n, id) in [MUM, KID, DEEP, STRAY].into_iter().enumerate() {
                conn.execute(
                    "INSERT INTO events (machine_id, source, source_path, inode, byte_offset, abstained, ts_utc, session_id, project_path) \
                     VALUES ('m', 'claude_code', 'f', 1, ?1, 0, ?2, ?3, ?4)",
                    rusqlite::params![
                        n as i64,
                        format!("2026-01-19T0{n}:00:00.000000Z"),
                        id,
                        if id == MUM { "/w/shop" } else { "/w/wt-1" }
                    ],
                )
                .unwrap();
            }
            temp
        }
        fn store(&self) -> PathBuf {
            self.0.join("store.sqlite")
        }
        fn api(&self) -> Api {
            let store = self.store();
            Api::new(move || Ok(store.clone()), || NOW)
        }
    }

    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn transcript(id: &str, parent: Option<&str>, kind: &str, text: &str) -> String {
        let mut out = String::new();
        if let Some(parent) = parent {
            let head = json!({"type": "derived-from", "v": 1, "sessionId": id, "sessions": [
                {"type": "claude_code_session", "id": parent, "via": "subprocess", "started": id}]});
            out = format!("{head}\n");
        }
        let user = json!({"type": "user", "sessionId": id, "cwd": "/w/wt-1", "entrypoint": kind, "isSidechain": false,
                          "timestamp": "2026-01-19T23:59:00Z", "message": {"role": "user", "content": text}});
        let says = json!({"type": "assistant", "sessionId": id, "cwd": "/w/wt-1", "entrypoint": kind, "isSidechain": false,
                          "timestamp": "2026-01-19T23:59:30Z", "message": {"id": format!("m-{id}"), "model": "x",
                          "stop_reason": "end_turn", "content": [{"type": "text", "text": "ok"}]}});
        out + &format!("{user}\n{says}\n")
    }

    async fn get(api: &Api, path: &str) -> (u16, Value) {
        let request = Request::builder()
            .uri(path)
            .header("host", "127.0.0.1:4243")
            .header("x-dashboard-token", "test-token");
        let response = router("test-token".into(), 4243, api.clone())
            .oneshot(request.body(Body::empty()).unwrap())
            .await
            .unwrap();
        let status = response.status().as_u16();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        (status, serde_json::from_slice(&bytes).unwrap())
    }

    #[tokio::test]
    async fn the_processes_of_a_session_are_listed_without_any_prompt_text() {
        let temp = Temp::new();
        let api = temp.api();
        let (status, body) = get(&api, &format!("/api/live/sessions/{MUM}/processes")).await;
        assert_eq!((status, &body["total"]), (200, &json!(2)));
        assert!(!body.to_string().contains("CANARY"), "{body}");
        let find = |id: &str| {
            let list = body["processes"].as_array().unwrap();
            list.iter().find(|p| p["id"] == id).unwrap().clone()
        };
        let mut kid = find(KID);
        assert!(kid["last"].take().is_string());
        assert_eq!(
            kid,
            json!({"id": KID, "parent": MUM, "project": "wt-1", "command": "/verify",
                   "first": "2026-01-19T23:59:00.000000Z", "last": null, "agents": 0})
        );
        assert_eq!(find(DEEP)["parent"], KID);
        for (id, want) in [
            (STRAY, 200),
            ("5e55c0de-0000-4000-8000-0000000000ff", 200),
            ("not-hex", 404),
        ] {
            let (status, body) = get(&api, &format!("/api/live/sessions/{id}/processes")).await;
            assert_eq!(status, want, "{id}");
            assert!(want == 404 || body == json!({"processes": [], "total": 0}));
        }
    }

    #[tokio::test]
    async fn a_past_page_holds_main_sessions_with_what_is_inside_them() {
        let temp = Temp::new();
        let api = temp.api();
        let rows = |body: Value| -> Vec<Value> {
            let list = body["sessions"].as_array().unwrap().clone();
            list.into_iter()
                .map(|s| json!([s["id"], s["inside"], s["parent_session"]]))
                .collect()
        };
        let (_, body) = get(&api, "/api/sessions/past").await;
        // a transcript outside the account is not read, so nothing says who started it
        assert_eq!(
            rows(body),
            [
                json!([STRAY, null, null]),
                json!([MUM, {"agents": 2, "agents_running": 0, "processes": 2}, null])
            ]
        );
        let (_, body) = get(&api, "/api/sessions/past?project=wt-1").await;
        assert_eq!(
            rows(body),
            [
                json!([STRAY, null, null]),
                json!([KID, {"agents": 0, "agents_running": 0, "processes": 1}, MUM])
            ]
        );
    }

    #[test]
    fn a_live_snapshot_says_what_is_inside_and_is_sent_again_when_that_changes() {
        let temp = Temp::new();
        let api = temp.api();
        let projects = temp.0.join("projects");
        let kid = projects.join(format!("p/{KID}.jsonl"));
        let away = temp.0.join("away").join("kid");
        // the process between the two is not in the live list: only its transcript's head is known
        std::fs::rename(&kid, &away).unwrap();
        let mut tail = LiveTail::new(PriceTable::shipped().unwrap());
        let roots = [Root {
            account: None,
            projects,
        }];
        tail.poll_once(&roots, NOW, None);
        std::fs::rename(&away, &kid).unwrap();
        let mut stream = LiveStream::new(None, true).with_families(Arc::clone(&api.families));
        let sent = |stream: &mut LiveStream| -> Option<Value> {
            let out = String::from_utf8(stream.step(Some(&tail), NOW)).unwrap();
            let line = out.lines().find_map(|l| l.strip_prefix("data: "))?;
            let data: Value = serde_json::from_str(line).unwrap();
            let mut rows: Vec<Value> = data["sessions"].as_array().unwrap().clone();
            rows.sort_by_key(|s| s["session_id"].as_str().map(str::to_owned));
            Some(
                rows.iter()
                    .map(|s| {
                        json!([
                            s["session_id"],
                            s["inside"],
                            s["parent_session"],
                            s["finished"]
                        ])
                    })
                    .collect(),
            )
        };
        assert_eq!(
            sent(&mut stream),
            Some(json!([[MUM, null, null, null], [DEEP, null, KID, true]]))
        );
        assert_eq!(sent(&mut stream), None);
        refresh(&api);
        assert_eq!(
            sent(&mut stream),
            Some(json!([
                [MUM, {"agents": 2, "agents_running": 0, "processes": 2}, null, null],
                [DEEP, null, MUM, true]
            ]))
        );
        refresh(&api);
        assert_eq!(sent(&mut stream), None, "nothing changed");
    }

    #[test]
    fn one_stream_at_a_time_asks_for_a_new_read() {
        let cache = Cache::default();
        assert!(cache.due());
        assert!(!cache.due());
    }
}
