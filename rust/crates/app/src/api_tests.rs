//! In-process tests of the API routes: the real router (guard included) is called with `tower::ServiceExt::oneshot`,
//! with a store path and a clock injected through `Api`. `warnings` and `plan` depend on the current time, so they are
//! compared with the goldens here under the manifests' `frozen_now`; the binary has no way to set the clock.
//! Every store is a temp copy of a parity store: the fixtures are never opened, nor `~/.easy-personal`.

use super::*;
use crate::server::router;
use axum::body::Body;
use axum::http::Request;
use http_body_util::BodyExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use tower::ServiceExt;

const TOKEN: &str = "test-token";
const PORT: u16 = 4242;
/// `frozen_now` of both manifests (`2026-01-20T00:00:00+00:00`), in microseconds since the epoch.
const FROZEN_NOW: i64 = 1_768_867_200_000_000;

fn parity(rel: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../parity")
        .join(rel)
}

fn json_file(rel: &str) -> Value {
    serde_json::from_str(&std::fs::read_to_string(parity(rel)).unwrap()).unwrap()
}

/// A temp folder holding a copy of `fixture` as `store.sqlite`; removed on drop.
struct TempStore {
    dir: PathBuf,
}

impl TempStore {
    fn new(fixture: &str) -> Self {
        static N: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "easy-personal-rs-t014-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::SeqCst)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::copy(parity(fixture), dir.join("store.sqlite")).unwrap();
        TempStore { dir }
    }

    fn path(&self) -> PathBuf {
        self.dir.join("store.sqlite")
    }
}

impl Drop for TempStore {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn app(path: PathBuf, now: i64) -> Router {
    router(
        TOKEN.into(),
        PORT,
        Api::new(move || Ok(path.clone()), move || now),
    )
}

/// `GET path` with a good Host and token (or none): status and parsed JSON body.
async fn get(app: &Router, path: &str, token: bool) -> (StatusCode, Value) {
    let mut request = Request::builder()
        .uri(path)
        .header("host", format!("127.0.0.1:{PORT}"));
    if token {
        request = request.header("x-dashboard-token", TOKEN);
    }
    let response = app
        .clone()
        .oneshot(request.body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

#[test]
fn the_frozen_clock_constant_is_the_manifests() {
    for dir in ["golden", "golden-rich"] {
        let manifest = json_file(&format!("{dir}/manifest.json"));
        assert_eq!(manifest["frozen_now"], "2026-01-20T00:00:00+00:00", "{dir}");
    }
    // 2026-01-20 is 20,473 days after the epoch
    assert_eq!(FROZEN_NOW, 20_473 * 86_400 * 1_000_000);
}

#[tokio::test]
async fn warnings_and_plan_equal_the_goldens_under_the_frozen_clock() {
    for (dir, fixture) in [
        ("golden", "store-v11.sqlite"),
        ("golden-rich", "store-rich/store-v11.sqlite"),
    ] {
        let store = TempStore::new(fixture);
        let app = app(store.path(), FROZEN_NOW);
        for (route, file) in [
            ("/api/warnings", "api__warnings__all.json"),
            ("/api/plan", "api__plan__all.json"),
        ] {
            let (status, body) = get(&app, route, true).await;
            assert_eq!(status, 200, "{dir} {route}: {body}");
            assert_eq!(body, json_file(&format!("{dir}/{file}")), "{dir} {route}");
        }
    }
}

#[tokio::test]
async fn the_routes_use_the_injected_clock_not_the_system_one() {
    // The rich store's 7-day windows end at the frozen time; a clock a year later sees them empty.
    let store = TempStore::new("store-rich/store-v11.sqlite");
    let later = FROZEN_NOW + 366 * 86_400 * 1_000_000;
    let (_, now) = get(&app(store.path(), FROZEN_NOW), "/api/warnings", true).await;
    let (_, then) = get(&app(store.path(), later), "/api/warnings", true).await;
    assert_ne!(now, then);
    assert_eq!(now, json_file("golden-rich/api__warnings__all.json"));
}

#[tokio::test]
async fn a_refused_request_never_reaches_the_store() {
    let calls = Arc::new(AtomicUsize::new(0));
    let counted = calls.clone();
    let app = router(
        TOKEN.into(),
        PORT,
        Api::new(
            move || {
                counted.fetch_add(1, Ordering::SeqCst);
                Err(StoreError::NoStore)
            },
            || FROZEN_NOW,
        ),
    );
    for route in ["/api/usage/summary", "/api/warnings", "/api/plan"] {
        let (status, body) = get(&app, route, false).await;
        assert_eq!(
            (status, body),
            (StatusCode::FORBIDDEN, json!({"error": "forbidden"})),
            "{route}"
        );
    }
    assert_eq!(calls.load(Ordering::SeqCst), 0, "no token, no store lookup");
    let (status, _) = get(&app, "/api/usage/summary?workspace=x", true).await;
    assert_eq!(
        status, 503,
        "a filter is resolved against the store, not refused"
    );
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    let (status, _) = get(&app, "/api/usage/summary", true).await;
    assert_eq!(status, 503);
    assert_eq!(calls.load(Ordering::SeqCst), 2);
}

#[tokio::test(flavor = "current_thread")]
async fn a_store_read_does_not_block_the_async_worker() {
    // One worker thread only. The store lookup sleeps 400 ms: if it ran on the worker, the guard's 403 for the
    // second request could not be answered before it ended.
    let app = router(
        TOKEN.into(),
        PORT,
        Api::new(
            || {
                std::thread::sleep(std::time::Duration::from_millis(400));
                Err(StoreError::NoStore)
            },
            || FROZEN_NOW,
        ),
    );
    let start = std::time::Instant::now();
    let slow = async {
        let (status, _) = get(&app, "/api/usage/summary", true).await;
        (status, start.elapsed())
    };
    let fast = async {
        tokio::task::yield_now().await; // let the slow request start its blocking read first
        let (status, _) = get(&app, "/api/plan", false).await;
        (status, start.elapsed())
    };
    let ((slow_status, slow_at), (fast_status, fast_at)) = tokio::join!(slow, fast);
    assert_eq!(
        (slow_status, fast_status),
        (StatusCode::SERVICE_UNAVAILABLE, StatusCode::FORBIDDEN)
    );
    assert!(
        slow_at >= std::time::Duration::from_millis(400),
        "{slow_at:?}"
    );
    assert!(
        fast_at < std::time::Duration::from_millis(200),
        "{fast_at:?}"
    );
}

#[test]
fn the_query_is_split_and_decoded_like_parse_qsl() {
    let q = Query::parse("a=1&b=2&a=3&&c&d=&=e&f=%41%2b+x&%67=%zz&h=%");
    let want = [
        ("a", "1"),
        ("b", "2"),
        ("a", "3"),
        ("c", ""),
        ("d", ""),
        ("", "e"),
        ("f", "A+ x"),
        ("g", "%zz"),
        ("h", "%"),
    ];
    let got: Vec<(&str, &str)> = q.0.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    assert_eq!(got, want);
    assert_eq!(q.get("a"), Some("3"), "the last value wins");
    assert_eq!(q.get("missing"), None);
    assert_eq!(Query::parse("").0.len(), 0);
    assert_eq!(Query::parse("since=%ff").get("since"), Some("\u{fffd}"));
    // `;` is not a separator (Python 3.10+)
    assert_eq!(Query::parse("a=1;b=2").get("a"), Some("1;b=2"));
}

#[test]
fn the_scope_has_a_value_only_when_it_is_not_empty() {
    for (query, workspace, account) in [
        ("", None, None),
        ("workspace=&account=", None, None),
        ("workspace&account", None, None),
        ("workspace=a", Some("a"), None),
        ("account=%20", None, Some(" ")),
        ("workspace=a&workspace=", None, None), // the last value is the one Python reads
        ("workspace=&workspace=a", Some("a"), None),
        (
            "account=Claude+work&workspace=acme",
            Some("acme"),
            Some("Claude work"),
        ),
    ] {
        let q = Query::parse(query);
        let scope = q.scope();
        assert_eq!(
            (scope.workspace, scope.account),
            (workspace, account),
            "{query:?}"
        );
    }
}

#[test]
fn store_and_core_failures_map_to_fixed_texts_without_a_path_or_row_text() {
    let secret = "/home/someone/.easy-personal/store.sqlite SELECT secret";
    for (error, status, text) in [
        (
            StoreError::NoStore,
            503,
            "no store yet: nothing has been ingested into the data folder",
        ),
        (StoreError::Busy, 503, UNREADABLE),
        (StoreError::NotAFile, 503, UNREADABLE),
        (StoreError::Unreadable(secret.into()), 503, UNREADABLE),
        (
            StoreError::NoHome,
            503,
            "cannot find the data folder: set EASY_PERSONAL_HOME or HOME",
        ),
        (
            StoreError::Newer {
                found: 12,
                known: 11,
            },
            503,
            "the store is at version 12, newer than the 11 this build knows; update easy-personal-rs (nothing was changed)",
        ),
    ] {
        assert_eq!(
            store_failure(error),
            (StatusCode::from_u16(status).unwrap(), text.to_string())
        );
    }
    let invalid =
        metrics::MetricsError::Invalid("by must be one of day, model, project, tool".into());
    assert_eq!(
        metrics_failure(invalid),
        (
            StatusCode::BAD_REQUEST,
            "by must be one of day, model, project, tool".to_string()
        )
    );
    let store = metrics::MetricsError::Store(StoreError::Unreadable(secret.into()));
    assert_eq!(
        metrics_failure(store),
        (StatusCode::SERVICE_UNAVAILABLE, UNREADABLE.to_string())
    );
    let rules = rules::RulesError::Parse {
        line: 3,
        reason: "bad line",
    };
    assert_eq!(
        rules_failure(rules),
        (StatusCode::INTERNAL_SERVER_ERROR, INTERNAL.to_string())
    );
    assert_eq!(
        rules_failure(rules::RulesError::Time),
        (StatusCode::INTERNAL_SERVER_ERROR, INTERNAL.to_string())
    );
}

// ---- T019: `workspace` and `account` --------------------------------------------------------------------------
// The 12 scoped warnings and plan goldens of the rich manifest run here under the frozen clock (the binary has no
// clock knob); the 19 scoped usage ones run through the spawned binary in `tests/server.rs` under `TZ=UTC`.
// Nothing in this section reads an offset-less bound or groups by day, so the zone of the test process does not matter.

const RICH: &str = "store-rich/store-v11.sqlite";

/// Percent-encodes everything but RFC 3986 unreserved characters (a space becomes `%20`).
fn urlencode(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// The rich manifest's HTTP entries of one slice (`api__<slice>__*`) whose parameters name a `workspace` or an
/// `account`: `(request path, status, golden)`.
fn scoped_entries(slice: &str) -> Vec<(String, u16, Value)> {
    let manifest = json_file("golden-rich/manifest.json");
    manifest["entries"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| {
            e["file"]
                .as_str()
                .unwrap()
                .starts_with(&format!("api__{slice}__"))
                && ["workspace", "account"]
                    .iter()
                    .any(|k| e["params"].get(k).is_some())
        })
        .map(|e| {
            let query: Vec<String> = e["params"]
                .as_object()
                .unwrap()
                .iter()
                .map(|(k, v)| format!("{}={}", urlencode(k), urlencode(v.as_str().unwrap())))
                .collect();
            let path = format!("{}?{}", e["route"].as_str().unwrap(), query.join("&"));
            let golden = json_file(&format!("golden-rich/{}", e["file"].as_str().unwrap()));
            (path, e["status"].as_u64().unwrap() as u16, golden)
        })
        .collect()
}

/// The scoped warnings and plan entries that differ from their goldens: `(compared, differing paths)`.
async fn compare_scoped_rules(app: &Router) -> (usize, Vec<String>) {
    let (mut compared, mut wrong) = (0, Vec::new());
    for slice in ["warnings", "plan"] {
        for (path, status, golden) in scoped_entries(slice) {
            compared += 1;
            let (got_status, body) = get(app, &path, true).await;
            if got_status.as_u16() != status || body != golden {
                wrong.push(format!("{path}: {got_status} {body}"));
            }
        }
    }
    (compared, wrong)
}

#[tokio::test]
async fn scoped_warnings_and_plan_equal_the_goldens_under_the_frozen_clock() {
    // 6 warnings + 6 plan entries, counted from the manifest; two of them are the 400 for an unknown scope
    assert_eq!(scoped_entries("warnings").len(), 6);
    assert_eq!(scoped_entries("plan").len(), 6);
    let errors = scoped_entries("warnings")
        .into_iter()
        .chain(scoped_entries("plan"))
        .filter(|(_, status, _)| *status == 400)
        .count();
    assert_eq!(errors, 2);
    let store = TempStore::new(RICH);
    let (compared, wrong) = compare_scoped_rules(&app(store.path(), FROZEN_NOW)).await;
    assert_eq!(compared, 12);
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[tokio::test]
async fn moving_one_event_to_the_other_account_breaks_the_scoped_comparison() {
    // every event of account 2 moves to account 1: the account entries of warnings and plan differ
    let store = TempStore::new(RICH);
    let changed = rusqlite::Connection::open(store.path())
        .unwrap()
        .execute(
            "UPDATE events SET agent_account_id = 1 WHERE agent_account_id = 2",
            [],
        )
        .unwrap();
    assert!(changed > 0);
    let (_, wrong) = compare_scoped_rules(&app(store.path(), FROZEN_NOW)).await;
    assert!(
        wrong.iter().any(|w| w.contains("Claude%20work")),
        "{wrong:#?}"
    );
}

#[tokio::test]
async fn an_unknown_workspace_or_account_is_400_with_pythons_text_on_all_four_routes() {
    let store = TempStore::new(RICH);
    let app = app(store.path(), FROZEN_NOW);
    let secret = "%2Fhome%2Fsomeone%2Fsecret-folder";
    let account = "unknown account; valid labels: Claude default, Claude work";
    for route in [
        "/api/usage/summary?",
        "/api/usage/breakdown?by=model&",
        "/api/warnings?",
        "/api/plan?",
    ] {
        for (query, text) in [
            ("workspace=nope".to_string(), "unknown workspace"),
            ("account=nope".to_string(), account),
            // the workspace is checked before the account
            (
                "workspace=nope&account=nope".to_string(),
                "unknown workspace",
            ),
            // a value that is a path or a SQL fragment is never echoed
            (format!("workspace={secret}"), "unknown workspace"),
            (format!("account={secret}%27%3B--"), account),
        ] {
            let (status, body) = get(&app, &format!("{route}{query}"), true).await;
            assert_eq!(status, 400, "{route}{query}: {body}");
            assert_eq!(body, json!({ "error": text }), "{route}{query}");
        }
    }
}

#[tokio::test]
async fn an_invalid_by_or_period_is_reported_before_an_unknown_scope() {
    let store = TempStore::new(RICH);
    let app = app(store.path(), FROZEN_NOW);
    let (status, body) = get(&app, "/api/usage/breakdown?by=bad&workspace=nope", true).await;
    assert_eq!(status, 400);
    assert_eq!(
        body,
        json!({"error": "by must be one of day, model, project, tool"})
    );
    // a missing `by` is invalid too, whatever the scope
    let (status, body) = get(&app, "/api/usage/breakdown?workspace=nope", true).await;
    assert_eq!(status, 400);
    assert_eq!(
        body,
        json!({"error": "by must be one of day, model, project, tool"})
    );
    // Python reads the bounds first: a bad `since` wins over an unknown workspace (checked against Python)
    for path in [
        "/api/usage/summary?since=garbage&workspace=nope",
        "/api/usage/breakdown?by=model&since=garbage&workspace=nope",
    ] {
        let (status, body) = get(&app, path, true).await;
        assert_eq!(status, 400, "{path}");
        assert_eq!(
            body,
            json!({"error": "Invalid isoformat string: 'garbage'"}),
            "{path}"
        );
    }
}

#[tokio::test]
async fn an_empty_workspace_or_account_is_no_filter() {
    let store = TempStore::new(RICH);
    let app = app(store.path(), FROZEN_NOW);
    for (route, golden) in [
        ("/api/usage/summary?", "api__usage_summary__all.json"),
        (
            "/api/usage/breakdown?by=model&",
            "api__usage_breakdown__model.json",
        ),
        ("/api/warnings?", "api__warnings__all.json"),
        ("/api/plan?", "api__plan__all.json"),
    ] {
        for filter in [
            "workspace=&account=",
            "workspace&account",
            // the last value of a repeated key is the one that counts
            "workspace=nope&workspace=&account=nope&account=",
        ] {
            let (status, body) = get(&app, &format!("{route}{filter}"), true).await;
            assert_eq!(status, 200, "{route}{filter}: {body}");
            assert_eq!(
                body,
                json_file(&format!("golden-rich/{golden}")),
                "{route}{filter}"
            );
        }
    }
}

#[tokio::test]
async fn the_two_keys_follow_the_query_rules() {
    let store = TempStore::new(RICH);
    let app = app(store.path(), FROZEN_NOW);
    let work = json_file("golden-rich/api__usage_summary__account_work.json");
    let acme = json_file("golden-rich/api__usage_summary__workspace_acme.json");
    let both = json_file("golden-rich/api__usage_summary__workspace_acme_account_work.json");
    for (query, golden) in [
        // percent-encoded spaces around the label are stripped by the core
        ("account=%20Claude%20work%20", &work),
        // `+` is a space; the label compares case-insensitively
        ("account=claude+WORK", &work),
        ("account=Claude+work", &work),
        // the id works too
        ("account=2", &work),
        // the last value of a repeated key wins, in either order
        ("workspace=nope&workspace=acme", &acme),
        ("account=nope&workspace=acme&account=Claude+work", &both),
        // a key is percent-decoded
        ("work%73pace=acme", &acme),
        ("workspace=acme&%61ccount=Claude%20work", &both),
    ] {
        let (status, body) = get(&app, &format!("/api/usage/summary?{query}"), true).await;
        assert_eq!(status, 200, "{query}: {body}");
        assert_eq!(&body, golden, "{query}");
    }
    // `%2B` is a literal plus, not a space: `claude+work` is no label
    let (status, body) = get(&app, "/api/usage/summary?account=claude%2Bwork", true).await;
    assert_eq!(status, 400);
    assert_eq!(
        body,
        json!({"error": "unknown account; valid labels: Claude default, Claude work"})
    );
}

#[tokio::test]
async fn an_unknown_scope_is_refused_even_when_the_store_has_too_little_history() {
    // the default fixture holds one day of events, so every rule abstains; the scope is still resolved first
    let store = TempStore::new("store-v11.sqlite");
    let app = app(store.path(), FROZEN_NOW);
    for route in ["/api/warnings", "/api/plan"] {
        let (status, body) = get(&app, &format!("{route}?workspace=nope"), true).await;
        assert_eq!(status, 400, "{route}");
        assert_eq!(body, json!({"error": "unknown workspace"}), "{route}");
    }
}

#[test]
fn a_scoped_rules_error_maps_to_400_for_a_scope_and_to_the_store_texts_otherwise() {
    let secret = "/home/someone/.easy-personal/store.sqlite SELECT secret";
    assert_eq!(
        scoped_rules_failure(rules::ScopedRulesError::UnknownScope(
            "unknown workspace".into()
        )),
        (StatusCode::BAD_REQUEST, "unknown workspace".to_string())
    );
    assert_eq!(
        scoped_rules_failure(rules::ScopedRulesError::Rules(RulesError::Store(
            StoreError::Unreadable(secret.into())
        ))),
        (StatusCode::SERVICE_UNAVAILABLE, UNREADABLE.to_string())
    );
    assert_eq!(
        scoped_rules_failure(rules::ScopedRulesError::Rules(RulesError::Store(
            StoreError::NoStore
        ))),
        (
            StatusCode::SERVICE_UNAVAILABLE,
            "no store yet: nothing has been ingested into the data folder".to_string()
        )
    );
    assert_eq!(
        scoped_rules_failure(rules::ScopedRulesError::Rules(RulesError::Time)),
        (StatusCode::INTERNAL_SERVER_ERROR, INTERNAL.to_string())
    );
}

#[tokio::test]
async fn a_store_problem_while_the_scope_is_resolved_is_the_fixed_503_on_all_four_routes() {
    // no `workspaces` table: looking the scope up fails, which is a store problem, not an unknown workspace
    let store = TempStore::new(RICH);
    rusqlite::Connection::open(store.path())
        .unwrap()
        .execute_batch("DROP TABLE workspace_repos; DROP TABLE workspaces;")
        .unwrap();
    let app = app(store.path(), FROZEN_NOW);
    for route in [
        "/api/usage/summary?",
        "/api/usage/breakdown?by=model&",
        "/api/warnings?",
        "/api/plan?",
    ] {
        let (status, body) = get(&app, &format!("{route}workspace=acme"), true).await;
        assert_eq!(status, 503, "{route}");
        assert_eq!(body, json!({ "error": UNREADABLE }), "{route}");
        // the same store without a scope is still served
        let (status, _) = get(&app, route.trim_end_matches(['?', '&']), true).await;
        assert_eq!(status, 200, "{route}");
    }
}

#[tokio::test]
async fn the_session_routes_map_scope_and_store_problems_like_the_other_routes() {
    let store = TempStore::new(RICH);
    let app = app(store.path(), FROZEN_NOW);
    for route in ["/api/usage/sessions", "/api/usage/outliers"] {
        // a bad period first (Python reads the bounds before the scope), then an unknown scope
        let (status, body) = get(&app, &format!("{route}?since=bad&workspace=nope"), true).await;
        assert_eq!(status, 400, "{route}");
        assert_eq!(
            body,
            json!({"error": "Invalid isoformat string: 'bad'"}),
            "{route}"
        );
        let (status, body) = get(&app, &format!("{route}?workspace=nope"), true).await;
        assert_eq!(status, 400, "{route}");
        assert_eq!(body, json!({"error": "unknown workspace"}), "{route}");
        // no token: refused before the store is read
        let (status, body) = get(&app, route, false).await;
        assert_eq!(status, 403, "{route}");
        assert_eq!(body, json!({"error": "forbidden"}), "{route}");
    }
    // no `workspaces` table: resolving the scope fails, which is a store problem, not an unknown workspace
    rusqlite::Connection::open(store.path())
        .unwrap()
        .execute_batch("DROP TABLE workspace_repos; DROP TABLE workspaces;")
        .unwrap();
    for route in ["/api/usage/sessions", "/api/usage/outliers"] {
        let (status, body) = get(&app, &format!("{route}?workspace=acme"), true).await;
        assert_eq!(status, 503, "{route}");
        assert_eq!(body, json!({ "error": UNREADABLE }), "{route}");
        let (status, _) = get(&app, route, true).await;
        assert_eq!(status, 200, "{route}");
    }
}

// ---- T022: `/api/workspaces` and `/api/workspaces/unassigned` ----

#[tokio::test]
async fn the_workspace_routes_answer_the_core_for_both_stores_and_ignore_the_query() {
    // The goldens are compared over the binary (`tests/workspaces.rs`); here the router in-process answers the two
    // default-store goldens exactly (no `<WORK>` token there) and a query string changes nothing.
    let store = TempStore::new("store-v11.sqlite");
    let app = app(store.path(), FROZEN_NOW);
    for (route, file) in [
        ("/api/workspaces", "api__workspaces__all.json"),
        (
            "/api/workspaces/unassigned",
            "api__workspaces_unassigned__all.json",
        ),
    ] {
        let want = json_file(&format!("golden/{file}"));
        for query in ["", "?workspace=nope", "?account=1&since=garbage&by=x"] {
            let (status, body) = get(&app, &format!("{route}{query}"), true).await;
            assert_eq!(status, 200, "{route}{query}: {body}");
            assert_eq!(body, want, "{route}{query}");
        }
    }
}

#[tokio::test]
async fn the_workspace_routes_are_guarded_and_map_store_failures_to_fixed_texts() {
    let calls = Arc::new(AtomicUsize::new(0));
    let counted = calls.clone();
    let app = router(
        TOKEN.into(),
        PORT,
        Api::new(
            move || {
                counted.fetch_add(1, Ordering::SeqCst);
                Err(StoreError::NoStore)
            },
            || FROZEN_NOW,
        ),
    );
    for route in ["/api/workspaces", "/api/workspaces/unassigned"] {
        let (status, body) = get(&app, route, false).await;
        assert_eq!(
            (status, body),
            (StatusCode::FORBIDDEN, json!({"error": "forbidden"})),
            "{route}"
        );
    }
    assert_eq!(calls.load(Ordering::SeqCst), 0, "no token, no store lookup");
    for route in ["/api/workspaces", "/api/workspaces/unassigned"] {
        let (status, body) = get(&app, route, true).await;
        assert_eq!(status, 503, "{route}");
        assert_eq!(
            body,
            json!({"error": "no store yet: nothing has been ingested into the data folder"})
        );
    }
}

// ---- GET /api/store/health (T059): the cache, the single flight and HEAD, where a check can be counted ---------------------

fn health_runs(api: &Api) -> usize {
    api.health.runs.load(Ordering::SeqCst)
}

/// A store whose path the test can change between requests.
fn health_app(path: PathBuf) -> (Router, Api, Arc<std::sync::Mutex<PathBuf>>) {
    let current = Arc::new(std::sync::Mutex::new(path));
    let seen = current.clone();
    let api = Api::new(move || Ok(seen.lock().unwrap().clone()), || FROZEN_NOW);
    (router(TOKEN.into(), PORT, api.clone()), api, current)
}

async fn method(app: &Router, method: &str, path: &str) -> (StatusCode, usize) {
    let request = Request::builder()
        .method(method)
        .uri(path)
        .header("host", format!("127.0.0.1:{PORT}"))
        .header("x-dashboard-token", TOKEN)
        .body(Body::empty())
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    (
        status,
        response
            .into_body()
            .collect()
            .await
            .unwrap()
            .to_bytes()
            .len(),
    )
}

#[tokio::test(flavor = "multi_thread")]
async fn concurrent_health_requests_share_one_check_and_wait_for_it() {
    let store = TempStore::new("store-v11.sqlite");
    let (app, api, _) = health_app(store.path());
    let tasks: Vec<_> = (0..12)
        .map(|_| {
            let app = app.clone();
            tokio::spawn(async move { get(&app, "/api/store/health", true).await })
        })
        .collect();
    let mut answers = Vec::new();
    for task in tasks {
        answers.push(task.await.unwrap());
    }
    assert_eq!(health_runs(&api), 1, "twelve requests, one check");
    assert!(
        answers
            .iter()
            .all(|a| a.0 == StatusCode::OK && a.1 == answers[0].1)
    );
    assert_eq!(answers[0].1["healthy"], true);
}

#[tokio::test]
async fn a_health_answer_is_reused_for_five_seconds_then_checked_again() {
    let store = TempStore::new("store-v11.sqlite");
    let (app, api, _) = health_app(store.path());
    assert_eq!(HEALTH_CACHE, Duration::from_secs(5));
    get(&app, "/api/store/health", true).await;
    get(&app, "/api/store/health", true).await;
    assert_eq!(health_runs(&api), 1);
    // a store whose time-to-live is over is checked again
    let api = Api::new(
        {
            let p = store.path();
            move || Ok(p.clone())
        },
        || FROZEN_NOW,
    )
    .with_health_ttl(Duration::ZERO);
    let app = router(TOKEN.into(), PORT, api.clone());
    get(&app, "/api/store/health", true).await;
    get(&app, "/api/store/health", true).await;
    assert_eq!(health_runs(&api), 2);
}

#[tokio::test]
async fn the_health_cache_is_kept_per_store() {
    let (one, two) = (
        TempStore::new("store-v11.sqlite"),
        TempStore::new("store-rich/store-v11.sqlite"),
    );
    let (app, api, current) = health_app(one.path());
    let (_, first) = get(&app, "/api/store/health", true).await;
    *current.lock().unwrap() = two.path();
    let (_, second) = get(&app, "/api/store/health", true).await;
    assert_eq!(health_runs(&api), 2, "another store is another check");
    assert_ne!(first["tables"], second["tables"]);
    *current.lock().unwrap() = one.path();
    assert_eq!(get(&app, "/api/store/health", true).await.1, first);
    assert_eq!(
        health_runs(&api),
        2,
        "the first store's answer is still cached"
    );
}

#[tokio::test]
async fn head_runs_no_check_and_the_guard_still_applies() {
    let store = TempStore::new("store-v11.sqlite");
    let (app, api, _) = health_app(store.path());
    assert_eq!(
        method(&app, "HEAD", "/api/store/health").await,
        (StatusCode::OK, 0)
    );
    assert_eq!(health_runs(&api), 0);
    for verb in ["POST", "PUT", "PATCH", "DELETE"] {
        assert_eq!(
            method(&app, verb, "/api/store/health").await.0,
            StatusCode::METHOD_NOT_ALLOWED,
            "{verb}"
        );
    }
    assert_eq!(health_runs(&api), 0);
}

#[tokio::test]
async fn a_missing_data_folder_is_the_503_every_route_gives() {
    let app = router(
        TOKEN.into(),
        PORT,
        Api::new(|| Err(StoreError::NoHome), || FROZEN_NOW),
    );
    let (status, body) = get(&app, "/api/store/health", true).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(
        body,
        json!({"error": "cannot find the data folder: set EASY_PERSONAL_HOME or HOME"})
    );
}

#[tokio::test]
async fn the_route_never_runs_the_full_check_and_keeps_the_default_budget() {
    // `--full` is for the command line only: it has no time limit, and a request must not be able to start it
    let store = TempStore::new("store-v11.sqlite");
    let (app, api, _) = health_app(store.path());
    get(&app, "/api/store/health", true).await;
    let used = api.health.used.lock().unwrap().clone();
    assert_eq!(used.len(), 1);
    assert!(!used[0].full, "the route ran the full check");
    assert_eq!(used[0].budget, easy_personal_core::store_health::BUDGET);
    assert_eq!(
        used[0].full_check_max_bytes,
        easy_personal_core::store_health::FULL_CHECK_MAX_BYTES
    );
}

// ---- T075: `/api/effectiveness` ----

#[tokio::test]
async fn the_effectiveness_route_answers_the_core_and_maps_its_errors() {
    let store = TempStore::new(RICH);
    let before = std::fs::read(store.path()).unwrap();
    let app = app(store.path(), FROZEN_NOW);
    let conn = store::open_read_only(&store.path()).unwrap();
    for (query, since, scope) in [
        ("", None, Scope::default()),
        (
            "?since=2026-01-13T00%3A00%3A00Z&workspace=acme",
            Some("2026-01-13T00:00:00Z"),
            Scope {
                workspace: Some("acme"),
                account: None,
            },
        ),
    ] {
        let (status, body) = get(&app, &format!("/api/effectiveness{query}"), true).await;
        assert_eq!(status, 200, "{query}: {body}");
        let want =
            easy_personal_core::effectiveness::effectiveness(&conn, since, None, scope).unwrap();
        assert_eq!(body, want, "{query}");
    }
    for (query, text) in [
        (
            "?since=bad&workspace=nope",
            "Invalid isoformat string: 'bad'",
        ),
        ("?workspace=nope", "unknown workspace"),
    ] {
        let (status, body) = get(&app, &format!("/api/effectiveness{query}"), true).await;
        assert_eq!(status, 400, "{query}");
        assert_eq!(body, json!({ "error": text }), "{query}");
    }
    let (status, body) = get(&app, "/api/effectiveness", false).await;
    assert_eq!(status, 403);
    assert_eq!(body, json!({"error": "forbidden"}));
    drop(conn);
    assert_eq!(
        std::fs::read(store.path()).unwrap(),
        before,
        "the route wrote to the store"
    );
}

// ---- T072: GET /api/machine ----

fn machine_sample(t: i64, cpu: Option<f64>) -> easy_personal_core::machine::Sample {
    easy_personal_core::machine::Sample {
        t,
        cpu_pct: cpu,
        ram_used: Some(1),
        ram_total: Some(2),
        disk_used: None,
        disk_total: None,
        load1: Some(0.5),
        battery_pct: None,
        charging: None,
        claude_procs: Some(3),
    }
}

fn machine_app(history: Option<crate::api::MachineHistory>) -> (Router, Arc<AtomicUsize>) {
    // a store lookup that counts its calls: the machine route must never ask for the store
    let calls = Arc::new(AtomicUsize::new(0));
    let seen = Arc::clone(&calls);
    let api = Api::new(
        move || {
            seen.fetch_add(1, Ordering::SeqCst);
            Err(StoreError::NoHome)
        },
        || 0,
    )
    .with_machine(history);
    (router(TOKEN.into(), PORT, api), calls)
}

#[tokio::test]
async fn machine_gives_latest_the_samples_and_the_interval_and_reads_no_store() {
    let mut ring = easy_personal_core::machine::Ring::new(easy_personal_core::machine::CAPACITY);
    ring.push(machine_sample(100, None));
    ring.push(machine_sample(160, Some(12.5)));
    let (app, calls) = machine_app(Some(Arc::new(Mutex::new(ring))));
    let (status, body) = get(&app, "/api/machine", true).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["interval_s"], 60);
    assert_eq!(body["samples"].as_array().unwrap().len(), 2);
    assert_eq!(body["samples"][0]["t"], 100);
    assert!(
        body["samples"][0]["cpu_pct"].is_null(),
        "no data is null, not 0"
    );
    assert_eq!(body["latest"], body["samples"][1]);
    assert_eq!(body["latest"]["cpu_pct"], 12.5);
    assert_eq!(body["latest"]["claude_procs"], 3);
    assert_eq!(body["latest"].as_object().unwrap().len(), 10);
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn machine_with_no_sampler_or_no_sample_yet_is_empty_not_an_error() {
    let (app, _) = machine_app(None);
    let (status, body) = get(&app, "/api/machine", true).await;
    assert_eq!(status, 200);
    assert_eq!(
        body,
        json!({"latest": null, "samples": [], "interval_s": 60})
    );
}

#[tokio::test]
async fn machine_is_guarded_and_read_only() {
    let (app, _) = machine_app(None);
    let (status, body) = get(&app, "/api/machine", false).await;
    assert_eq!(status, 403);
    assert_eq!(body, json!({"error": "forbidden"}));
    for method in ["POST", "PUT", "PATCH", "DELETE"] {
        let request = Request::builder()
            .method(method)
            .uri("/api/machine")
            .header("host", format!("127.0.0.1:{PORT}"))
            .header("x-dashboard-token", TOKEN)
            .body(Body::empty())
            .unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), 405, "{method}");
    }
}

// ---- GET /api/limits/history (T073) ----------------------------------------------------------------------------------

#[tokio::test]
async fn limits_history_is_guarded_read_only_and_has_the_shape() {
    let store = TempStore::new("store-v11.sqlite");
    let folder = store.dir.join("claude-a");
    std::fs::create_dir_all(&folder).unwrap();
    let reset = FROZEN_NOW / 1_000_000 + 3600;
    std::fs::write(
        folder.join("easy-personal-limits.json"),
        format!(
            r#"{{"five_hour":{{"used_percentage":33.0,"resets_at":{reset}}},"seven_day":{{"used_percentage":7.0,"resets_at":{reset}}}}}"#
        ),
    )
    .unwrap();
    rusqlite::Connection::open(store.path())
        .unwrap()
        .execute(
            "INSERT INTO agent_accounts (provider, folder, label, status) VALUES ('claude', ?1, 'A', 'confirmed')",
            [folder.to_string_lossy()],
        )
        .unwrap();
    let before = std::fs::read(store.path()).unwrap();
    let path = store.path();
    // no sampler: an empty history, still guarded
    let (app, _, _) = health_app(path.clone());
    assert_eq!(
        get(&app, "/api/limits/history", false).await.0,
        StatusCode::FORBIDDEN
    );
    let (status, empty) = get(&app, "/api/limits/history", true).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(empty, json!({ "accounts": [], "interval_s": 60 }));

    // a sampler takes its first round at once
    let sampler = crate::sampler::limits_with(
        move || Ok(path.clone()),
        || FROZEN_NOW,
        Duration::from_secs(3600),
    )
    .unwrap();
    let api =
        Api::new(|| Err(StoreError::NoHome), || FROZEN_NOW).with_limits(Some(sampler.history()));
    let app = router(TOKEN.into(), PORT, api);
    let (_, body) = get(&app, "/api/limits/history", true).await;
    assert_eq!(body["interval_s"], 60);
    let account = body["accounts"].as_array().unwrap().last().unwrap();
    assert_eq!(account["label"], "A");
    assert_eq!(
        account["samples"],
        json!([{ "t": FROZEN_NOW / 1_000_000, "five_h_pct": 33.0, "seven_d_pct": 7.0 }])
    );

    for verb in ["POST", "PUT", "PATCH", "DELETE"] {
        assert_eq!(
            method(&app, verb, "/api/limits/history").await.0,
            StatusCode::METHOD_NOT_ALLOWED,
            "{verb}"
        );
    }
    assert_eq!(
        std::fs::read(store.path()).unwrap(),
        before,
        "the store is untouched"
    );
    assert_eq!(
        std::fs::read_dir(&folder).unwrap().count(),
        1,
        "the account folder is untouched"
    );
}

#[test]
fn the_limits_sampler_ticks_on_its_own_thread_and_stop_joins_it_quickly() {
    let store = TempStore::new("store-v11.sqlite");
    let path = store.path();
    let sampler = crate::sampler::limits_with(
        move || Ok(path.clone()),
        || FROZEN_NOW,
        Duration::from_millis(10),
    )
    .unwrap();
    let history = sampler.history();
    let end = Instant::now() + Duration::from_secs(10);
    while history.lock().unwrap().len() < 3 {
        assert!(Instant::now() < end, "the limits sampler did not tick");
        std::thread::sleep(Duration::from_millis(5));
    }
    let began = Instant::now();
    sampler.stop();
    assert!(
        began.elapsed() < Duration::from_secs(1),
        "{:?}",
        began.elapsed()
    );
}

// ---- T074: GET /api/alerts, POST /api/alerts/pause ----

fn alerts_app() -> (Router, Arc<crate::alerts::Shared>, Arc<AtomicUsize>) {
    let shared = Arc::<crate::alerts::Shared>::default();
    // a store lookup that counts its calls: the alert routes must never ask for the store
    let calls = Arc::new(AtomicUsize::new(0));
    let seen = Arc::clone(&calls);
    let api = Api::new(
        move || {
            seen.fetch_add(1, Ordering::SeqCst);
            Err(StoreError::NoHome)
        },
        || 0,
    )
    .with_alerts(Arc::clone(&shared));
    (router(TOKEN.into(), PORT, api), shared, calls)
}

async fn pause_call(
    app: &Router,
    token: bool,
    content_type: Option<&str>,
    body: &str,
) -> (StatusCode, Value) {
    let mut request = Request::builder()
        .method("POST")
        .uri("/api/alerts/pause")
        .header("host", format!("127.0.0.1:{PORT}"));
    if token {
        request = request.header("x-dashboard-token", TOKEN);
    }
    if let Some(content_type) = content_type {
        request = request.header("content-type", content_type);
    }
    let response = app
        .clone()
        .oneshot(request.body(Body::from(body.to_string())).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

#[tokio::test]
async fn alerts_with_no_engine_is_empty_not_paused_guarded_and_reads_no_store() {
    let (app, _, calls) = alerts_app();
    assert_eq!(get(&app, "/api/alerts", false).await.0, 403);
    let (status, body) = get(&app, "/api/alerts", true).await;
    assert_eq!(status, 200);
    assert_eq!(body, json!({"alerts": [], "paused": false}));
    for verb in ["POST", "PUT", "PATCH", "DELETE"] {
        assert_eq!(method(&app, verb, "/api/alerts").await.0, 405, "{verb}");
    }
    for verb in ["GET", "PUT", "PATCH", "DELETE"] {
        assert_eq!(
            method(&app, verb, "/api/alerts/pause").await.0,
            405,
            "{verb}"
        );
    }
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn pause_is_guarded_like_a_write_and_sets_the_flag_in_memory_only() {
    let (app, shared, calls) = alerts_app();
    let json = Some("application/json");
    assert_eq!(
        pause_call(&app, false, json, r#"{"paused":true}"#).await.0,
        403
    );
    assert!(!shared.paused(), "a refused call changes nothing");
    assert_eq!(
        pause_call(&app, true, None, r#"{"paused":true}"#).await.0,
        415
    );
    assert_eq!(
        pause_call(&app, true, Some("text/plain"), r#"{"paused":true}"#)
            .await
            .0,
        415
    );
    for bad in [
        "",
        "nope",
        "[]",
        "{}",
        r#"{"paused":"yes"}"#,
        r#"{"paused":1}"#,
        r#"{"paused":true,"x":1}"#,
    ] {
        let (status, body) = pause_call(&app, true, json, bad).await;
        assert_eq!(status, 400, "{bad}");
        assert!(body["error"].is_string());
    }
    assert!(!shared.paused());
    let (status, body) = pause_call(&app, true, json, r#"{"paused":true}"#).await;
    assert_eq!((status, body), (StatusCode::OK, json!({"paused": true})));
    assert!(shared.paused());
    assert_eq!(get(&app, "/api/alerts", true).await.1["paused"], true);
    let (status, body) = pause_call(
        &app,
        true,
        Some("application/json; charset=utf-8"),
        r#"{"paused":false}"#,
    )
    .await;
    assert_eq!((status, body), (StatusCode::OK, json!({"paused": false})));
    assert!(!shared.paused());
    assert_eq!(calls.load(Ordering::SeqCst), 0, "no store is opened");
}

/// T074 AC 4: through the route, a paused engine calls no notifier, and `GET /api/alerts` still lists the alert.
#[tokio::test]
async fn paused_through_the_route_stops_the_popup_but_the_list_still_has_the_alert() {
    use crate::alerts::{Engine, Notifier};
    struct Count(Arc<AtomicUsize>);
    impl Notifier for Count {
        fn notify(&mut self, _: &str, _: &str, _: Option<&str>) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }
    let (app, shared, _) = alerts_app();
    let popups = Arc::new(AtomicUsize::new(0));
    let mut engine = Engine::new(Arc::clone(&shared), Box::new(Count(Arc::clone(&popups))));
    let mut hot = machine_sample(1, None);
    hot.disk_used = Some(95);
    hot.disk_total = Some(100);
    pause_call(&app, true, Some("application/json"), r#"{"paused":true}"#).await;
    engine.tick(1_800_000_000, Instant::now(), None, Some(&hot), None);
    assert_eq!(popups.load(Ordering::SeqCst), 0, "paused: no popup");
    let (_, body) = get(&app, "/api/alerts", true).await;
    assert_eq!(body["paused"], true);
    assert_eq!(body["alerts"].as_array().unwrap().len(), 1);
    assert_eq!(body["alerts"][0]["kind"], "disk");
    assert_eq!(body["alerts"][0]["text"], "Disk 95 % used");
    assert_eq!(body["alerts"][0]["t"], 1_800_000_000);
    assert!(body["alerts"][0]["account"].is_null() && body["alerts"][0]["session"].is_null());
}

// ---- GET /api/kit/workflow (T108, FR-117) -----------------------------------------------------------------------------

/// T108 AC 1: the two built-in flows, guarded like the other `/api/kit*` routes, read-only, and no store is opened.
#[tokio::test]
async fn kit_workflow_is_the_built_in_flows_guarded_read_only_and_reads_no_store() {
    let calls = Arc::new(AtomicUsize::new(0));
    let counted = calls.clone();
    let app = router(
        TOKEN.into(),
        PORT,
        Api::new(
            move || {
                counted.fetch_add(1, Ordering::SeqCst);
                Err(StoreError::NoStore)
            },
            || FROZEN_NOW,
        ),
    );
    let (status, body) = get(&app, "/api/kit/workflow", false).await;
    assert_eq!(status, 403);
    assert_eq!(body, json!({"error": "forbidden"}));

    let (status, body) = get(&app, "/api/kit/workflow", true).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        body.as_object().unwrap().keys().collect::<Vec<_>>(),
        ["flows", "projects"]
    );
    assert_eq!(body["projects"], json!({}));
    let flows = body["flows"].as_array().unwrap();
    let ids: Vec<_> = flows.iter().map(|f| f["id"].as_str().unwrap()).collect();
    assert_eq!(ids, ["easy-kit", "plain"]);
    for flow in flows {
        assert_eq!(
            flow.as_object().unwrap().keys().collect::<Vec<_>>(),
            ["gates", "id", "name", "steps"]
        );
        for step in flow["steps"].as_array().unwrap() {
            assert_eq!(
                step.as_object().unwrap().keys().collect::<Vec<_>>(),
                ["agents", "id", "name", "parts", "signals"]
            );
            assert_eq!(
                step["signals"]
                    .as_object()
                    .unwrap()
                    .keys()
                    .collect::<Vec<_>>(),
                ["agents", "commands", "skills", "stages", "tools"]
            );
        }
    }
    let kit = &flows[0];
    let steps = kit["steps"].as_array().unwrap();
    let step_ids: Vec<_> = steps.iter().map(|s| s["id"].as_str().unwrap()).collect();
    assert_eq!(step_ids, ["0", "1", "2", "3", "4", "5"]);
    assert_eq!(steps[0]["name"], "Stage 0 · Define");
    assert_eq!(
        steps[0]["parts"],
        json!(["Requirements", "Grilling", "Direction"])
    );
    assert_eq!(steps[0]["signals"]["stages"], json!(["0.5"]));
    assert_eq!(
        steps[0]["signals"]["skills"],
        json!(["brainstorming", "ideate"])
    );
    assert_eq!(
        steps[3]["agents"],
        json!([
            "common-infrastructure",
            "backend-developer",
            "frontend-developer"
        ])
    );
    let gates = kit["gates"].as_array().unwrap();
    assert_eq!(
        gates[0],
        json!({"after": "2", "before": "3", "text": "No TASK_GUIDE, no Stage 3"})
    );
    assert_eq!(gates.len(), 4);
    assert!(
        gates[3]["before"].is_null(),
        "the last gate has nothing after it"
    );
    let plain = &flows[1];
    assert_eq!(plain["name"], "Plain prompts (no kit)");
    assert_eq!(plain["steps"][3]["signals"]["commands"][0], "cargo");
    assert_eq!(plain["gates"], json!([]));

    for method in ["POST", "PUT", "PATCH", "DELETE"] {
        let request = Request::builder()
            .method(method)
            .uri("/api/kit/workflow")
            .header("host", format!("127.0.0.1:{PORT}"))
            .header("x-dashboard-token", TOKEN)
            .body(Body::empty())
            .unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), 405, "{method}");
    }
    // T109: the route asks for the data folder (the store path) to find `flows.json`, never to open the store: here the
    // path is an error, and the answer above is still 200
    assert!(calls.load(Ordering::SeqCst) <= 1, "no store is opened");
}

// ---- GET /api/kit/flow-names (T167, FR-120) -----------------------------------------------------------------------------

/// T167 AC 3: guarded (token, Origin), GET only.
#[tokio::test]
async fn flow_names_is_guarded_and_get_only() {
    let calls = Arc::new(AtomicUsize::new(0));
    let counted = calls.clone();
    let app = router(
        TOKEN.into(),
        PORT,
        Api::new(
            move || {
                counted.fetch_add(1, Ordering::SeqCst);
                Err(StoreError::NoStore)
            },
            || FROZEN_NOW,
        ),
    );
    let (status, body) = get(&app, "/api/kit/flow-names", false).await;
    assert_eq!(status, 403);
    assert_eq!(body, json!({"error": "forbidden"}));
    let request = Request::builder()
        .uri("/api/kit/flow-names")
        .header("host", format!("127.0.0.1:{PORT}"))
        .header("x-dashboard-token", TOKEN)
        .header("origin", "http://evil.test")
        .body(Body::empty())
        .unwrap();
    assert_eq!(app.clone().oneshot(request).await.unwrap().status(), 403);
    assert_eq!(
        calls.load(Ordering::SeqCst),
        0,
        "a refused request never reaches the store"
    );
    for method in ["POST", "PUT", "PATCH", "DELETE"] {
        let request = Request::builder()
            .method(method)
            .uri("/api/kit/flow-names")
            .header("host", format!("127.0.0.1:{PORT}"))
            .header("x-dashboard-token", TOKEN)
            .body(Body::empty())
            .unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), 405, "{method}");
    }
}

/// T167 edge case: no store yet is the kit's names and 200, not the store's 503.
#[tokio::test]
async fn flow_names_with_no_store_is_the_kits_names() {
    let app = router(
        TOKEN.into(),
        PORT,
        Api::new(|| Err(StoreError::NoStore), || FROZEN_NOW),
    );
    let (status, body) = get(&app, "/api/kit/flow-names", true).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        body,
        easy_personal_core::flow_names::flow_names(None, &[]).unwrap()
    );
}

/// T167 AC 1, 3: the store's tool names and Bash first words, read-only (the store file is unchanged).
#[tokio::test]
async fn flow_names_adds_the_stores_names_and_leaves_the_store_as_it_was() {
    let store = TempStore::new(RICH);
    rusqlite::Connection::open(store.path())
        .unwrap()
        .execute_batch(
            "INSERT INTO events (machine_id, source, source_path, inode, byte_offset, abstained, tool_names) \
             VALUES ('m', 'claude_code', 't167.jsonl', 1, 1, 0, 'T167Tool,mcp__srv__t167'); \
             INSERT INTO tool_signals (machine_id, source_path, inode, byte_offset, kind, value) \
             VALUES ('m', 't167.jsonl', 1, 1, 'bash', 't167-cmd');",
        )
        .unwrap();
    let before = std::fs::read(store.path()).unwrap();
    let (status, body) = get(&app(store.path(), FROZEN_NOW), "/api/kit/flow-names", true).await;
    assert_eq!(status, 200, "{body}");
    let has = |kind: &str, name: &str| body[kind].as_array().unwrap().contains(&json!(name));
    assert!(
        has("tools", "T167Tool") && has("tools", "mcp__srv__t167"),
        "{body}"
    );
    assert!(has("commands", "t167-cmd"), "{body}");
    assert!(has("skills", "brainstorming"), "{body}");
    assert_eq!(
        std::fs::read(store.path()).unwrap(),
        before,
        "nothing written"
    );
}

// ---- own flows (T109, FR-119): flows.json, GET with own flows, the three write routes ---------------------------------------

/// A data folder that does not exist yet, under a unique temp path; removed on drop. The router is given its
/// `store.sqlite` path, so the real home and `EASY_PERSONAL_HOME` are never read.
struct Home {
    dir: PathBuf,
}

impl Home {
    fn new() -> Self {
        static N: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "easy-personal-rs-t109-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::SeqCst)
        ));
        Home {
            dir: root.join("data"),
        }
    }

    fn app(&self) -> Router {
        let path = self.dir.join("store.sqlite");
        router(
            TOKEN.into(),
            PORT,
            Api::new(move || Ok(path.clone()), || FROZEN_NOW),
        )
    }

    fn file(&self) -> PathBuf {
        self.dir.join("flows.json")
    }

    /// Plants `flows.json` as the owner would (the folder is made when missing).
    fn plant(&self, text: &str) {
        std::fs::create_dir_all(&self.dir).unwrap();
        std::fs::write(self.file(), text).unwrap();
    }

    fn names(&self) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(&self.dir)
            .map(|d| {
                d.map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                    .collect()
            })
            .unwrap_or_default();
        names.sort();
        names
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        if let Some(root) = self.dir.parent() {
            let _ = std::fs::remove_dir_all(root);
        }
    }
}

/// One request with a good Host; `token` false drops the token header.
async fn send(
    app: &Router,
    method: &str,
    path: &str,
    body: Option<&str>,
    token: bool,
) -> (StatusCode, Value) {
    let mut request = Request::builder()
        .method(method)
        .uri(path)
        .header("host", format!("127.0.0.1:{PORT}"));
    if token {
        request = request.header("x-dashboard-token", TOKEN);
    }
    let body = match body {
        Some(text) => {
            request = request.header("content-type", "application/json");
            Body::from(text.to_string())
        }
        None => Body::empty(),
    };
    let response = app
        .clone()
        .oneshot(request.body(body).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

/// A valid own flow with two steps, two gates, and signals of every kind.
fn own_flow(id: &str) -> Value {
    json!({
        "id": id, "name": "My flow · v1",
        "steps": [
            {"id": "think", "name": "Think it over", "parts": ["Idea", "Sketch"], "agents": ["helper"],
             "signals": {"stages": [], "skills": ["my-skill"], "agents": ["helper"], "tools": ["Read"], "commands": []}},
            {"id": "build", "name": "Build", "parts": [], "agents": [],
             "signals": {"stages": [], "skills": [], "agents": [], "tools": ["Edit"], "commands": ["cargo"]}},
        ],
        "gates": [{"after": "think", "before": "build", "text": "Think before building"},
                  {"after": "build", "before": null, "text": "Tests pass"}],
    })
}

fn flow_ids(body: &Value) -> Vec<String> {
    body["flows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["id"].as_str().unwrap().to_string())
        .collect()
}

/// T109 AC 1: no file -> the built-ins and `{}`; a valid file -> built-ins then its flows, and `projects` is its map.
#[tokio::test]
async fn flows_get_answers_the_own_flows_after_the_built_ins_and_the_repo_map() {
    let home = Home::new();
    let app = home.app();
    let (status, body) = get(&app, "/api/kit/workflow", true).await;
    assert_eq!(status, 200);
    assert_eq!(flow_ids(&body), ["easy-kit", "plain"]);
    assert_eq!(body["projects"], json!({}));
    assert!(body.get("own_error").is_none(), "{body}");

    let file = json!({"flows": [own_flow("mine"), own_flow("other")],
                      "projects": {"repo-a": "mine", "repo-b": "plain"}});
    home.plant(&file.to_string());
    let (status, body) = get(&app, "/api/kit/workflow", true).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(flow_ids(&body), ["easy-kit", "plain", "mine", "other"]);
    assert_eq!(
        body["projects"],
        json!({"repo-a": "mine", "repo-b": "plain"})
    );
    assert!(body.get("own_error").is_none(), "{body}");
    assert_eq!(body["flows"][2], own_flow("mine"));
}

/// T109 AC 1: a file that is not JSON, too big, invalid, or a symlink -> built-ins, `{}`, a one-line `own_error`, 200;
/// the answer never carries a piece of the file.
#[tokio::test]
async fn flows_get_with_a_bad_file_answers_200_with_one_own_error_line() {
    let secret = "SECRET-FILE-TEXT";
    let too_big = format!(
        r#"{{"flows": [], "projects": {{}}, "pad": "{}"}}"#,
        "x".repeat(300 * 1024)
    );
    let bad_files = [
        format!("not json {secret}"),
        too_big,
        format!(r#"{{"flows": [{{"id": "{secret} bad"}}]}}"#),
        format!(r#"{{"{secret}": 1}}"#),
        r#"{"flows": 3}"#.to_string(),
        r#"[]"#.to_string(),
    ];
    for text in bad_files {
        let home = Home::new();
        home.plant(&text);
        let (status, body) = get(&home.app(), "/api/kit/workflow", true).await;
        assert_eq!(status, 200);
        assert_eq!(flow_ids(&body), ["easy-kit", "plain"]);
        assert_eq!(body["projects"], json!({}));
        let line = body["own_error"].as_str().unwrap();
        assert!(!line.is_empty() && !line.contains('\n'), "{line:?}");
        assert!(!body.to_string().contains(secret), "{body}");
    }
    // a symlinked flows.json is refused, even when it points at a valid file
    let home = Home::new();
    home.plant(&json!({"flows": [own_flow("mine")]}).to_string());
    std::fs::rename(home.file(), home.dir.join("real.json")).unwrap();
    std::os::unix::fs::symlink(home.dir.join("real.json"), home.file()).unwrap();
    let (status, body) = get(&home.app(), "/api/kit/workflow", true).await;
    assert_eq!(status, 200);
    assert_eq!(flow_ids(&body), ["easy-kit", "plain"]);
    assert!(body["own_error"].is_string(), "{body}");
}

/// T109 AC 2: every limit and rule of FR-119, checked through the file: each broken file is refused with a one-line
/// `own_error`; the limits themselves pass.
#[tokio::test]
async fn flows_the_validation_rules_of_fr_119_are_enforced() {
    fn with(edit: impl Fn(&mut Value)) -> Value {
        let mut file = json!({"flows": [own_flow("mine")], "projects": {"repo-a": "mine"}});
        edit(&mut file);
        file
    }
    let step = |n: usize| {
        json!({"id": format!("s{n}"), "name": "S", "parts": [], "agents": [],
               "signals": {"stages": [], "skills": [], "agents": [], "tools": [], "commands": []}})
    };
    let many = |n: usize, v: &str| Value::Array((0..n).map(|_| json!(v)).collect());
    let cases: Vec<(&str, Value)> = vec![
        (
            "flow id with a slash",
            with(|f| f["flows"][0]["id"] = json!("a/b")),
        ),
        ("flow id empty", with(|f| f["flows"][0]["id"] = json!(""))),
        (
            "flow id too long",
            with(|f| f["flows"][0]["id"] = json!("a".repeat(65))),
        ),
        (
            "built-in id easy-kit",
            with(|f| f["flows"][0]["id"] = json!("easy-kit")),
        ),
        (
            "built-in id plain",
            with(|f| f["flows"][0]["id"] = json!("plain")),
        ),
        (
            "name with a quote",
            with(|f| f["flows"][0]["name"] = json!("a\"b")),
        ),
        (
            "name too long",
            with(|f| f["flows"][0]["name"] = json!("n".repeat(65))),
        ),
        (
            "part with a slash",
            with(|f| f["flows"][0]["steps"][0]["parts"] = json!(["a/b"])),
        ),
        (
            "agent with a space",
            with(|f| f["flows"][0]["steps"][0]["agents"] = json!(["a b"])),
        ),
        (
            "signal with a space",
            with(|f| f["flows"][0]["steps"][0]["signals"]["tools"] = json!(["a b"])),
        ),
        (
            "signal not a string",
            with(|f| f["flows"][0]["steps"][0]["signals"]["tools"] = json!([3])),
        ),
        (
            "twenty-one flows",
            with(|f| {
                f["flows"] = Value::Array((0..21).map(|n| own_flow(&format!("f{n}"))).collect());
                f["projects"] = json!({});
            }),
        ),
        (
            "thirteen steps",
            with(|f| {
                f["flows"][0]["steps"] = Value::Array((0..13).map(step).collect());
                f["flows"][0]["gates"] = json!([]);
            }),
        ),
        (
            "forty-one signals",
            with(|f| f["flows"][0]["steps"][0]["signals"]["tools"] = many(41, "t")),
        ),
        (
            "nine agents",
            with(|f| f["flows"][0]["steps"][0]["agents"] = many(9, "a")),
        ),
        (
            "thirteen gates",
            with(|f| {
                f["flows"][0]["gates"] = Value::Array(
                    (0..13)
                        .map(|_| json!({"after": "think", "before": "build", "text": "t"}))
                        .collect(),
                );
            }),
        ),
        (
            "gate after names no step",
            with(|f| f["flows"][0]["gates"][0]["after"] = json!("nope")),
        ),
        (
            "gate before names no step",
            with(|f| f["flows"][0]["gates"][0]["before"] = json!("nope")),
        ),
        (
            "gate before a number",
            with(|f| f["flows"][0]["gates"][0]["before"] = json!(3)),
        ),
        (
            "gate text a number",
            with(|f| f["flows"][0]["gates"][0]["text"] = json!(3)),
        ),
        (
            "two flows one id",
            with(|f| f["flows"] = json!([own_flow("mine"), own_flow("mine")])),
        ),
        (
            "two steps one id",
            with(|f| f["flows"][0]["steps"][1]["id"] = json!("think")),
        ),
        (
            "projects value names no flow",
            with(|f| f["projects"] = json!({"repo-a": "ghost"})),
        ),
        (
            "projects value not a string",
            with(|f| f["projects"] = json!({"repo-a": 3})),
        ),
        (
            "projects not an object",
            with(|f| f["projects"] = json!(["mine"])),
        ),
        (
            "projects key with a slash",
            with(|f| f["projects"] = json!({"a/b": "mine"})),
        ),
        ("unknown key in the file", with(|f| f["extra"] = json!(1))),
        (
            "unknown key in a flow",
            with(|f| f["flows"][0]["extra"] = json!(1)),
        ),
        (
            "unknown key in a step",
            with(|f| f["flows"][0]["steps"][0]["extra"] = json!(1)),
        ),
        (
            "unknown key in signals",
            with(|f| f["flows"][0]["steps"][0]["signals"]["extra"] = json!([])),
        ),
        (
            "unknown key in a gate",
            with(|f| f["flows"][0]["gates"][0]["extra"] = json!(1)),
        ),
    ];
    for (label, file) in cases {
        let home = Home::new();
        home.plant(&file.to_string());
        let (status, body) = get(&home.app(), "/api/kit/workflow", true).await;
        assert_eq!(status, 200, "{label}");
        let line = body["own_error"].as_str();
        assert!(
            line.is_some_and(|l| !l.is_empty() && !l.contains('\n')),
            "{label}: {body}"
        );
        assert_eq!(flow_ids(&body), ["easy-kit", "plain"], "{label}");
    }
    // the limits themselves pass: 20 flows, 12 steps, 40 signals, 8 agents, 12 gates
    let mut flow = own_flow("edge");
    flow["steps"] = Value::Array((0..12).map(step).collect());
    flow["steps"][0]["signals"]["tools"] = many(40, "t");
    flow["steps"][1]["agents"] = many(8, "a");
    flow["gates"] = Value::Array(
        (0..12)
            .map(|_| json!({"after": "s0", "before": null, "text": "ok"}))
            .collect(),
    );
    let mut flows: Vec<Value> = (0..19).map(|n| own_flow(&format!("f{n}"))).collect();
    flows.push(flow);
    let home = Home::new();
    home.plant(&json!({"flows": flows}).to_string());
    let (_, body) = get(&home.app(), "/api/kit/workflow", true).await;
    assert!(body.get("own_error").is_none(), "{body}");
    assert_eq!(flow_ids(&body).len(), 22);
}

/// T109 AC 3 and 4: PUT creates then replaces; the file is 0600 in a 0700 folder, no temp file is left, the answer is the
/// new GET body.
#[tokio::test]
async fn flows_put_creates_and_replaces_one_flow_into_an_owner_only_file() {
    use std::os::unix::fs::PermissionsExt;
    let home = Home::new();
    let app = home.app();
    assert!(!home.dir.exists());
    let (status, body) = send(
        &app,
        "PUT",
        "/api/kit/flows/mine",
        Some(&own_flow("mine").to_string()),
        true,
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(flow_ids(&body), ["easy-kit", "plain", "mine"]);
    assert_eq!(body["flows"][2], own_flow("mine"));
    assert_eq!(body["projects"], json!({}));
    let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode(&home.file()), 0o600);
    assert_eq!(mode(&home.dir), 0o700, "the folder is made 0700");
    assert_eq!(home.names(), ["flows.json"], "no temp file is left");
    let (_, again) = get(&app, "/api/kit/workflow", true).await;
    assert_eq!(again, body, "the answer is the new GET body");

    // replace: same id, new name; the other flow stays in place
    let (status, _) = send(
        &app,
        "PUT",
        "/api/kit/flows/other",
        Some(&own_flow("other").to_string()),
        true,
    )
    .await;
    assert_eq!(status, 200);
    let mut changed = own_flow("mine");
    changed["name"] = json!("Renamed");
    let (status, body) = send(
        &app,
        "PUT",
        "/api/kit/flows/mine",
        Some(&changed.to_string()),
        true,
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(flow_ids(&body), ["easy-kit", "plain", "mine", "other"]);
    assert_eq!(body["flows"][2]["name"], "Renamed");
    assert_eq!(mode(&home.file()), 0o600);
    assert_eq!(home.names(), ["flows.json"]);
}

/// T109 AC 3 and 4: a bad body is a 400 with one line, echoes nothing it was given, and leaves the old file as it was.
#[tokio::test]
async fn flows_put_with_a_bad_body_is_400_and_the_old_file_stays() {
    let home = Home::new();
    let app = home.app();
    let (status, _) = send(
        &app,
        "PUT",
        "/api/kit/flows/mine",
        Some(&own_flow("mine").to_string()),
        true,
    )
    .await;
    assert_eq!(status, 200);
    let before = std::fs::read(home.file()).unwrap();
    let secret = "SECRET-BODY-TEXT";
    let mut bad_step = own_flow("mine");
    bad_step["steps"][0]["signals"]["tools"] = json!([format!("{secret} x")]);
    let mut extra = own_flow("mine");
    extra[secret] = json!(1);
    let mut gate = own_flow("mine");
    gate["gates"][0]["after"] = json!(secret);
    let cases: Vec<(&str, &str, String)> = vec![
        ("not json", "/api/kit/flows/mine", format!("{{{secret}")),
        ("not an object", "/api/kit/flows/mine", "[1]".into()),
        ("bad signal", "/api/kit/flows/mine", bad_step.to_string()),
        ("unknown key", "/api/kit/flows/mine", extra.to_string()),
        ("bad gate", "/api/kit/flows/mine", gate.to_string()),
        (
            "id differs from the path",
            "/api/kit/flows/other",
            own_flow("mine").to_string(),
        ),
        (
            "id missing",
            "/api/kit/flows/mine",
            r#"{"name": "x", "steps": []}"#.into(),
        ),
        (
            "path id reserved",
            "/api/kit/flows/plain",
            own_flow("plain").to_string(),
        ),
        (
            "path id invalid",
            "/api/kit/flows/a%20b",
            own_flow("a b").to_string(),
        ),
    ];
    for (label, path, body) in cases {
        let (status, answer) = send(&app, "PUT", path, Some(&body), true).await;
        assert_eq!(status, 400, "{label}: {answer}");
        let line = answer["error"].as_str().unwrap();
        assert!(
            !line.is_empty() && !line.contains('\n'),
            "{label}: {line:?}"
        );
        assert!(!answer.to_string().contains(secret), "{label}: {answer}");
        assert_eq!(answer.as_object().unwrap().len(), 1, "{label}");
        assert_eq!(std::fs::read(home.file()).unwrap(), before, "{label}");
        assert_eq!(home.names(), ["flows.json"], "{label}");
    }
    // flows that would push the file past 256 KiB are refused, and the file never passes it
    let mut huge = own_flow("huge");
    huge["steps"] = Value::Array(
        (0..12)
            .map(|n| {
                let tools: Vec<String> = (0..40).map(|i| format!("{}{i}", "t".repeat(40))).collect();
                json!({"id": format!("s{n}"), "name": "S", "parts": [], "agents": [],
                       "signals": {"stages": [], "skills": [], "agents": [], "tools": tools, "commands": []}})
            })
            .collect(),
    );
    huge["gates"] = json!([]);
    let mut last = StatusCode::OK;
    for count in 0..20 {
        let id = format!("huge{count}");
        huge["id"] = json!(id);
        let (status, answer) = send(
            &app,
            "PUT",
            &format!("/api/kit/flows/{id}"),
            Some(&huge.to_string()),
            true,
        )
        .await;
        last = status;
        if status != StatusCode::OK {
            assert!(
                answer["error"].as_str().unwrap().contains("KiB"),
                "{answer}"
            );
            break;
        }
    }
    assert_eq!(last, 400, "a file past 256 KiB is refused");
    assert!(std::fs::metadata(home.file()).unwrap().len() <= 256 * 1024);
}

/// T109 AC 3: DELETE removes the flow and its `projects` entries; absent -> 404; a built-in is absent.
#[tokio::test]
async fn flows_delete_removes_the_flow_and_its_repo_entries() {
    let home = Home::new();
    home.plant(
        &json!({"flows": [own_flow("mine"), own_flow("other")],
                "projects": {"repo-a": "mine", "repo-b": "other", "repo-c": "plain"}})
        .to_string(),
    );
    let app = home.app();
    let (status, body) = send(&app, "DELETE", "/api/kit/flows/mine", None, true).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(flow_ids(&body), ["easy-kit", "plain", "other"]);
    assert_eq!(
        body["projects"],
        json!({"repo-b": "other", "repo-c": "plain"})
    );
    let (_, again) = get(&app, "/api/kit/workflow", true).await;
    assert_eq!(again, body);
    for path in [
        "/api/kit/flows/mine",
        "/api/kit/flows/plain",
        "/api/kit/flows/easy-kit",
        "/api/kit/flows/a%20b",
    ] {
        let (status, body) = send(&app, "DELETE", path, None, true).await;
        assert_eq!(status, 404, "{path}");
        assert!(body["error"].is_string());
    }
    // no file at all: absent too, and nothing is created
    let empty = Home::new();
    let (status, _) = send(&empty.app(), "DELETE", "/api/kit/flows/mine", None, true).await;
    assert_eq!(status, 404);
    assert!(!empty.dir.exists());
}

/// T109 AC 3: PUT flow-projects replaces the map; a flow that does not exist is a 400; built-ins can be named.
#[tokio::test]
async fn flows_projects_put_replaces_the_repo_map() {
    let home = Home::new();
    let app = home.app();
    let (status, body) = send(
        &app,
        "PUT",
        "/api/kit/flow-projects",
        Some(r#"{"repo-a": "plain"}"#),
        true,
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["projects"], json!({"repo-a": "plain"}));
    let (status, _) = send(
        &app,
        "PUT",
        "/api/kit/flows/mine",
        Some(&own_flow("mine").to_string()),
        true,
    )
    .await;
    assert_eq!(status, 200);
    let (status, body) = send(
        &app,
        "PUT",
        "/api/kit/flow-projects",
        Some(r#"{"repo-b": "mine", "repo-c": "easy-kit"}"#),
        true,
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        body["projects"],
        json!({"repo-b": "mine", "repo-c": "easy-kit"}),
        "replaced, not merged"
    );
    assert_eq!(
        flow_ids(&body),
        ["easy-kit", "plain", "mine"],
        "the flows stay"
    );
    let before = std::fs::read(home.file()).unwrap();
    for (label, text) in [
        ("unknown flow", r#"{"repo-a": "SECRET-GHOST"}"#),
        ("not a string", r#"{"repo-a": 3}"#),
        ("not an object", r#"["mine"]"#),
        ("bad repo name", r#"{"a/b": "mine"}"#),
        ("not json", "{SECRET-GHOST"),
    ] {
        let (status, answer) = send(&app, "PUT", "/api/kit/flow-projects", Some(text), true).await;
        assert_eq!(status, 400, "{label}: {answer}");
        assert!(answer["error"].is_string(), "{label}");
        assert!(
            !answer.to_string().contains("SECRET-GHOST"),
            "{label}: {answer}"
        );
        assert_eq!(std::fs::read(home.file()).unwrap(), before, "{label}");
    }
    let (status, body) = send(&app, "PUT", "/api/kit/flow-projects", Some("{}"), true).await;
    assert_eq!(status, 200);
    assert_eq!(body["projects"], json!({}));
}

/// T109 AC 3: no token -> 403 on every write route, and nothing is written; other methods are a 405.
#[tokio::test]
async fn flows_writes_without_the_token_are_403_and_write_nothing() {
    let home = Home::new();
    let app = home.app();
    let good = own_flow("mine").to_string();
    for (method, path, body) in [
        ("PUT", "/api/kit/flows/mine", Some(good.as_str())),
        ("DELETE", "/api/kit/flows/mine", None),
        ("PUT", "/api/kit/flow-projects", Some("{}")),
    ] {
        let (status, body) = send(&app, method, path, body, false).await;
        assert_eq!(status, 403, "{method} {path}");
        assert_eq!(body, json!({"error": "forbidden"}));
    }
    assert!(!home.dir.exists(), "a refused request writes nothing");
    for (method, path) in [
        ("GET", "/api/kit/flows/mine"),
        ("POST", "/api/kit/flows/mine"),
        ("GET", "/api/kit/flow-projects"),
        ("POST", "/api/kit/flow-projects"),
    ] {
        let (status, _) = send(&app, method, path, Some("{}"), true).await;
        assert_eq!(status, 405, "{method} {path}");
    }
}

/// T109 AC 3: a write against an invalid existing file (bad JSON, invalid, symlink) is 409 and the file is not touched.
#[tokio::test]
async fn flows_writes_against_an_invalid_file_are_409_and_leave_it_untouched() {
    let good = own_flow("mine").to_string();
    for text in [
        "not json",
        r#"{"flows": [{"id": "plain"}]}"#,
        r#"{"flows": 1}"#,
    ] {
        let home = Home::new();
        home.plant(text);
        let app = home.app();
        for (method, path, body) in [
            ("PUT", "/api/kit/flows/mine", Some(good.as_str())),
            ("DELETE", "/api/kit/flows/mine", None),
            ("PUT", "/api/kit/flow-projects", Some("{}")),
        ] {
            let (status, body) = send(&app, method, path, body, true).await;
            assert_eq!(status, 409, "{text} {method} {path}: {body}");
            let line = body["error"].as_str().unwrap();
            assert!(!line.is_empty() && !line.contains('\n'));
            assert_eq!(std::fs::read_to_string(home.file()).unwrap(), text);
            assert_eq!(home.names(), ["flows.json"]);
        }
    }
    let home = Home::new();
    home.plant(&good);
    std::fs::rename(home.file(), home.dir.join("real.json")).unwrap();
    std::os::unix::fs::symlink(home.dir.join("real.json"), home.file()).unwrap();
    let (status, _) = send(
        &home.app(),
        "PUT",
        "/api/kit/flows/other",
        Some(&own_flow("other").to_string()),
        true,
    )
    .await;
    assert_eq!(status, 409);
    assert!(
        std::fs::symlink_metadata(home.file())
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(
        std::fs::read_to_string(home.dir.join("real.json")).unwrap(),
        good
    );
}

/// T109 AC 4: the temp file is this write's own; another process's half-written one is neither removed nor renamed.
#[tokio::test]
async fn flows_put_leaves_another_writers_temp_file_alone() {
    let home = Home::new();
    std::fs::create_dir_all(&home.dir).unwrap();
    let theirs = home.dir.join("flows.json.new");
    std::fs::write(&theirs, "half").unwrap();
    let (status, body) = send(
        &home.app(),
        "PUT",
        "/api/kit/flows/mine",
        Some(&own_flow("mine").to_string()),
        true,
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        std::fs::read_to_string(&theirs).ok().as_deref(),
        Some("half")
    );
    assert_eq!(home.names(), ["flows.json", "flows.json.new"]);
}

/// T109 AC 4: two writes in a row both land; so do twelve at once (the lock around read-modify-write).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn flows_two_writes_in_a_row_and_at_once_both_land() {
    let home = Home::new();
    let app = home.app();
    for id in ["one", "two"] {
        let (status, _) = send(
            &app,
            "PUT",
            &format!("/api/kit/flows/{id}"),
            Some(&own_flow(id).to_string()),
            true,
        )
        .await;
        assert_eq!(status, 200);
    }
    let (_, body) = get(&app, "/api/kit/workflow", true).await;
    assert_eq!(flow_ids(&body), ["easy-kit", "plain", "one", "two"]);

    let racing = Home::new();
    let app = racing.app();
    let mut tasks = Vec::new();
    for n in 0..12 {
        let app = app.clone();
        tasks.push(tokio::spawn(async move {
            let id = format!("f{n}");
            send(
                &app,
                "PUT",
                &format!("/api/kit/flows/{id}"),
                Some(&own_flow(&id).to_string()),
                true,
            )
            .await
            .0
        }));
    }
    for task in tasks {
        assert_eq!(task.await.unwrap(), 200);
    }
    let (_, body) = get(&app, "/api/kit/workflow", true).await;
    assert_eq!(flow_ids(&body).len(), 2 + 12, "no update was lost");
    assert_eq!(racing.names(), ["flows.json"]);
}

// ---- T143: `GET /api/brain` (FR-142, FR-143) --------------------------------------------------------------------------

/// The router over a temp home with the four files and one request of easy-brain's `docs/format.md`, and that home (removed on drop).
fn brain_app() -> (Router, TempStore, Arc<AtomicUsize>) {
    let home = TempStore::new("store-v11.sqlite");
    let folder = home.dir.join(".easy-brain");
    std::fs::create_dir(&folder).unwrap();
    let put = |name: &str, text: String| std::fs::write(folder.join(name), text).unwrap();
    put(
        "config.json",
        json!({"v": 1, "restart_cap_per_hour": 2, "state": "off",
               "claude_path": "/w/PROGRAMMARK/claude",
               "repos": [{"name": "kit", "path": "/w/PATHMARK", "restart_tag": "none"}]})
        .to_string(),
    );
    put(
        "loop.json",
        json!({"v": 1, "at": "2026-01-19T23:40:00Z", "running": null, "waiting": 3, "last": "kit: lost T1", "stop_notified": true})
            .to_string(),
    );
    put("checkpoint.json", brain_checkpoint(1, "REPORTMARK waits"));
    put(
        "restarts.jsonl",
        "{\"v\":1,\"at\":\"2026-01-19T22:00:00Z\",\"window\":\"kit/T1\",\"how\":\"fresh\"}\n"
            .into(),
    );
    std::fs::create_dir(folder.join("requests")).unwrap();
    put(
        "requests/R7.json",
        json!({"v": 1, "id": "R7", "at": "2026-01-19T23:45:00Z", "text": "start T40", "state": "taken",
               "taken_at": "2026-01-19T23:45:04Z", "taken_by": {"pid": 1, "started": "STARTMARK"}, "done_at": null, "answer": null})
        .to_string(),
    );
    let calls = Arc::new(AtomicUsize::new(0));
    let counted = calls.clone();
    let api = Api::new(
        move || {
            counted.fetch_add(1, Ordering::SeqCst);
            Err(StoreError::NoStore)
        },
        || FROZEN_NOW,
    )
    .with_brain(Brain::new(
        Some(home.dir.clone()),
        Some("".into()), // no folder: the installed easy-brain is never found
        Duration::from_secs(1),
    ));
    (router(TOKEN.into(), PORT, api), home, calls)
}

fn brain_checkpoint(v: i64, report: &str) -> String {
    json!({"v": v, "at": "2026-01-19T23:30:00Z", "report": report, "windows": [
        {"name": "kit/T1", "repo": "kit", "ticket": "T1", "session_id": "SESSIONMARK", "cwd": "/w/CWDMARK",
         "branch": null, "head": "HEADMARK", "uncommitted": 0, "state": "lost", "started": 1768860000}]})
    .to_string()
}

#[tokio::test]
async fn brain_answers_the_shown_fields_of_the_four_files_and_reads_no_store() {
    let (app, _home, calls) = brain_app();
    let (status, body) = get(&app, "/api/brain", true).await;
    assert_eq!(status, 200);
    assert_eq!(
        body,
        json!({
            "folder": "ok",
            "program": false,
            "chat": null,
            "chat_runs": false,
            "config": {"status": "ok", "state": "off", "repos": ["kit"], "repos_total": 1},
            "loop": {"status": "ok", "at": "2026-01-19T23:40:00Z", "stopped": true, "running": null, "waiting": 3, "last": "kit: lost T1", "every": null}, // T184: last and every are shown (FR-161)
            "checkpoint": {"status": "ok", "at": "2026-01-19T23:30:00Z",
                "report": {"text": "REPORTMARK waits", "lines": null, "cut": false, "hidden": false},
                "windows": [{"name": "kit/T1", "repo": "kit", "ticket": "T1", "branch": null, "uncommitted": 0, "state": "lost", "started": 1768860000}],
                "windows_total": 1},
            "restarts": {"status": "ok", "lines": [{"at": "2026-01-19T22:00:00Z", "window": "kit/T1", "how": "fresh"}]},
            "requests": {"status": "ok", "total": 1, "list": [{"id": "R7", "status": "ok", "at": "2026-01-19T23:45:00Z",
                "state": "taken", "text": "start T40", "answer": null, "taken_at": "2026-01-19T23:45:04Z", "done_at": null}]},
            "questions": {"status": "missing"},
        })
    );
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn brain_is_guarded_read_only_and_never_cached() {
    let (app, _home, _calls) = brain_app();
    let (status, body) = get(&app, "/api/brain", false).await;
    assert_eq!(status, 403);
    assert!(!body.to_string().contains("MARK"));
    assert_eq!(method(&app, "POST", "/api/brain").await.0, 405);
    let request = Request::builder()
        .uri("/api/brain")
        .header("host", format!("127.0.0.1:{PORT}"))
        .header("x-dashboard-token", TOKEN);
    let response = app
        .oneshot(request.body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.headers()[CACHE_CONTROL], "no-store");
}

#[tokio::test]
async fn brain_files_fail_alone_and_no_folder_is_a_200() {
    let (app, home, _calls) = brain_app();
    let folder = home.dir.join(".easy-brain");
    std::fs::write(folder.join("checkpoint.json"), brain_checkpoint(2, "r")).unwrap();
    let (_, body) = get(&app, "/api/brain", true).await;
    assert_eq!(body["checkpoint"], json!({"status": "unsupported"}));
    for part in ["config", "loop", "restarts"] {
        assert_eq!(body[part]["status"], "ok", "{part}");
    }
    std::fs::remove_dir_all(&folder).unwrap();
    let (status, body) = get(&app, "/api/brain", true).await;
    assert_eq!((status.as_u16(), &body["folder"]), (200, &json!("missing")));
}

#[tokio::test]
async fn brain_hides_a_report_with_a_secret_past_the_cut() {
    let (app, home, _calls) = brain_app();
    let report = format!("{}sk-abc123", "REPORTMARK ".repeat(500));
    assert!(report.find("sk-").unwrap() > 5_000);
    std::fs::write(
        home.dir.join(".easy-brain/checkpoint.json"),
        brain_checkpoint(1, &report),
    )
    .unwrap();
    let (_, body) = get(&app, "/api/brain", true).await;
    assert_eq!(
        body["checkpoint"]["report"],
        json!({"text": null, "lines": null, "cut": false, "hidden": true})
    );
    assert!(!body.to_string().contains("MARK"));
}
