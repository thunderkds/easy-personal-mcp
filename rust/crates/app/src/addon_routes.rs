//! `GET` and `POST /api/repos/addons` (T175): turn the easy-ui and easy-memory MCP servers on or off for one workspace repo.
//!
//! A request never names a folder: it names `workspace` + `repo_no` (a stored workspace repo, as the diff routes do) and an
//! add-on of the two in `core/src/addons.rs`, whose entry the app builds. The state is read from the repo's `.mcp.json`, and
//! nothing else (D2): no Claude config and no settings file is read.
//!
//! On and Off run exactly `claude mcp add-json <name> <entry> --scope project` and `claude mcp remove <name> --scope project`
//! (D1) with the repo as working folder: an argument list, never a shell; standard input `/dev/null`, output never read; in a
//! process group of its own, for at most 60 s; one run at a time. The app itself writes no file. **Never a user or local
//! scope, never a `.claude/settings*.json` or `.claude/hooks/`.** Claude Code asks the owner once, by hand, to approve a
//! project server; that approval lives in settings this app never reads, so the page says so as a note.
//!
//! The POST sits behind the guard in `server.rs` and uses the body rules of `writes.rs`; any other field is a 400.

use crate::agent_routes::object;
use crate::api::{Api, INTERNAL, Query, error_body};
use crate::claude_cli::{find_claude, is_executable, kill_group, which};
use crate::writes::fail;
use axum::extract::{Request, State};
use axum::http::{StatusCode, Uri};
use axum::response::Response;
use easy_personal_core::addons::{self, Found};
use easy_personal_core::report_files::parse_repo_no;
use easy_personal_core::{store, workspaces};
use serde_json::{Map, Value, json};
use std::ffi::OsString;
use std::io::Read;
use std::net::{SocketAddr, TcpStream};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, TryLockError};
use std::time::{Duration, Instant};

const PROGRAM: &str = "easy-memory";
/// Under the home folder, in this order, when `PATH` has none (as T144 finds `easy-brain`).
const HOME_BINS: [&str; 2] = [".cargo/bin", ".local/bin"];
const LIMIT: Duration = Duration::from_secs(60);
const POLL: Duration = Duration::from_millis(10);
/// How long the easy-ui port is given to answer.
const KNOCK: Duration = Duration::from_millis(300);
/// The largest `.mcp.json` read; a bigger one is "cannot be read".
const MAX_FILE: u64 = 1 << 20;
const FILE: &str = ".mcp.json";

const NO_REPO: &str = "no such repo";
const PICK: &str = "name a repo: workspace and repo_no";
const UNKNOWN: &str = "name must be easy-ui or easy-memory";
const UNCONFIRMED: &str = "confirmed must be true: this runs claude mcp in the repo";
const NOT_INSTALLED: &str = "easy-memory was not found on the PATH, in ~/.cargo/bin or in ~/.local/bin; nothing was changed";
const UNREADABLE: &str =
    "the repo's .mcp.json cannot be read; fix it by hand first. Nothing was changed";
const BY_HAND_ON: &str =
    "an entry of this name was set by hand; turn it off first. Nothing was changed";
const BY_HAND_OFF: &str = "this entry was set by hand; confirm again to remove it";
const NO_CLAUDE: &str =
    "claude was not found on the PATH, in ~/.local/bin or in ~/.claude/local; nothing was changed";
const BUSY: &str = "an add-on is already being changed; try again in a moment";
const NOT_RUN: &str = "claude could not be started; nothing was changed";
const FAILED: &str =
    "claude mcp did not take it; run the command in a terminal in the repo to see why";
const TOO_SLOW: &str =
    "claude mcp did not finish in time and was stopped; reload to see the add-on's state";

type Refusal = (StatusCode, &'static str);

/// Where `claude` and easy-memory are, where easy-ui answers, and the one run at a time.
pub(crate) struct Addons {
    home: Option<PathBuf>,
    search: Option<OsString>,
    ui: SocketAddr,
    limit: Duration,
    run: Mutex<()>,
}

impl Addons {
    /// The real one: this process's `HOME` and `PATH`, easy-ui on `127.0.0.1:8765`.
    pub(crate) fn system() -> Self {
        Addons::new(
            std::env::var_os("HOME").map(PathBuf::from),
            std::env::var_os("PATH"),
            SocketAddr::from(([127, 0, 0, 1], addons::UI_PORT)),
            LIMIT,
        )
    }

    /// An empty `home` is none.
    pub(crate) fn new(
        home: Option<PathBuf>,
        search: Option<OsString>,
        ui: SocketAddr,
        limit: Duration,
    ) -> Self {
        Addons {
            home: home.filter(|home| !home.as_os_str().is_empty()),
            search,
            ui,
            limit,
            run: Mutex::new(()),
        }
    }

    /// `easy-memory`: on `PATH`, else in `~/.cargo/bin`, else in `~/.local/bin`.
    fn memory(&self) -> Option<PathBuf> {
        which(self.search.as_deref(), PROGRAM).or_else(|| {
            let home = self.home.as_ref()?;
            HOME_BINS
                .iter()
                .map(|bin| home.join(bin).join(PROGRAM))
                .find(|path| is_executable(path))
        })
    }

    fn claude(&self) -> Option<PathBuf> {
        find_claude(
            self.search.as_deref(),
            self.home.as_deref().map(Path::as_os_str),
        )
    }

    fn ui_running(&self) -> bool {
        TcpStream::connect_timeout(&self.ui, KNOCK).is_ok()
    }

    /// The entry the app would write for `name` (None: unknown, or easy-memory not installed).
    fn entry(&self, name: &str) -> Option<Value> {
        addons::entry(name, self.memory().as_deref())
    }

    /// `{claude, addons: [{name, about, state, installed, running, step, command}]}`. `command` is the argument list after
    /// `claude` that the toggle runs, null when the toggle is refused; `running` is null for easy-memory.
    fn list(&self, repo: &Path) -> Value {
        let text = mcp_text(repo);
        let items: Vec<Value> = addons::ADDONS
            .iter()
            .map(|a| {
                let want = self.entry(a.name);
                let state = state(&text, a.name, want.as_ref());
                let installed = want.is_some();
                let running = (a.name == addons::UI).then(|| self.ui_running());
                let ready = installed && running != Some(false);
                let command = match state {
                    Found::Off => want.as_ref().map(|e| addons::add_args(a.name, e)),
                    Found::Same | Found::ByHand => Some(addons::remove_args(a.name)),
                    Found::Unreadable => None,
                };
                json!({"name": a.name, "about": a.about, "state": state.word(), "installed": installed,
                       "running": running, "step": (!ready).then_some(a.missing_step), "command": command})
            })
            .collect();
        json!({"claude": self.claude().is_some(), "addons": items})
    }

    /// Turns `name` on or off in `repo`; answers the state read again after the run.
    fn turn(&self, repo: &Path, name: &str, on: bool, by_hand: bool) -> Result<Value, Refusal> {
        let _one = match self.run.try_lock() {
            Ok(one) => one,
            Err(TryLockError::Poisoned(poisoned)) => poisoned.into_inner(),
            Err(TryLockError::WouldBlock) => return Err((StatusCode::CONFLICT, BUSY)),
        };
        let want = self.entry(name);
        let now = state(&mcp_text(repo), name, want.as_ref());
        let args = match (on, now) {
            (_, Found::Unreadable) => return Err((StatusCode::CONFLICT, UNREADABLE)),
            (true, Found::Same) | (false, Found::Off) => None,
            (true, Found::ByHand) => return Err((StatusCode::CONFLICT, BY_HAND_ON)),
            (false, Found::ByHand) if !by_hand => return Err((StatusCode::CONFLICT, BY_HAND_OFF)),
            (true, Found::Off) => Some(addons::add_args(
                name,
                &want.ok_or((StatusCode::CONFLICT, NOT_INSTALLED))?,
            )),
            (false, Found::Same | Found::ByHand) => Some(addons::remove_args(name)),
        };
        if let Some(args) = args {
            self.claude_run(repo, &args)?;
        }
        let after = state(&mcp_text(repo), name, self.entry(name).as_ref());
        Ok(json!({"name": name, "state": after.word()}))
    }

    /// `claude <args>` in `repo`: no shell, no input, output never read, this app's environment as it is.
    fn claude_run(&self, repo: &Path, args: &[String]) -> Result<(), Refusal> {
        let claude = self
            .claude()
            .ok_or((StatusCode::SERVICE_UNAVAILABLE, NO_CLAUDE))?;
        let mut child = Command::new(claude)
            .args(args)
            .current_dir(repo)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .process_group(0) // its own group: the limit kills what it started too
            .spawn()
            .map_err(|_| (StatusCode::BAD_GATEWAY, NOT_RUN))?;
        let deadline = Instant::now() + self.limit;
        loop {
            if let Ok(Some(ended)) = child.try_wait() {
                return if ended.success() {
                    Ok(())
                } else {
                    Err((StatusCode::BAD_GATEWAY, FAILED))
                };
            }
            if Instant::now() >= deadline {
                kill_group(&mut child);
                return Err((StatusCode::GATEWAY_TIMEOUT, TOO_SLOW));
            }
            std::thread::sleep(POLL);
        }
    }
}

/// What `.mcp.json` holds: `Ok(None)` when there is no file, `Err(())` when it is not a plain file (a link is never
/// followed), is too big, or cannot be read as text.
fn mcp_text(repo: &Path) -> Result<Option<String>, ()> {
    let path = repo.join(FILE);
    let meta = match std::fs::symlink_metadata(&path) {
        Ok(meta) => meta,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(()),
    };
    if !meta.file_type().is_file() || meta.len() > MAX_FILE {
        return Err(());
    }
    let mut text = String::new();
    std::fs::File::open(&path)
        .and_then(|f| f.take(MAX_FILE).read_to_string(&mut text))
        .map_err(|_| ())?;
    Ok(Some(text))
}

fn state(text: &Result<Option<String>, ()>, name: &str, want: Option<&Value>) -> Found {
    match text {
        Ok(text) => addons::found(text.as_deref(), name, want),
        Err(()) => Found::Unreadable,
    }
}

/// The folder of stored repo `repo_no` of `workspace` (never the orphan workspace); it must be a folder.
fn repo_folder(api: &Api, workspace: &str, repo_no: usize) -> Result<PathBuf, Refusal> {
    let failed = (StatusCode::INTERNAL_SERVER_ERROR, INTERNAL);
    let conn = store::open_checked(&(api.store_path)().map_err(|_| failed)?).map_err(|_| failed)?;
    let folder = workspaces::repo_at(&conn, workspace, repo_no)
        .map_err(|_| failed)?
        .map(PathBuf::from)
        .ok_or((StatusCode::NOT_FOUND, NO_REPO))?;
    if !folder.is_absolute() || !folder.is_dir() {
        return Err((StatusCode::NOT_FOUND, NO_REPO));
    }
    Ok(folder)
}

fn answer(outcome: Result<Result<Value, Refusal>, tokio::task::JoinError>) -> Response {
    match outcome {
        Ok(Ok(body)) => crate::api::respond(StatusCode::OK, &body),
        Ok(Err((status, text))) => crate::api::respond(status, &error_body(text)),
        Err(_) => fail(StatusCode::INTERNAL_SERVER_ERROR, INTERNAL),
    }
}

/// `GET /api/repos/addons?workspace=<name>&repo_no=<n>`.
pub(crate) async fn get(State(api): State<Api>, uri: Uri) -> Response {
    let q = Query::parse(uri.query().unwrap_or(""));
    let workspace = q
        .get("workspace")
        .filter(|v| !v.is_empty())
        .map(str::to_string);
    let repo_no = q.get("repo_no").and_then(parse_repo_no);
    let (Some(workspace), Some(repo_no)) = (workspace, repo_no) else {
        return fail(StatusCode::BAD_REQUEST, PICK);
    };
    answer(
        tokio::task::spawn_blocking(move || {
            let repo = repo_folder(&api, &workspace, repo_no)?;
            Ok(api.addons.list(&repo))
        })
        .await,
    )
}

/// `POST /api/repos/addons` `{workspace, repo_no, name, on, confirmed: true, by_hand?: true}` -> `{name, state}`.
pub(crate) async fn post(State(api): State<Api>, req: Request) -> Response {
    let body = match object(req, false).await {
        Ok(body) => body,
        Err(answer) => return answer,
    };
    let (workspace, repo_no, name, on, by_hand) = match fields(&body) {
        Ok(fields) => fields,
        Err(why) => return fail(StatusCode::BAD_REQUEST, why),
    };
    answer(
        tokio::task::spawn_blocking(move || {
            let repo = repo_folder(&api, &workspace, repo_no)?;
            api.addons.turn(&repo, name, on, by_hand)
        })
        .await,
    )
}

type Fields = (String, usize, &'static str, bool, bool);

fn fields(body: &Map<String, Value>) -> Result<Fields, &'static str> {
    const KEYS: [&str; 6] = ["workspace", "repo_no", "name", "on", "confirmed", "by_hand"];
    if body.keys().any(|k| !KEYS.contains(&k.as_str())) {
        return Err("unknown field");
    }
    let name = body
        .get("name")
        .and_then(Value::as_str)
        .and_then(addons::known)
        .ok_or(UNKNOWN)?
        .name;
    let Some(Value::String(workspace)) = body.get("workspace") else {
        return Err("workspace must be a string");
    };
    let repo_no = body
        .get("repo_no")
        .and_then(Value::as_u64)
        .and_then(|n| usize::try_from(n).ok())
        .ok_or("repo_no must be a whole number")?;
    let Some(Value::Bool(on)) = body.get("on") else {
        return Err("on must be true or false");
    };
    let by_hand = match body.get("by_hand") {
        None => false,
        Some(Value::Bool(b)) => *b,
        Some(_) => return Err("by_hand must be true or false"),
    };
    if body.get("confirmed") != Some(&Value::Bool(true)) {
        return Err(UNCONFIRMED);
    }
    Ok((workspace.clone(), repo_no, name, *on, by_hand))
}

/// Every test has a temp home, a store copy and a `PATH` of its own with a fake `claude`: the installed `claude`, the owner's
/// repos and Claude config are never used.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::server::router;
    use axum::Router;
    use axum::body::Body;
    use http_body_util::BodyExt;
    use std::collections::BTreeMap;
    use std::fs;
    use std::net::TcpListener;
    use std::os::unix::fs::PermissionsExt;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use tower::ServiceExt;

    const TOKEN: &str = "test-token";
    const PORT: u16 = 4244;
    const PATH: &str = "/api/repos/addons";
    /// The fake `claude`: keeps its arguments (NUL-split), standard input, folder and `CLAUDE_CONFIG_DIR` in `$D`, then does
    /// what the real one does to `.mcp.json` in its working folder (only that file), then runs the tail.
    const FAKE: &str = r#"printf '%s\0' "$@" > "$D/args"; cat > "$D/stdin"; pwd -P > "$D/cwd"
printf '%s' "${CLAUDE_CONFIG_DIR-unset}" > "$D/config_dir"
if [ "$2" = add-json ]; then printf '{"mcpServers": {"%s": %s}}' "$3" "$4" > .mcp.json
elif [ "$2" = remove ]; then printf '{"mcpServers": {}}' > .mcp.json; fi"#;

    struct Home {
        dir: PathBuf,
        repo: PathBuf,
        store: PathBuf,
        /// A port nothing listens on, unless `listen` holds it.
        ui: SocketAddr,
        listen: Option<TcpListener>,
    }

    impl Home {
        /// A temp home with a repo `my repo/-r` (a space and a leading `-`) in workspace `ws`, a fake `claude` in `pathdir`
        /// that ends with `tail`, a fake `easy-memory` in `~/.local/bin` when `memory`, and a `.claude` config folder.
        fn new(tail: &str, memory: bool) -> Home {
            static N: AtomicUsize = AtomicUsize::new(0);
            let n = N.fetch_add(1, Ordering::SeqCst);
            let dir = std::env::temp_dir().join(format!("ep-t175-{}-{n}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            let dir = dir.canonicalize().unwrap();
            let repo = dir.join("my repo/-r");
            fs::create_dir_all(repo.join(".claude/hooks")).unwrap();
            fs::write(repo.join(".claude/settings.json"), "{}").unwrap();
            fs::write(repo.join(".claude/settings.local.json"), "{}").unwrap();
            fs::create_dir_all(dir.join(".claude")).unwrap();
            fs::write(dir.join(".claude.json"), "{}").unwrap();
            fs::write(dir.join(".claude/settings.json"), "{}").unwrap();
            let store = dir.join("store.sqlite");
            fs::copy(
                Path::new(env!("CARGO_MANIFEST_DIR")).join("../../parity/store-v11.sqlite"),
                &store,
            )
            .unwrap();
            let conn = rusqlite::Connection::open(&store).unwrap();
            conn.execute("INSERT INTO workspaces (name) VALUES ('ws')", [])
                .unwrap();
            conn.execute(
                "INSERT INTO workspace_repos VALUES (?1, ?2)",
                rusqlite::params![conn.last_insert_rowid(), repo.display().to_string()],
            )
            .unwrap();
            let free = TcpListener::bind("127.0.0.1:0").unwrap();
            let ui = free.local_addr().unwrap();
            drop(free);
            let home = Home {
                dir,
                repo,
                store,
                ui,
                listen: None,
            };
            home.put("pathdir/claude", &format!("{FAKE}\n{tail}"));
            if memory {
                home.put(".local/bin/easy-memory", "exit 0");
            }
            home
        }

        fn put(&self, rel: &str, script: &str) -> PathBuf {
            let file = self.dir.join(rel);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            let d = self.dir.display();
            fs::write(&file, format!("#!/bin/sh\nD='{d}'\n{script}\n")).unwrap();
            fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).unwrap();
            file
        }

        /// easy-ui answers on its port.
        fn ui_up(&mut self) {
            let listen = TcpListener::bind("127.0.0.1:0").unwrap();
            self.ui = listen.local_addr().unwrap();
            self.listen = Some(listen);
        }

        fn addons(&self, limit: Duration) -> Addons {
            let search = format!("/nonexistent-t175::{}", self.dir.join("pathdir").display());
            Addons::new(Some(self.dir.clone()), Some(search.into()), self.ui, limit)
        }

        fn app_with(&self, addons: Addons) -> Router {
            let store = self.store.clone();
            let api = Api::new(move || Ok(store.clone()), || 0).with_addons(addons);
            router(TOKEN.into(), PORT, api)
        }

        fn app(&self) -> Router {
            self.app_with(self.addons(LIMIT))
        }

        fn args(&self) -> Option<Vec<String>> {
            let text = String::from_utf8(fs::read(self.dir.join("args")).ok()?).unwrap();
            Some(
                text.strip_suffix('\0')
                    .unwrap_or(&text)
                    .split('\0')
                    .map(str::to_string)
                    .collect(),
            )
        }

        fn ran(&self) -> bool {
            self.dir.join("args").exists()
        }

        fn forget_run(&self) {
            for kept in ["args", "stdin", "cwd", "config_dir"] {
                let _ = fs::remove_file(self.dir.join(kept));
            }
        }

        fn mcp(&self, text: &str) {
            fs::write(self.repo.join(FILE), text).unwrap();
        }

        /// Every file under the temp home but the fake's own records, with its bytes.
        fn files(&self) -> BTreeMap<PathBuf, Vec<u8>> {
            fn walk(dir: &Path, out: &mut BTreeMap<PathBuf, Vec<u8>>) {
                for entry in fs::read_dir(dir).unwrap().flatten() {
                    let path = entry.path();
                    if path.is_dir() {
                        walk(&path, out);
                    } else {
                        out.insert(path.clone(), fs::read(&path).unwrap_or_default());
                    }
                }
            }
            let mut out = BTreeMap::new();
            walk(&self.dir, &mut out);
            for kept in ["args", "stdin", "cwd", "config_dir"] {
                out.remove(&self.dir.join(kept));
            }
            out
        }

        fn memory_path(&self) -> String {
            self.dir
                .join(".local/bin/easy-memory")
                .display()
                .to_string()
        }
    }

    impl Drop for Home {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.dir);
        }
    }

    fn good(method: &str, uri: &str) -> axum::http::request::Builder {
        Request::builder()
            .method(method)
            .uri(uri)
            .header("content-type", "application/json")
            .header("host", format!("127.0.0.1:{PORT}"))
            .header("x-dashboard-token", TOKEN)
    }

    async fn send(app: &Router, request: axum::http::request::Builder, body: &str) -> (u16, Value) {
        let request = request.body(Body::from(body.to_string())).unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        let status = response.status().as_u16();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        (status, serde_json::from_slice(&bytes).unwrap_or_default())
    }

    async fn read(app: &Router) -> (u16, Value) {
        send(
            app,
            good("GET", &format!("{PATH}?workspace=ws&repo_no=0")),
            "",
        )
        .await
    }

    async fn turn(app: &Router, name: &str, on: bool) -> (u16, Value) {
        let body =
            json!({"workspace": "ws", "repo_no": 0, "name": name, "on": on, "confirmed": true});
        send(app, good("POST", PATH), &body.to_string()).await
    }

    fn addon<'a>(answer: &'a Value, name: &str) -> &'a Value {
        answer["addons"]
            .as_array()
            .unwrap()
            .iter()
            .find(|a| a["name"] == name)
            .unwrap()
    }

    #[tokio::test]
    async fn get_lists_the_two_add_ons_with_their_state_and_the_command_a_toggle_runs() {
        let mut home = Home::new("", true);
        home.ui_up();
        let (status, answer) = read(&home.app()).await;
        assert_eq!(status, 200, "{answer}");
        assert_eq!(answer["claude"], true);
        let names: Vec<&str> = answer["addons"]
            .as_array()
            .unwrap()
            .iter()
            .map(|a| a["name"].as_str().unwrap())
            .collect();
        assert_eq!(names, ["easy-ui", "easy-memory"]);
        let ui = addon(&answer, "easy-ui");
        assert_eq!(ui["state"], "off");
        assert_eq!(
            (ui["installed"].clone(), ui["running"].clone()),
            (json!(true), json!(true))
        );
        assert_eq!(ui["step"], Value::Null);
        assert_eq!(
            ui["command"],
            json!([
                "mcp",
                "add-json",
                "easy-ui",
                r#"{"type":"http","url":"http://localhost:8765/mcp"}"#,
                "--scope",
                "project"
            ])
        );
        assert!(ui["about"].as_str().unwrap().contains("browser"));
        let mem = addon(&answer, "easy-memory");
        assert_eq!(
            (mem["state"].clone(), mem["installed"].clone()),
            (json!("off"), json!(true))
        );
        let entry: Value = serde_json::from_str(mem["command"][3].as_str().unwrap()).unwrap();
        assert_eq!(
            entry,
            json!({"type": "stdio", "command": home.memory_path(), "args": ["serve"]})
        );
        assert!(!home.ran(), "reading runs nothing");
    }

    #[tokio::test]
    async fn not_installed_and_not_running_say_the_step_by_hand() {
        let home = Home::new("", false);
        let (_, answer) = read(&home.app()).await;
        let mem = addon(&answer, "easy-memory");
        assert_eq!(
            (mem["installed"].clone(), mem["command"].clone()),
            (json!(false), Value::Null)
        );
        assert!(mem["step"].as_str().unwrap().contains("~/.local/bin"));
        let ui = addon(&answer, "easy-ui");
        assert_eq!(ui["running"], false);
        assert!(ui["step"].as_str().unwrap().contains("container"));
        assert!(
            ui["command"].is_array(),
            "easy-ui can be turned on while it is not running"
        );
        // and On for a missing easy-memory runs nothing
        assert_eq!(
            turn(&home.app(), "easy-memory", true).await,
            (409, json!({"error": NOT_INSTALLED}))
        );
        assert!(!home.ran());
    }

    #[tokio::test]
    async fn on_and_off_run_the_project_scope_commands_in_the_repo_and_only_mcp_json_changes() {
        let mut home = Home::new("", true);
        home.ui_up();
        for name in ["easy-ui", "easy-memory"] {
            let before = home.files();
            let (status, answer) = turn(&home.app(), name, true).await;
            assert_eq!(
                (status, answer),
                (200, json!({"name": name, "state": "on"})),
                "{name}"
            );
            let args = home.args().unwrap();
            assert_eq!(&args[..3], ["mcp", "add-json", name]);
            assert_eq!(&args[4..], ["--scope", "project"]);
            assert_eq!(
                fs::read_to_string(home.dir.join("cwd")).unwrap().trim_end(),
                home.repo.display().to_string()
            );
            assert_eq!(fs::read(home.dir.join("stdin")).unwrap(), b"");
            let after = home.files();
            let changed: Vec<&PathBuf> = after
                .iter()
                .filter(|(path, bytes)| before.get(*path) != Some(bytes))
                .map(|(path, _)| path)
                .chain(before.keys().filter(|path| !after.contains_key(*path)))
                .collect();
            assert_eq!(
                changed,
                [&home.repo.join(FILE)],
                "{name}: only .mcp.json changed"
            );
            home.forget_run();

            let before = home.files();
            let (status, answer) = turn(&home.app(), name, false).await;
            assert_eq!(
                (status, answer),
                (200, json!({"name": name, "state": "off"})),
                "{name}"
            );
            assert_eq!(
                home.args().unwrap(),
                ["mcp", "remove", name, "--scope", "project"]
            );
            let after = home.files();
            let changed: Vec<&PathBuf> = after
                .iter()
                .filter(|(path, bytes)| before.get(*path) != Some(bytes))
                .map(|(path, _)| path)
                .collect();
            assert_eq!(changed, [&home.repo.join(FILE)], "{name}");
            home.forget_run();
        }
    }

    #[tokio::test]
    async fn the_app_environment_reaches_claude_unchanged_and_no_account_is_picked() {
        let home = Home::new("", true);
        let _ = turn(&home.app(), "easy-ui", true).await;
        let seen = fs::read_to_string(home.dir.join("config_dir")).unwrap();
        let want = std::env::var("CLAUDE_CONFIG_DIR").unwrap_or_else(|_| "unset".into());
        assert_eq!(seen, want);
    }

    #[tokio::test]
    async fn the_state_follows_mcp_json_and_an_entry_set_by_hand_needs_a_second_confirm() {
        let home = Home::new("", true);
        home.mcp(
            &json!({"mcpServers": {"easy-ui": {"type": "http", "url": "http://localhost:9/mcp"}}})
                .to_string(),
        );
        let (_, answer) = read(&home.app()).await;
        let ui = addon(&answer, "easy-ui");
        assert_eq!(ui["state"], "on_by_hand");
        assert_eq!(
            ui["command"],
            json!(["mcp", "remove", "easy-ui", "--scope", "project"])
        );
        assert_eq!(
            turn(&home.app(), "easy-ui", true).await,
            (409, json!({"error": BY_HAND_ON}))
        );
        assert_eq!(
            turn(&home.app(), "easy-ui", false).await,
            (409, json!({"error": BY_HAND_OFF}))
        );
        assert!(!home.ran());
        let body = json!({"workspace": "ws", "repo_no": 0, "name": "easy-ui", "on": false, "confirmed": true, "by_hand": true});
        let (status, answer) = send(&home.app(), good("POST", PATH), &body.to_string()).await;
        assert_eq!(
            (status, answer),
            (200, json!({"name": "easy-ui", "state": "off"}))
        );
        assert!(home.ran());
    }

    #[tokio::test]
    async fn an_unreadable_or_linked_mcp_json_is_shown_and_never_written() {
        let home = Home::new("", true);
        home.mcp("not json");
        let (_, answer) = read(&home.app()).await;
        assert_eq!(addon(&answer, "easy-ui")["state"], "unreadable");
        assert_eq!(addon(&answer, "easy-ui")["command"], Value::Null);
        assert_eq!(
            turn(&home.app(), "easy-ui", true).await,
            (409, json!({"error": UNREADABLE}))
        );
        // a link is never followed: claude would write through it
        fs::remove_file(home.repo.join(FILE)).unwrap();
        let elsewhere = home.dir.join("elsewhere.json");
        fs::write(&elsewhere, "{}").unwrap();
        std::os::unix::fs::symlink(&elsewhere, home.repo.join(FILE)).unwrap();
        let (_, answer) = read(&home.app()).await;
        assert_eq!(addon(&answer, "easy-ui")["state"], "unreadable");
        assert_eq!(
            turn(&home.app(), "easy-ui", true).await,
            (409, json!({"error": UNREADABLE}))
        );
        assert!(!home.ran());
        assert_eq!(fs::read(&elsewhere).unwrap(), b"{}");
    }

    #[tokio::test]
    async fn already_in_the_wanted_state_runs_nothing() {
        let home = Home::new("", true);
        assert_eq!(
            turn(&home.app(), "easy-ui", false).await,
            (200, json!({"name": "easy-ui", "state": "off"}))
        );
        home.mcp(
            &json!({"mcpServers": {"easy-ui": {"type": "http", "url": addons::UI_URL}}})
                .to_string(),
        );
        assert_eq!(
            turn(&home.app(), "easy-ui", true).await,
            (200, json!({"name": "easy-ui", "state": "on"}))
        );
        assert!(!home.ran());
    }

    #[tokio::test]
    async fn only_a_stored_workspace_repo_and_the_two_names_are_taken() {
        let home = Home::new("", true);
        let app = home.app();
        for query in [
            "",
            "?workspace=ws",
            "?repo_no=0",
            "?workspace=ws&repo_no=1",
            "?workspace=nope&repo_no=0",
            "?workspace=ws&repo_no=-1",
            "?workspace=orphan&repo_no=0",
        ] {
            let (status, _) = send(&app, good("GET", &format!("{PATH}{query}")), "").await;
            assert!(status == 400 || status == 404, "{query}: {status}");
        }
        let post = |body: Value| {
            let app = app.clone();
            async move { send(&app, good("POST", PATH), &body.to_string()).await }
        };
        let base = json!({"workspace": "ws", "repo_no": 0, "name": "easy-ui", "on": true, "confirmed": true});
        let with = |key: &str, value: Value| {
            let mut body = base.clone();
            body[key] = value;
            body
        };
        assert_eq!(
            post(with("name", json!("easy-verifier"))).await,
            (400, json!({"error": UNKNOWN}))
        );
        assert_eq!(
            post(with("name", json!("../easy-ui"))).await,
            (400, json!({"error": UNKNOWN}))
        );
        assert_eq!(
            post(with("confirmed", json!("true"))).await,
            (400, json!({"error": UNCONFIRMED}))
        );
        assert_eq!(
            post(with("repo_no", json!(5))).await,
            (404, json!({"error": NO_REPO}))
        );
        assert_eq!(
            post(with("workspace", json!("nope"))).await,
            (404, json!({"error": NO_REPO}))
        );
        assert_eq!(
            post(with("repo", json!("/tmp"))).await.0,
            400,
            "a folder is never taken"
        );
        assert_eq!(
            post(with("entry", json!({}))).await.0,
            400,
            "an entry is never taken"
        );
        assert_eq!(post(with("on", json!("yes"))).await.0, 400);
        assert_eq!(post(with("by_hand", json!(1))).await.0, 400);
        let mut no_name = base.clone();
        no_name.as_object_mut().unwrap().remove("name");
        assert_eq!(post(no_name).await, (400, json!({"error": UNKNOWN})));
        assert!(!home.ran(), "no refused call runs claude");
    }

    #[tokio::test]
    async fn the_guard_and_body_rules_cover_the_post() {
        let home = Home::new("", true);
        let app = home.app();
        let body = json!({"workspace": "ws", "repo_no": 0, "name": "easy-ui", "on": true, "confirmed": true}).to_string();
        let no_token = Request::builder()
            .method("POST")
            .uri(PATH)
            .header("content-type", "application/json")
            .header("host", format!("127.0.0.1:{PORT}"));
        assert_eq!(send(&app, no_token, &body).await.0, 403);
        let foreign = good("POST", PATH).header("origin", "http://evil.invalid");
        assert_eq!(send(&app, foreign, &body).await.0, 403);
        let plain = Request::builder()
            .method("POST")
            .uri(PATH)
            .header("content-type", "text/plain")
            .header("host", format!("127.0.0.1:{PORT}"))
            .header("x-dashboard-token", TOKEN);
        assert_eq!(send(&app, plain, &body).await.0, 415);
        assert_eq!(send(&app, good("POST", PATH), "[]").await.0, 400);
        assert_eq!(
            send(&app, good("POST", PATH), &"x".repeat(2 << 20)).await.0,
            413
        );
        assert!(!home.ran());
    }

    #[tokio::test]
    async fn a_failed_slow_or_missing_claude_is_a_clear_error() {
        let home = Home::new("exit 3", true);
        assert_eq!(
            turn(&home.app(), "easy-ui", true).await,
            (502, json!({"error": FAILED}))
        );
        let slow = Home::new("sleep 5", true);
        let started = Instant::now();
        let app = slow.app_with(slow.addons(Duration::from_millis(300)));
        assert_eq!(
            turn(&app, "easy-ui", true).await,
            (504, json!({"error": TOO_SLOW}))
        );
        assert!(started.elapsed() < Duration::from_secs(4));
        let bare = Home::new("", true);
        fs::remove_file(bare.dir.join("pathdir/claude")).unwrap();
        assert_eq!(
            turn(&bare.app(), "easy-ui", true).await,
            (503, json!({"error": NO_CLAUDE}))
        );
        let (_, answer) = read(&bare.app()).await;
        assert_eq!(answer["claude"], false);
    }

    #[test]
    fn easy_memory_is_looked_for_on_path_then_in_cargo_bin_then_in_local_bin() {
        let home = Home::new("", false);
        let a = home.addons(LIMIT);
        assert_eq!(a.memory(), None);
        let local = home.put(".local/bin/easy-memory", "");
        assert_eq!(a.memory(), Some(local));
        let cargo = home.put(".cargo/bin/easy-memory", "");
        assert_eq!(a.memory(), Some(cargo));
        let on_path = home.put("pathdir/easy-memory", "");
        assert_eq!(a.memory(), Some(on_path));
    }
}
