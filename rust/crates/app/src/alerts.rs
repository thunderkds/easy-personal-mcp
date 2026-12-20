//! Watch 3 (T074, FR-097): the alert engine. Every [`TICK`] one thread (a [`Sampler`], `sampler.rs`; the first look is the first tick, never part of the start) reads the live tail's
//! snapshot, the newest machine sample and the newest plan-limit round, and raises an *alert* once per state change:
//! a session *waiting for you* or *failing* (re-armed when the session leaves the state), a session at *your turn* (T096:
//! only once the state held [`YOUR_TURN_HOLD`] on the monotonic clock, counted from the first look that saw it; re-armed
//! when the session leaves the state), a plan limit at or above 90 %
//! per account and window, disk or RAM at or above 90 % used (each re-armed below 85 %), a battery at or below 15 % and
//! not charging (re-armed at 20 % or more, or charging). A measure with no data changes nothing.
//!
//! An alert is kept in a list of the last [`KEEP`] (`GET /api/alerts`), always, and goes to the desktop through a
//! [`Notifier`] unless the alerts are paused. At most one popup per [`POPUP_GAP`] of monotonic time (a clock jump makes
//! no burst); what is raised meanwhile is summarised in the next popup ("3 sessions waiting"). Pausing stops popups and
//! drops what waits for one; it never stops the state or the list. Nothing is written to disk or to the store.
//!
//! A text names only the state, the tool name, the project folder name, the short session id (8 characters), or the
//! measure and its number (NFR-002). It is built from fixed keys of the snapshot, never from a message, a tool input or
//! an output, and every free piece passes the secret check of the core (`ingest::secret::is_secret`). The real notifier
//! calls `org.freedesktop.Notifications.Notify` on the session D-Bus (NFR-001) and fails soft.

use crate::sampler::{History, Sampler};
use easy_personal_core::clock::now_micros;
use easy_personal_core::ingest::secret::is_secret;
use easy_personal_core::limits_watch::Round;
use easy_personal_core::machine::Sample;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

/// Alerts kept for `GET /api/alerts`.
pub(crate) const KEEP: usize = 50;
/// The engine looks every this long.
const TICK: Duration = Duration::from_secs(5);
/// The least time between two popups.
const POPUP_GAP: Duration = Duration::from_secs(10);
/// A session in the state *your turn* raises its alert only after this long (T096): an owner who answers at once sees no popup.
const YOUR_TURN_HOLD: Duration = Duration::from_secs(60);
/// A measure at or above this percent raises an alert.
pub(crate) const HIGH: f64 = 90.0;
/// A measure below this percent re-arms it.
const REARM_HIGH: f64 = 85.0;
/// A battery at or below this percent (and not charging) raises an alert.
pub(crate) const LOW_BATTERY: u8 = 15;
/// A battery at or above this percent re-arms it.
const REARM_BATTERY: u8 = 20;
const SHORT_ID: usize = 8;
/// T191: pace looks at the plan-limit readings of this last stretch (seconds).
const PACE_SPAN_S: i64 = 30 * 60;
/// T191: pace needs readings that span at least this long (seconds).
const PACE_MIN_SPAN_S: i64 = 10 * 60;
/// T191: pace speaks only from this use on (percent), and only below [`HIGH`], where the plan limit alert speaks.
const PACE_FROM: f64 = 50.0;
/// T191 review P2-2: the status line writes whole percents, so pace needs at least this rise (points) over its
/// readings: one 1-point step is not a climb.
const PACE_MIN_RISE: f64 = 3.0;
/// T191: a reading this many points under the one before is a reset: the readings before it are dropped.
const RESET_DROP: f64 = 20.0;
/// T191: with no reset time, a window warns when full within this long (seconds): 5-hour, 7-day.
const PACE_NO_RESET_S: [f64; 2] = [3600.0, 86400.0];
/// T191: a live session raises a runaway alert at each this many tool calls.
pub(crate) const RUNAWAY_STEP: i64 = 1_000;
/// T191: a session gone from the snapshot this long (seconds) is forgotten by the runaway check.
const RUNAWAY_FORGET_S: i64 = 3600;
const PIECE_MAX: usize = 64;

/// One alert: what `GET /api/alerts` lists.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Alert {
    /// Seconds since the epoch (UTC).
    pub t: i64,
    /// `session_waiting`, `session_failing`, `session_your_turn`, `session_runaway`, `plan_limit`, `limit_pace`,
    /// `disk`, `ram` or `battery`.
    pub kind: &'static str,
    pub text: String,
    pub account: Option<i64>,
    /// The short session id.
    pub session: Option<String>,
    /// The full session id a click on this alert's popup opens (T096). Kept in memory for the popup only: never in
    /// [`Alert::json`], a row or a log.
    pub open: Option<String>,
}

impl Alert {
    fn json(&self) -> Value {
        json!({ "t": self.t, "kind": self.kind, "text": self.text, "account": self.account, "session": self.session })
    }
}

/// What the route reads and the engine writes: the last [`KEEP`] alerts, and whether popups are paused (in memory only).
#[derive(Default)]
pub(crate) struct Shared {
    list: Mutex<VecDeque<Alert>>,
    paused: AtomicBool,
}

impl Shared {
    pub(crate) fn paused(&self) -> bool {
        self.paused.load(Ordering::Relaxed)
    }

    pub(crate) fn set_paused(&self, paused: bool) {
        self.paused.store(paused, Ordering::Relaxed);
    }

    fn push(&self, alert: Alert) {
        let mut list = self.list.lock().unwrap_or_else(PoisonError::into_inner);
        if list.len() == KEEP {
            list.pop_front();
        }
        list.push_back(alert);
    }

    /// The newest `n` alerts, newest first (a copy: the lock is let go before the caller builds anything).
    #[cfg_attr(not(feature = "window"), allow(dead_code))]
    pub(crate) fn recent(&self, n: usize) -> Vec<Alert> {
        let list = self.list.lock().unwrap_or_else(PoisonError::into_inner);
        list.iter().rev().take(n).cloned().collect()
    }

    /// `{alerts: [...newest first], paused}`.
    pub(crate) fn json(&self) -> Value {
        let list = self.list.lock().unwrap_or_else(PoisonError::into_inner);
        json!({
            "alerts": list.iter().rev().map(Alert::json).collect::<Vec<_>>(),
            "paused": self.paused(),
        })
    }
}

/// Shows a desktop popup. It never fails the caller. `open` is the session a click on the popup opens: the full id of
/// the one session a popup for a single alert is about, `None` for a popup that sums several alerts or names no session.
pub(crate) trait Notifier: Send {
    fn notify(&mut self, summary: &str, body: &str, open: Option<&str>);
}

/// The engine's state: which alerts are tripped (so they raise once), and the popups that wait.
pub(crate) struct Engine {
    shared: Arc<Shared>,
    notifier: Box<dyn Notifier>,
    /// Measure keys (`disk`, `ram`, `battery`, `limit:<account>:5h`) that raised and are not re-armed yet.
    tripped: HashSet<String>,
    /// The (session id, state) pairs seen on the last tick.
    sessions_on: HashSet<(String, &'static str)>,
    /// The sessions in the state *your turn* on the last tick: when the first look saw it (monotonic) and whether its
    /// alert was raised. A session that leaves the state is dropped, so its timer starts again.
    turns: HashMap<String, (Instant, bool)>,
    waiting: Vec<Alert>,
    last_popup: Option<Instant>,
    /// T191: per `pace:<account>:<window>`, the readings of the last [`PACE_SPAN_S`]: (round time, percent).
    pace: HashMap<String, VecDeque<(i64, f64)>>,
    /// T191: per full session id, the highest thousand of tool calls told and when the session was last seen.
    runaway: HashMap<String, (i64, i64)>,
    /// T191 review (T192 P2-1): whether a live snapshot was looked at yet. The first look records the sessions already past
    /// a thousand tool calls without an alert, so a start of the app raises no burst of old runaways.
    live_seen: bool,
    /// T192: the herdr sink, when herdr is installed and not turned off.
    herdr: Option<crate::herdr::Sink>,
}

/// Raise-once with hysteresis. Returns true when `trigger` holds and the key was armed. A tripped key is re-armed
/// only when `rearm` holds; between the two the state stays.
fn cross(tripped: &mut HashSet<String>, key: &str, trigger: bool, rearm: bool) -> bool {
    if tripped.contains(key) {
        if rearm {
            tripped.remove(key);
        }
        false
    } else if trigger {
        tripped.insert(key.to_string());
        true
    } else {
        false
    }
}

pub(crate) fn pct(used: Option<u64>, total: Option<u64>) -> Option<f64> {
    match (used, total) {
        (Some(u), Some(t)) if t > 0 => Some(u as f64 * 100.0 / t as f64),
        _ => None,
    }
}

/// A piece of free text for a notification: control characters and the markup characters of the notification body
/// (`<`, `>`, `&`) dropped, cut to [`PIECE_MAX`] characters; `None` when empty or secret-looking.
pub(crate) fn clean(text: &str) -> Option<String> {
    let kept: String = text
        .chars()
        .filter(|c| !c.is_control() && !matches!(c, '<' | '>' | '&'))
        .take(PIECE_MAX)
        .collect();
    let kept = kept.trim().to_string();
    (!kept.is_empty() && !is_secret(kept.as_bytes()) && !is_secret(text.as_bytes())).then_some(kept)
}

/// A tool name or session id as the live tail labels it: `^[A-Za-z0-9][A-Za-z0-9:._-]{0,63}$` and not secret-looking.
fn safe(text: &str) -> Option<String> {
    let ok = text
        .bytes()
        .next()
        .is_some_and(|b| b.is_ascii_alphanumeric())
        && text.len() <= PIECE_MAX
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b":._-".contains(&b));
    (ok && !is_secret(text.as_bytes())).then(|| text.to_string())
}

/// The first [`SHORT_ID`] characters of a session id that is a safe label; `None` otherwise.
pub(crate) fn short_id(id: &str) -> Option<String> {
    safe(id).map(|s| s.chars().take(SHORT_ID).collect())
}

fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

impl Engine {
    pub(crate) fn new(shared: Arc<Shared>, notifier: Box<dyn Notifier>) -> Engine {
        Engine {
            shared,
            notifier,
            tripped: HashSet::new(),
            sessions_on: HashSet::new(),
            turns: HashMap::new(),
            waiting: Vec::new(),
            last_popup: None,
            pace: HashMap::new(),
            runaway: HashMap::new(),
            live_seen: false,
            herdr: None,
        }
    }

    /// T192: the engine with a herdr sink (`None`: no sink).
    pub(crate) fn with_herdr(mut self, sink: Option<crate::herdr::Sink>) -> Engine {
        self.herdr = sink;
        self
    }

    /// One look. `now` is seconds since the epoch (shown in the list); `at` is monotonic (spaces the popups). `live` is a
    /// snapshot of the live tail; a missing input leaves its alerts as they are.
    pub(crate) fn tick(
        &mut self,
        now: i64,
        at: Instant,
        live: Option<&Value>,
        machine: Option<&Sample>,
        limits: Option<&Round>,
    ) {
        let mut raised = Vec::new();
        if let Some(live) = live {
            self.sessions(now, at, live, &mut raised);
        }
        if let Some(sample) = machine {
            self.machine(now, sample, &mut raised);
        }
        if let Some(round) = limits
            && let Some(rows) = round.rows.as_ref()
        {
            self.limits(now, rows, &mut raised);
            let active = live.and_then(|l| l["sessions"].as_array()).map(Vec::len);
            self.pace(now, round.t, rows, active, &mut raised);
        }
        let paused = self.shared.paused();
        if let Some(sink) = self.herdr.as_mut() {
            if !paused {
                raised.iter().for_each(|a| sink.alert(a));
            }
            sink.refresh(now, limits.and_then(|r| r.rows.as_deref()), live);
        }
        for alert in raised {
            if !paused {
                self.waiting.push(alert.clone());
            }
            self.shared.push(alert);
        }
        if paused {
            self.waiting.clear();
        } else if !self.waiting.is_empty()
            && self
                .last_popup
                .is_none_or(|last| at.saturating_duration_since(last) >= POPUP_GAP)
        {
            let (summary, body) = popup(&self.waiting);
            let open = match self.waiting.as_slice() {
                [one] => one.open.clone(),
                _ => None,
            };
            self.waiting.clear();
            self.last_popup = Some(at);
            self.notifier.notify(summary, &body, open.as_deref());
        }
    }

    fn sessions(&mut self, now: i64, at: Instant, live: &Value, raised: &mut Vec<Alert>) {
        let mut on = HashSet::new();
        let mut turns = HashMap::new();
        let mut found = Vec::new();
        for s in live["sessions"].as_array().into_iter().flatten() {
            // the full id keys the state; only a safe short form is ever shown
            let Some(full) = s["session_id"].as_str() else {
                continue;
            };
            let id = short_id(full);
            let project = s["project"].as_str().and_then(clean);
            if let Some(calls) = s["tool_calls"].as_i64() {
                let step = calls / RUNAWAY_STEP;
                let told = self.runaway.get(full).map_or(0, |&(told, _)| told);
                if self.live_seen && step >= 1 && step > told {
                    let who = id
                        .as_ref()
                        .map_or("A session".to_string(), |id| format!("Session {id}"));
                    let place = project
                        .as_ref()
                        .map(|p| format!(" in {p}"))
                        .unwrap_or_default();
                    found.push(Alert {
                        t: now,
                        kind: "session_runaway",
                        text: format!("{who}{place}: {} tool calls", thousands(calls)),
                        account: None,
                        session: id.clone(),
                        open: Some(full.to_string()),
                    });
                }
                self.runaway.insert(full.to_string(), (told.max(step), now));
            }
            for a in s["attention"].as_array().into_iter().flatten() {
                let (state, kind, head) = match a["state"].as_str() {
                    Some("waiting") => ("waiting", "session_waiting", "Waiting for you"),
                    Some("failing") => ("failing", "session_failing", "Failing"),
                    Some("your_turn") => {
                        // told once the state held YOUR_TURN_HOLD on the monotonic clock, counted from the first look
                        // that saw it (never from the record time of the state)
                        let (first, mut told) = turns
                            .get(full)
                            .or_else(|| self.turns.get(full))
                            .copied()
                            .unwrap_or((at, false));
                        if !told && at.saturating_duration_since(first) >= YOUR_TURN_HOLD {
                            told = true;
                            let mut parts = vec!["Your turn".to_string()];
                            parts.extend(project.as_ref().map(|p| format!("project {p}")));
                            parts.extend(id.as_ref().map(|id| format!("session {id}")));
                            found.push(Alert {
                                t: now,
                                kind: "session_your_turn",
                                text: parts.join(", "),
                                account: None,
                                session: id.clone(),
                                open: Some(full.to_string()),
                            });
                        }
                        turns.insert(full.to_string(), (first, told));
                        continue;
                    }
                    _ => continue,
                };
                let key = (full.to_string(), state);
                if !self.sessions_on.contains(&key) && !on.contains(&key) {
                    let mut parts = vec![head.to_string()];
                    parts.extend(a["tool"].as_str().and_then(safe));
                    parts.extend(project.as_ref().map(|p| format!("project {p}")));
                    parts.extend(id.as_ref().map(|id| format!("session {id}")));
                    found.push(Alert {
                        t: now,
                        kind,
                        text: parts.join(", "),
                        account: None,
                        session: id.clone(),
                        open: Some(full.to_string()),
                    });
                }
                on.insert(key);
            }
        }
        self.sessions_on = on;
        self.turns = turns;
        self.runaway
            .retain(|_, &mut (_, seen)| now - seen <= RUNAWAY_FORGET_S);
        self.live_seen = true;
        raised.extend(found);
    }

    fn machine(&mut self, now: i64, s: &Sample, raised: &mut Vec<Alert>) {
        let mut raise = |kind, text: String| {
            raised.push(Alert {
                t: now,
                kind,
                text,
                account: None,
                session: None,
                open: None,
            });
        };
        for (kind, label, value) in [
            ("disk", "Disk", pct(s.disk_used, s.disk_total)),
            ("ram", "RAM", pct(s.ram_used, s.ram_total)),
        ] {
            if let Some(v) = value
                && cross(&mut self.tripped, kind, v >= HIGH, v < REARM_HIGH)
            {
                raise(kind, format!("{label} {:.0} % used", v));
            }
        }
        if let Some(b) = s.battery_pct {
            let off_charger = s.charging == Some(false);
            let trigger = b <= LOW_BATTERY && off_charger;
            let rearm = b >= REARM_BATTERY || s.charging == Some(true);
            if cross(&mut self.tripped, "battery", trigger, rearm) {
                raise("battery", format!("Battery {b} %, not charging"));
            }
        }
    }

    /// T191: the limit pace. Per account and window, the readings of the last [`PACE_SPAN_S`] (one per round, the
    /// round's own time). A pace alert is raised once when the use is at least [`PACE_FROM`] and under [`HIGH`] and the
    /// line through the readings reaches 100 % before the window resets (no reset time: within [`PACE_NO_RESET_S`]); it
    /// re-arms when that no longer holds or the use drops under [`PACE_FROM`]. A window with no reading changes nothing.
    fn pace(
        &mut self,
        now: i64,
        at: i64,
        rows: &[easy_personal_core::accounts::LimitPercents],
        active: Option<usize>,
        raised: &mut Vec<Alert>,
    ) {
        for row in rows {
            for (i, (window, label, value, resets)) in [
                ("5h", "5-hour", row.five_h_pct, row.five_h_resets),
                ("7d", "7-day", row.seven_d_pct, row.seven_d_resets),
            ]
            .into_iter()
            .enumerate()
            {
                let Some(v) = value else { continue };
                let key = format!("pace:{}:{window}", row.id);
                let readings = self.pace.entry(key.clone()).or_default();
                if readings.back().is_none_or(|&(t, _)| at > t) {
                    if readings.back().is_some_and(|&(_, p)| p - v >= RESET_DROP) {
                        readings.clear();
                    }
                    readings.push_back((at, v));
                    while readings.front().is_some_and(|&(t, _)| at - t > PACE_SPAN_S) {
                        readings.pop_front();
                    }
                }
                let full = full_in(readings);
                let reset_in = resets.map(|r| r - at as f64);
                let before = full.is_some_and(|f| f < reset_in.unwrap_or(PACE_NO_RESET_S[i]));
                let trigger = before && (PACE_FROM..HIGH).contains(&v);
                if cross(&mut self.tripped, &key, trigger, !before || v < PACE_FROM)
                    && let Some(full) = full
                {
                    let reset = reset_in
                        .map(|r| format!(", resets in {}", span(r)))
                        .unwrap_or_default();
                    let mut who = vec![format!("account {}", row.id)];
                    who.extend(
                        active.map(|n| format!("{} active", plural(n, "session", "sessions"))),
                    );
                    raised.push(Alert {
                        t: now,
                        kind: "limit_pace",
                        text: format!(
                            "{label} limit at {v:.0} %: full in about {} at this pace{reset} ({})",
                            span(full),
                            who.join(", ")
                        ),
                        account: Some(row.id),
                        session: None,
                        open: None,
                    });
                }
            }
        }
    }

    fn limits(
        &mut self,
        now: i64,
        rows: &[easy_personal_core::accounts::LimitPercents],
        raised: &mut Vec<Alert>,
    ) {
        for row in rows {
            for (window, label, value) in [
                ("5h", "5-hour", row.five_h_pct),
                ("7d", "7-day", row.seven_d_pct),
            ] {
                let Some(v) = value else { continue };
                let key = format!("limit:{}:{window}", row.id);
                if cross(&mut self.tripped, &key, v >= HIGH, v < REARM_HIGH) {
                    raised.push(Alert {
                        t: now,
                        kind: "plan_limit",
                        text: format!("Plan limit {label} at {v:.0} % (account {})", row.id),
                        account: Some(row.id),
                        session: None,
                        open: None,
                    });
                }
            }
        }
    }
}

/// T191: when a window is full at the pace of `readings` (seconds from the last one), by a least-squares line over
/// them. `None` with readings that span less than [`PACE_MIN_SPAN_S`] or a line that does not rise.
fn full_in(readings: &VecDeque<(i64, f64)>) -> Option<f64> {
    let (&(first, from), &(last, used)) = (readings.front()?, readings.back()?);
    if last - first < PACE_MIN_SPAN_S || used - from < PACE_MIN_RISE {
        return None;
    }
    let n = readings.len() as f64;
    let mean_t = readings
        .iter()
        .map(|&(t, _)| (t - first) as f64)
        .sum::<f64>()
        / n;
    let mean_p = readings.iter().map(|&(_, p)| p).sum::<f64>() / n;
    let (mut num, mut den) = (0.0, 0.0);
    for &(t, p) in readings {
        let dt = (t - first) as f64 - mean_t;
        num += dt * (p - mean_p);
        den += dt * dt;
    }
    let slope = num / den; // percent per second
    (den > 0.0 && slope > 0.0).then(|| (100.0 - used).max(0.0) / slope)
}

/// T191: a span of seconds in words: `38 min`, `3 h 2 min`, `2 d 5 h`.
fn span(seconds: f64) -> String {
    let minutes = (seconds / 60.0).round().max(0.0) as i64;
    match minutes {
        m if m < 90 => format!("{m} min"),
        m if m < 48 * 60 => format!("{} h {} min", m / 60, m % 60),
        m => format!("{} d {} h", m / (24 * 60), m % (24 * 60) / 60),
    }
}

/// `1234567` -> `1,234,567`.
fn thousands(n: i64) -> String {
    let digits = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0 { format!("-{out}") } else { out }
}

/// The popup for what waits: the text of one alert, or a count per group for several.
fn popup(waiting: &[Alert]) -> (&'static str, String) {
    const TITLE: &str = "Easy Personal";
    if let [one] = waiting {
        return (TITLE, one.text.clone());
    }
    let mut counts: BTreeMap<u8, usize> = BTreeMap::new();
    for a in waiting {
        let group = match a.kind {
            "session_waiting" => 0,
            "session_failing" => 1,
            "session_your_turn" => 2,
            "plan_limit" => 3,
            "limit_pace" => 4,
            "session_runaway" => 5,
            _ => 6,
        };
        *counts.entry(group).or_default() += 1;
    }
    let parts: Vec<String> = counts
        .into_iter()
        .map(|(group, n)| match group {
            0 => format!("{} waiting", plural(n, "session", "sessions")),
            1 => format!("{} failing", plural(n, "session", "sessions")),
            2 => format!("{} for your turn", plural(n, "session", "sessions")),
            3 => plural(n, "plan limit alert", "plan limit alerts"),
            4 => plural(n, "pace alert", "pace alerts"),
            5 => plural(n, "runaway session", "runaway sessions"),
            _ => plural(n, "machine alert", "machine alerts"),
        })
        .collect();
    (TITLE, parts.join(", "))
}

/// Where a click on a popup goes: the session to open, or `None` for the Live view alone.
pub(crate) type Clicks = std::sync::mpsc::Sender<Option<String>>;

/// The real notifier: `org.freedesktop.Notifications.Notify` on the session D-Bus. A failure (no session bus, no
/// notification service, a service that does not answer) costs one log line, the first time; later ones are silent.
///
/// The calls are made by one thread of its own (`easy-personal-notify`, started by the first popup), which keeps one
/// connection: a service sends `ActionInvoked` to the process that called `Notify`, so a connection dropped after each
/// call could never hear a click. With [`DBusNotifier::with_clicks`] and a service that lists the capability `actions`,
/// each popup carries one default action (`["default", "Open"]`) and a click on a popup this process sent is passed to
/// `clicks`. Without clicks (`serve`, `app`) no action is offered and no signal is listened for.
pub(crate) struct DBusNotifier {
    warned: bool,
    /// A bus address to use instead of the session bus (a test points it at a private bus or at a socket that is not there).
    address: Option<String>,
    clicks: Option<Clicks>,
    worker: Option<tokio::sync::mpsc::UnboundedSender<Command>>,
}

impl DBusNotifier {
    pub(crate) fn new() -> DBusNotifier {
        DBusNotifier {
            warned: false,
            address: None,
            clicks: None,
            worker: None,
        }
    }

    /// The `tray` command's notifier: a click on a popup is sent to `clicks`.
    #[cfg_attr(not(feature = "window"), allow(dead_code))]
    pub(crate) fn with_clicks(mut self, clicks: Clicks) -> DBusNotifier {
        self.clicks = Some(clicks);
        self
    }
}

/// How long one `Notify` call may take (it also bounds how long `Running::stop` can wait for this thread).
const NOTIFY_WAIT: Duration = Duration::from_secs(3);

/// The `Notify` arguments: app name, replaces id, app icon, summary, body, actions, hints, expire (ms).
type NotifyArgs<'a> = (
    &'static str,
    u32,
    &'static str,
    &'a str,
    &'a str,
    Vec<&'a str>,
    std::collections::HashMap<&'static str, zbus::zvariant::Value<'a>>,
    i32,
);

/// The `Notify` call's arguments. The app icon is the theme name the package installs; the `desktop-entry` hint lets the
/// shell tie the popup to `easy-personal.desktop`. `actions` is `["default", "Open"]` when clicks are heard, else empty.
fn notify_args<'a>(summary: &'a str, body: &'a str, actions: Vec<&'a str>) -> NotifyArgs<'a> {
    (
        "easy-personal",
        0,
        "easy-personal",
        summary,
        body,
        actions,
        std::collections::HashMap::from([(
            "desktop-entry",
            zbus::zvariant::Value::from("easy-personal"),
        )]),
        10_000,
    )
}

const SERVICE: &str = "org.freedesktop.Notifications";
const OBJECT: &str = "/org/freedesktop/Notifications";

/// One popup for the notifier thread, and where it answers.
struct Command {
    summary: String,
    body: String,
    open: Option<String>,
    reply: std::sync::mpsc::SyncSender<Result<(), String>>,
}

/// The popups this process sent, the last [`KEEP`]: (notification id, the service's bus name, the session its click
/// opens). The bus name is the service that answered `Notify`: a signal from any other sender is not a click.
#[derive(Default)]
struct Sent(VecDeque<(u32, String, Option<String>)>);

impl Sent {
    fn add(&mut self, id: u32, from: &str, open: Option<String>) {
        self.0.retain(|(i, f, _)| !(*i == id && f == from)); // an id the service reuses
        if self.0.len() == KEEP {
            self.0.pop_front();
        }
        self.0.push_back((id, from.to_string(), open));
    }

    /// For `ActionInvoked(id, key)` from `from`: `Some(session to open)` when it is the default action of a popup this
    /// process sent; `None` for another key, another id or another sender.
    fn clicked(&self, id: u32, from: &str, key: &str) -> Option<Option<String>> {
        if key != "default" {
            return None;
        }
        self.0
            .iter()
            .find(|(i, f, _)| *i == id && f == from)
            .map(|(_, _, open)| open.clone())
    }

    /// `NotificationClosed(id)`: the popup is gone, so is what is kept of it.
    fn closed(&mut self, id: u32, from: &str) {
        self.0.retain(|(i, f, _)| !(*i == id && f == from));
    }
}

/// An open connection to the service, and the signals it sends (`None` when no action is offered).
struct Link {
    connection: zbus::Connection,
    signals: Option<zbus::MessageStream>,
}

async fn connect(address: Option<&str>, listen: bool) -> Result<Link, String> {
    let connection = match address {
        Some(address) => zbus::connection::Builder::address(address)
            .map_err(|_| "no session bus")?
            .build()
            .await
            .map_err(|_| "no session bus")?,
        None => zbus::Connection::session()
            .await
            .map_err(|_| "no session bus")?,
    };
    let mut signals = None;
    if listen {
        let capabilities = connection
            .call_method(Some(SERVICE), OBJECT, Some(SERVICE), "GetCapabilities", &())
            .await
            .ok()
            .and_then(|reply| reply.body().deserialize::<Vec<String>>().ok())
            .unwrap_or_default();
        if capabilities.iter().any(|c| c == "actions") {
            let rule = zbus::MatchRule::builder()
                .msg_type(zbus::message::Type::Signal)
                .interface(SERVICE)
                .and_then(|b| b.path(OBJECT))
                .map(|b| b.build());
            if let Ok(rule) = rule {
                signals = zbus::MessageStream::for_match_rule(rule, &connection, None)
                    .await
                    .ok();
            }
        }
    }
    Ok(Link {
        connection,
        signals,
    })
}

/// `Notify` on `link` (made first when there is none), with the default action when the link listens for clicks.
async fn deliver(
    address: Option<&str>,
    listen: bool,
    link: &mut Option<Link>,
    sent: &mut Sent,
    command: &Command,
) -> Result<(), String> {
    if link.is_none() {
        *link = Some(connect(address, listen).await?);
    }
    let Some(open) = link.as_ref() else {
        return Err("no session bus".into());
    };
    let actions: Vec<&str> = if open.signals.is_some() {
        vec!["default", "Open"]
    } else {
        Vec::new()
    };
    let reply = open
        .connection
        .call_method(
            Some(SERVICE),
            OBJECT,
            Some(SERVICE),
            "Notify",
            &notify_args(command.summary.as_str(), command.body.as_str(), actions),
        )
        .await;
    match reply {
        Ok(reply) => {
            if open.signals.is_some()
                && let Ok(id) = reply.body().deserialize::<u32>()
            {
                let from = reply.header().sender().map(|s| s.to_string());
                sent.add(id, from.as_deref().unwrap_or(""), command.open.clone());
            }
            Ok(())
        }
        Err(_) => {
            *link = None; // the service went away: the next popup connects again
            Err("the notification service did not take it".into())
        }
    }
}

/// The next signal of the link; never ready when there is none to listen to. `None` when the connection ended.
async fn heard(link: &mut Option<Link>) -> Option<zbus::Message> {
    use zbus::export::futures_util::StreamExt;
    match link.as_mut().and_then(|l| l.signals.as_mut()) {
        None => std::future::pending().await,
        Some(signals) => loop {
            match signals.next().await {
                Some(Ok(message)) => return Some(message),
                Some(Err(_)) => {}
                None => return None,
            }
        },
    }
}

/// A click: `ActionInvoked(id, "default")` for a popup this process sent goes to `clicks`; `NotificationClosed` forgets it.
fn on_signal(message: &zbus::Message, sent: &mut Sent, clicks: &Clicks) {
    let header = message.header();
    let from = header.sender().map(|s| s.to_string()).unwrap_or_default();
    match header.member().map(|m| m.as_str()) {
        Some("ActionInvoked") => {
            if let Ok((id, key)) = message.body().deserialize::<(u32, String)>()
                && let Some(open) = sent.clicked(id, &from, &key)
            {
                let _ = clicks.send(open);
            }
        }
        Some("NotificationClosed") => {
            if let Ok((id, _reason)) = message.body().deserialize::<(u32, u32)>() {
                sent.closed(id, &from);
            }
        }
        _ => {}
    }
}

/// The notifier thread: one connection, the popups it is given one at a time (each bounded by [`NOTIFY_WAIT`]), and the
/// clicks it hears between them. Ends when the notifier is dropped.
fn work(
    address: Option<String>,
    clicks: Option<Clicks>,
    mut commands: tokio::sync::mpsc::UnboundedReceiver<Command>,
) {
    let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    else {
        return; // the commands are dropped: each popup is told "no answer"
    };
    runtime.block_on(async {
        let (mut link, mut sent) = (None, Sent::default());
        loop {
            // the futures end with this statement, so the arms below may use `link` again
            let event = tokio::select! {
                command = commands.recv() => Event::Popup(command),
                message = heard(&mut link) => Event::Signal(message),
            };
            match event {
                Event::Popup(None) => return,
                Event::Popup(Some(command)) => {
                    let call = deliver(
                        address.as_deref(),
                        clicks.is_some(),
                        &mut link,
                        &mut sent,
                        &command,
                    );
                    let result = match tokio::time::timeout(NOTIFY_WAIT, call).await {
                        Ok(result) => result,
                        Err(_) => {
                            link = None;
                            Err("the notification service did not answer".to_string())
                        }
                    };
                    let _ = command.reply.send(result);
                }
                Event::Signal(Some(message)) => {
                    if let Some(clicks) = &clicks {
                        on_signal(&message, &mut sent, clicks);
                    }
                }
                Event::Signal(None) => link = None, // the connection ended: connect again at the next popup
            }
        }
    });
}

enum Event {
    Popup(Option<Command>),
    Signal(Option<zbus::Message>),
}

impl DBusNotifier {
    /// Hands the popup to the notifier thread (started here, the first time) and waits for its answer.
    fn send(&mut self, summary: &str, body: &str, open: Option<&str>) -> Result<(), String> {
        let worker = match &self.worker {
            Some(worker) => worker.clone(),
            None => {
                let (worker, commands) = tokio::sync::mpsc::unbounded_channel();
                let (address, clicks) = (self.address.clone(), self.clicks.clone());
                std::thread::Builder::new()
                    .name("easy-personal-notify".into())
                    .spawn(move || work(address, clicks, commands))
                    .map_err(|_| "no notifier thread".to_string())?;
                self.worker = Some(worker.clone());
                worker
            }
        };
        let (reply, answer) = std::sync::mpsc::sync_channel(1);
        let command = Command {
            summary: summary.to_string(),
            body: body.to_string(),
            open: open.map(str::to_string),
            reply,
        };
        if worker.send(command).is_err() {
            self.worker = None; // the thread ended: the next popup starts another
            return Err("no notifier thread".into());
        }
        match answer.recv_timeout(NOTIFY_WAIT + Duration::from_secs(1)) {
            Ok(result) => result,
            Err(_) => Err("the notification service did not answer".into()),
        }
    }
}

impl Notifier for DBusNotifier {
    fn notify(&mut self, summary: &str, body: &str, open: Option<&str>) {
        if let Err(why) = self.send(summary, body, open)
            && !self.warned
        {
            self.warned = true;
            // The text is fixed: it names no bus address, path or error detail.
            eprintln!(
                "easy-personal-rs: desktop notifications are not available ({why}); alerts stay in GET /api/alerts"
            );
        }
    }
}

/// Starts the alert thread (`easy-personal-alerts`): one look every [`TICK`], the first on the thread after one [`TICK`].
/// `Sampler::start` takes its first item on the calling thread, and a look may wait for a hung D-Bus (T084): so that first
/// item is no look, and the start never waits for a popup.
pub(crate) fn start(
    shared: Arc<Shared>,
    notifier: Box<dyn Notifier>,
    tail: Option<crate::live_feed::SharedTail>,
    machine: Option<History<Sample>>,
    limits: Option<History<Round>>,
) -> Result<Sampler<()>, String> {
    start_every(TICK, shared, notifier, tail, machine, limits)
}

/// [`start`] with the interval given, for a test.
pub(crate) fn start_every(
    interval: Duration,
    shared: Arc<Shared>,
    notifier: Box<dyn Notifier>,
    tail: Option<crate::live_feed::SharedTail>,
    machine: Option<History<Sample>>,
    limits: Option<History<Round>>,
) -> Result<Sampler<()>, String> {
    let mut engine = Engine::new(shared, notifier).with_herdr(crate::herdr::Sink::from_env());
    let mut first = true;
    Sampler::start("easy-personal-alerts", 1, interval, move || {
        if std::mem::take(&mut first) {
            return;
        }
        let now = now_micros();
        let live = tail.as_ref().map(|t| {
            t.lock()
                .unwrap_or_else(PoisonError::into_inner)
                .snapshot(now)
        });
        let sample = machine.as_ref().and_then(|h| {
            h.lock()
                .unwrap_or_else(PoisonError::into_inner)
                .latest()
                .cloned()
        });
        let round = limits.as_ref().and_then(|h| {
            h.lock()
                .unwrap_or_else(PoisonError::into_inner)
                .latest()
                .cloned()
        });
        engine.tick(
            now / 1_000_000,
            Instant::now(),
            live.as_ref(),
            sample.as_ref(),
            round.as_ref(),
        );
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use easy_personal_core::accounts::LimitPercents;

    const T0: i64 = 1_800_000_000;

    /// Records every popup (summary, body, the session a click opens); never touches D-Bus.
    #[derive(Clone, Default)]
    struct Fake(Arc<Mutex<Vec<Popup>>>);
    /// (summary, body, the session a click opens)
    type Popup = (String, String, Option<String>);
    impl Notifier for Fake {
        fn notify(&mut self, summary: &str, body: &str, open: Option<&str>) {
            self.0
                .lock()
                .unwrap()
                .push((summary.into(), body.into(), open.map(str::to_string)));
        }
    }
    impl Fake {
        fn bodies(&self) -> Vec<String> {
            self.0
                .lock()
                .unwrap()
                .iter()
                .map(|(_, b, _)| b.clone())
                .collect()
        }
        fn opens(&self) -> Vec<Option<String>> {
            self.0
                .lock()
                .unwrap()
                .iter()
                .map(|(_, _, o)| o.clone())
                .collect()
        }
    }

    struct Rig {
        engine: Engine,
        shared: Arc<Shared>,
        fake: Fake,
        base: Instant,
        secs: u64,
    }

    impl Rig {
        fn new() -> Rig {
            let shared = Arc::new(Shared::default());
            let fake = Fake::default();
            Rig {
                engine: Engine::new(Arc::clone(&shared), Box::new(fake.clone())),
                shared,
                fake,
                base: Instant::now(),
                // far enough from the start that the first popup is never held back
                secs: 0,
            }
        }
        /// One look, `gap` seconds of monotonic time after the last one.
        fn look(&mut self, gap: u64, live: Option<&Value>, m: Option<&Sample>, l: Option<&Round>) {
            self.secs += gap;
            self.engine.tick(
                T0 + self.secs as i64,
                self.base + Duration::from_secs(self.secs),
                live,
                m,
                l,
            );
        }
        fn kinds(&self) -> Vec<&'static str> {
            self.shared
                .list
                .lock()
                .unwrap()
                .iter()
                .map(|a| a.kind)
                .collect()
        }
        fn count(&self) -> usize {
            self.shared.list.lock().unwrap().len()
        }
    }

    fn sample() -> Sample {
        Sample {
            t: T0,
            cpu_pct: None,
            ram_used: None,
            ram_total: None,
            disk_used: None,
            disk_total: None,
            load1: None,
            battery_pct: None,
            charging: None,
            claude_procs: None,
        }
    }
    fn disk(p: u64) -> Sample {
        Sample {
            disk_used: Some(p),
            disk_total: Some(100),
            ..sample()
        }
    }
    fn ram(p: u64) -> Sample {
        Sample {
            ram_used: Some(p * 10),
            ram_total: Some(1000),
            ..sample()
        }
    }
    fn battery(p: u8, charging: Option<bool>) -> Sample {
        Sample {
            battery_pct: Some(p),
            charging,
            ..sample()
        }
    }
    fn limit(five: Option<f64>, seven: Option<f64>) -> Round {
        limits_of(&[(1, five, seven)])
    }
    fn limits_of(rows: &[(i64, Option<f64>, Option<f64>)]) -> Round {
        Round {
            t: T0,
            rows: Some(
                rows.iter()
                    .map(|&(id, five_h_pct, seven_d_pct)| LimitPercents {
                        id,
                        label: format!("secret-label-{id}"),
                        five_h_pct,
                        seven_d_pct,
                        ..Default::default()
                    })
                    .collect(),
            ),
        }
    }
    fn live(sessions: Value) -> Value {
        json!({ "sessions": sessions })
    }
    fn session(id: &str, project: &str, state: &str, tool: &str) -> Value {
        json!({ "session_id": id, "project": project, "account": 1,
                "attention": [{ "state": state, "tool": tool, "count": 1, "is_sidechain": false, "since": "x" }] })
    }

    /// AC 1: 89 -> 91 -> 90 -> 86 -> 91 raises one alert (86 is not below 85, so it is not re-armed); 84 -> 91 re-arms
    /// and raises a second. The same for disk, RAM and each limit window.
    fn flap(feed: impl Fn(u64) -> (Option<Sample>, Option<Round>), kind: &str) {
        let mut rig = Rig::new();
        for v in [89, 91, 90, 86, 91] {
            let (m, l) = feed(v);
            rig.look(1, None, m.as_ref(), l.as_ref());
        }
        assert_eq!(rig.count(), 1, "{kind}: one alert for the flap");
        for v in [84, 91] {
            let (m, l) = feed(v);
            rig.look(1, None, m.as_ref(), l.as_ref());
        }
        assert_eq!(rig.count(), 2, "{kind}: 84 re-arms, 91 raises again");
        assert!(rig.kinds().iter().all(|k| *k == kind));
        // exactly 85 is not below 85
        let (m, l) = feed(85);
        rig.look(1, None, m.as_ref(), l.as_ref());
        let (m, l) = feed(91);
        rig.look(1, None, m.as_ref(), l.as_ref());
        assert_eq!(rig.count(), 2, "{kind}: 85 does not re-arm");
    }

    #[test]
    fn disk_hysteresis() {
        flap(|v| (Some(disk(v)), None), "disk");
    }

    #[test]
    fn ram_hysteresis() {
        flap(|v| (Some(ram(v)), None), "ram");
    }

    #[test]
    fn plan_limit_hysteresis_per_window() {
        flap(|v| (None, Some(limit(Some(v as f64), None))), "plan_limit");
        flap(|v| (None, Some(limit(None, Some(v as f64)))), "plan_limit");
    }

    #[test]
    fn a_limit_is_per_account_and_window() {
        let mut rig = Rig::new();
        rig.look(
            1,
            None,
            None,
            Some(&limits_of(&[
                (1, Some(95.0), Some(10.0)),
                (2, Some(10.0), Some(95.0)),
            ])),
        );
        assert_eq!(rig.count(), 2);
        let alerts = rig.shared.json();
        let texts: Vec<&str> = alerts["alerts"]
            .as_array()
            .unwrap()
            .iter()
            .map(|a| a["text"].as_str().unwrap())
            .collect();
        assert!(
            texts.contains(&"Plan limit 5-hour at 95 % (account 1)"),
            "{texts:?}"
        );
        assert!(
            texts.contains(&"Plan limit 7-day at 95 % (account 2)"),
            "{texts:?}"
        );
        // still high: nothing new; account 1 five-hour back under and over again: one more
        rig.look(
            1,
            None,
            None,
            Some(&limits_of(&[
                (1, Some(95.0), Some(10.0)),
                (2, Some(10.0), Some(95.0)),
            ])),
        );
        assert_eq!(rig.count(), 2);
        rig.look(
            1,
            None,
            None,
            Some(&limits_of(&[
                (1, Some(50.0), Some(10.0)),
                (2, Some(10.0), Some(95.0)),
            ])),
        );
        rig.look(
            1,
            None,
            None,
            Some(&limits_of(&[
                (1, Some(92.0), Some(10.0)),
                (2, Some(10.0), Some(95.0)),
            ])),
        );
        assert_eq!(rig.count(), 3);
        assert_eq!(alerts["alerts"][0]["account"], 2, "the newest is first");
    }

    #[test]
    fn no_data_raises_nothing_and_re_arms_nothing() {
        let mut rig = Rig::new();
        rig.look(1, None, Some(&sample()), Some(&Round { t: T0, rows: None }));
        rig.look(1, None, None, Some(&limit(None, None)));
        assert_eq!(rig.count(), 0, "a missing measure is not 0 and not high");
        // a tripped limit stays tripped through a stale (null) reading
        rig.look(1, None, None, Some(&limit(Some(95.0), None)));
        rig.look(1, None, None, Some(&limit(None, None)));
        rig.look(1, None, None, Some(&limit(Some(95.0), None)));
        assert_eq!(rig.count(), 1);
    }

    #[test]
    fn battery_alerts_at_15_off_the_charger_and_re_arms_at_20_or_charging() {
        let mut rig = Rig::new();
        for (p, c) in [
            (16, Some(false)),
            (15, None),
            (15, Some(false)),
            (14, Some(false)),
            (18, Some(false)),
            (15, Some(false)),
        ] {
            rig.look(1, None, Some(&battery(p, c)), None);
        }
        assert_eq!(
            rig.count(),
            1,
            "unknown charging is no alert; 18 does not re-arm"
        );
        rig.look(1, None, Some(&battery(20, Some(false))), None);
        rig.look(1, None, Some(&battery(10, Some(false))), None);
        assert_eq!(rig.count(), 2, "20 re-arms");
        rig.look(1, None, Some(&battery(10, Some(true))), None);
        rig.look(1, None, Some(&battery(10, Some(false))), None);
        assert_eq!(rig.count(), 3, "charging re-arms");
        assert_eq!(
            rig.shared.json()["alerts"][0]["text"],
            "Battery 10 %, not charging"
        );
    }

    /// AC 2.
    #[test]
    fn a_session_alerts_once_per_stay_and_again_after_it_leaves() {
        let mut rig = Rig::new();
        let waiting = live(json!([session(
            "0123456789abcdef",
            "shop",
            "waiting",
            "AskUserQuestion"
        )]));
        let none = live(json!([]));
        rig.look(1, Some(&waiting), None, None);
        assert_eq!(rig.kinds(), ["session_waiting"]);
        assert_eq!(
            rig.shared.json()["alerts"][0]["text"],
            "Waiting for you, AskUserQuestion, project shop, session 01234567"
        );
        assert_eq!(rig.shared.json()["alerts"][0]["session"], "01234567");
        rig.look(1, Some(&waiting), None, None);
        rig.look(1, Some(&waiting), None, None);
        assert_eq!(rig.count(), 1, "still waiting: none");
        rig.look(1, Some(&none), None, None);
        rig.look(1, Some(&waiting), None, None);
        assert_eq!(rig.count(), 2, "left and came back: a second alert");
        // waiting -> failing is a different state: one more; other states (needs_attention) raise nothing
        let failing = live(json!([session(
            "0123456789abcdef",
            "shop",
            "failing",
            "Bash"
        )]));
        rig.look(1, Some(&failing), None, None);
        assert_eq!(
            rig.kinds(),
            ["session_waiting", "session_waiting", "session_failing"]
        );
        let other = live(json!([session(
            "0123456789abcdef",
            "shop",
            "needs_attention",
            "Bash"
        )]));
        rig.look(1, Some(&other), None, None);
        assert_eq!(rig.count(), 3);
    }

    // -- T096: the your-turn alert ------------------------------------------------------------------------------------

    const TURN_ID: &str = "0123456789abcdef";
    fn turn(id: &str) -> Value {
        json!({ "session_id": id, "project": "shop", "account": 1,
                "attention": [{ "state": "your_turn", "tool": null, "count": 1, "is_sidechain": false, "since": "x" }] })
    }
    fn turns(ids: &[&str]) -> Value {
        live(Value::Array(ids.iter().map(|i| turn(i)).collect()))
    }
    fn kinds_of(rig: &Rig, kind: &str) -> usize {
        rig.kinds().iter().filter(|k| **k == kind).count()
    }

    /// T096 AC 4: one `session_your_turn` per stay, once the state held 60 s from the first look that saw it; none at 59 s.
    #[test]
    fn your_turn_alerts_once_after_sixty_seconds() {
        let mut rig = Rig::new();
        let on = turns(&[TURN_ID]);
        rig.look(1, Some(&on), None, None); // first seen
        rig.look(58, Some(&on), None, None); // 58 s held
        rig.look(1, Some(&on), None, None); // 59 s
        assert_eq!(rig.count(), 0, "59 s: nothing");
        assert!(rig.fake.bodies().is_empty());
        rig.look(1, Some(&on), None, None); // 60 s
        assert_eq!(rig.kinds(), ["session_your_turn"]);
        assert_eq!(
            rig.shared.json()["alerts"][0]["text"],
            "Your turn, project shop, session 01234567"
        );
        assert_eq!(rig.shared.json()["alerts"][0]["session"], "01234567");
        assert_eq!(
            rig.fake.bodies(),
            ["Your turn, project shop, session 01234567"]
        );
        assert_eq!(rig.fake.opens(), [Some(TURN_ID.to_string())]);
        rig.look(5, Some(&on), None, None);
        rig.look(600, Some(&on), None, None);
        assert_eq!(rig.count(), 1, "still in the state: no second");
        // leaves and returns: one more, after another 60 s
        rig.look(5, Some(&live(json!([]))), None, None);
        rig.look(5, Some(&on), None, None);
        rig.look(59, Some(&on), None, None);
        assert_eq!(rig.count(), 1, "back for 59 s: nothing yet");
        rig.look(1, Some(&on), None, None);
        assert_eq!(rig.count(), 2, "back for 60 s: one more");
        assert_eq!(kinds_of(&rig, "session_your_turn"), 2);
    }

    /// T096 AC 4: a session that leaves the state at 30 s raises nothing then or later: its timer is cleared.
    #[test]
    fn a_state_that_ends_before_sixty_seconds_raises_nothing() {
        let mut rig = Rig::new();
        rig.look(1, Some(&turns(&[TURN_ID])), None, None);
        rig.look(29, Some(&turns(&[TURN_ID])), None, None);
        rig.look(1, Some(&live(json!([]))), None, None); // left at 30 s
        rig.look(120, Some(&live(json!([]))), None, None);
        assert_eq!(rig.count(), 0);
        // it comes back: the clock starts again, not from the first stay
        rig.look(1, Some(&turns(&[TURN_ID])), None, None);
        rig.look(40, Some(&turns(&[TURN_ID])), None, None);
        assert_eq!(rig.count(), 0, "40 s into the second stay");
        rig.look(20, Some(&turns(&[TURN_ID])), None, None);
        assert_eq!(rig.count(), 1, "60 s into the second stay");
        assert!(rig.fake.bodies().len() == 1);
    }

    /// T096 AC 4: the 60 s is the engine's monotonic time: a wall clock that jumps (and the record time in `since`) fires
    /// nothing early and delays nothing.
    #[test]
    fn a_wall_clock_jump_changes_nothing_about_the_sixty_seconds() {
        let shared = Arc::new(Shared::default());
        let fake = Fake::default();
        let mut engine = Engine::new(Arc::clone(&shared), Box::new(fake.clone()));
        let base = Instant::now();
        let at = |s: u64| base + Duration::from_secs(s);
        let mut old = turns(&[TURN_ID]);
        old["sessions"][0]["attention"][0]["since"] = json!("2001-01-01T00:00:00Z"); // an old idle session
        engine.tick(T0, at(0), Some(&old), None, None);
        engine.tick(T0 + 86_400 * 30, at(10), Some(&old), None, None); // a month ahead after 10 s
        engine.tick(T0 - 86_400, at(59), Some(&old), None, None); // a day back at 59 s
        assert!(fake.bodies().is_empty(), "no early alert");
        assert_eq!(shared.recent(5).len(), 0);
        engine.tick(T0 - 86_400 * 400, at(60), Some(&old), None, None); // a year back at 60 s
        assert_eq!(fake.bodies().len(), 1, "no late alert");
        assert_eq!(shared.recent(5).len(), 1);
    }

    /// T096 AC 4, edge: paused still tracks the 60 s (the alert is listed, no popup), so un-pausing raises no burst.
    #[test]
    fn paused_tracks_the_sixty_seconds_and_unpausing_shows_nothing() {
        let mut rig = Rig::new();
        rig.shared.set_paused(true);
        let on = turns(&[TURN_ID]);
        rig.look(1, Some(&on), None, None);
        rig.look(60, Some(&on), None, None);
        assert_eq!(rig.kinds(), ["session_your_turn"], "listed while paused");
        rig.shared.set_paused(false);
        rig.look(60, Some(&on), None, None);
        assert!(rig.fake.bodies().is_empty(), "no popup after un-pausing");
        assert_eq!(rig.count(), 1);
    }

    /// T096 AC 5: 2 waiting, 1 your-turn and 1 failing in one gap: one popup, each group in fixed words.
    #[test]
    fn a_summed_popup_counts_your_turn_in_fixed_words() {
        let mut rig = Rig::new();
        rig.look(1, Some(&turns(&["aaaaaaaa"])), None, None); // first seen
        let busy = live(json!([
            turn("aaaaaaaa"),
            session("bbbbbbbb", "p", "waiting", "AskUserQuestion"),
            session("cccccccc", "p", "waiting", "ExitPlanMode"),
            session("dddddddd", "p", "failing", "Bash"),
        ]));
        rig.look(60, Some(&busy), None, None); // held 60 s: your turn is due; the others are new
        assert_eq!(rig.fake.bodies().len(), 1, "one popup for the gap");
        assert_eq!(
            rig.fake.bodies()[0],
            "2 sessions waiting, 1 session failing, 1 session for your turn"
        );
        assert_eq!(rig.fake.opens(), [None], "a summed popup opens no session");
        assert_eq!(rig.count(), 4);
        let (_, body) = popup(&[alert("session_your_turn"), alert("session_your_turn")]);
        assert_eq!(body, "2 sessions for your turn");
    }

    /// T096 AC 5: an app start with three sessions already in the state: nothing for 60 s, then one summed popup.
    #[test]
    fn an_app_start_with_several_your_turn_sessions_shows_one_popup_after_sixty_seconds() {
        let mut rig = Rig::new();
        let on = turns(&["aaaaaaaa", "bbbbbbbb", "cccccccc"]);
        rig.look(1, Some(&on), None, None);
        rig.look(30, Some(&on), None, None);
        rig.look(29, Some(&on), None, None);
        assert!(rig.fake.bodies().is_empty(), "59 s: nothing");
        assert_eq!(rig.count(), 0);
        rig.look(1, Some(&on), None, None);
        assert_eq!(rig.fake.bodies(), ["3 sessions for your turn"]);
        assert_eq!(rig.fake.opens(), [None]);
        assert_eq!(rig.count(), 3, "each is listed");
        rig.look(300, Some(&on), None, None);
        assert_eq!(rig.fake.bodies().len(), 1);
    }

    /// T096 AC 6: a planted question, input and message on a your-turn session, and a project that holds markup: no
    /// alert, list or popup holds the planted text; the project passes `clean`; the full session id is not listed.
    #[test]
    fn no_question_or_markup_reaches_a_your_turn_alert() {
        let planted = "planted question: wire the invoice to my-iban-DE89370400440532013000";
        let mut s = turn("deadbeef-1111-2222-3333-444455556666");
        s["project"] = json!("a<b>&c\nd");
        s["questions"] = json!([{ "question": planted, "header": planted }]);
        s["attention"][0]["questions"] = json!([{ "question": planted }]);
        s["attention"][0]["input"] = json!(planted);
        let mut rig = Rig::new();
        let on = live(json!([s]));
        rig.look(1, Some(&on), None, None);
        rig.look(60, Some(&on), None, None);
        let everything = format!("{}\n{}", rig.fake.bodies().join("\n"), rig.shared.json());
        for needle in ["planted", "my-iban", "DE8937", "invoice", "deadbeef-1111"] {
            assert!(
                !everything.contains(needle),
                "{needle} leaked: {everything}"
            );
        }
        assert!(
            everything.contains("Your turn, project abcd, session deadbeef"),
            "{everything}"
        );
        assert!(!everything.contains(['<', '>', '&']), "{everything}");
        // the click gets the full id, from the engine's memory only
        assert_eq!(
            rig.fake.opens(),
            [Some("deadbeef-1111-2222-3333-444455556666".to_string())]
        );
    }

    /// AC 3.
    #[test]
    fn no_secret_or_message_text_reaches_the_popup_or_the_list() {
        let planted_msg = "please wire the invoice to my-iban-DE89370400440532013000";
        let key = "sk-ant-api03-ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
        let mut rig = Rig::new();
        let mut s = session(
            "deadbeef-1111-2222",
            "ghp_abcdefghijklmnopqrstuvwxyz0123456789",
            "waiting",
            key,
        );
        s["text"] = json!(planted_msg);
        s["label"] = json!(planted_msg);
        s["attention"][0]["input"] = json!(planted_msg);
        s["attention"][0]["message"] = json!(key);
        let mut t = session(
            "sk-live-0123456789ABCDEF0123456789ABCDEF",
            "a<b>&c\nd",
            "failing",
            "Bash",
        );
        t["text"] = json!(planted_msg);
        let snapshot = live(json!([s, t]));
        rig.look(
            1,
            Some(&snapshot),
            Some(&disk(95)),
            Some(&limit(Some(99.0), None)),
        );
        rig.look(20, Some(&live(json!([]))), Some(&disk(10)), None);
        let everything = format!("{}\n{}", rig.fake.bodies().join("\n"), rig.shared.json());
        for needle in [
            planted_msg,
            "my-iban",
            "DE8937",
            key,
            "sk-ant",
            "ghp_",
            "sk-live",
            "ABCDEFGHIJKLMNOP",
            "secret-label",
        ] {
            assert!(
                !everything.contains(needle),
                "{needle} leaked: {everything}"
            );
        }
        for body in rig.fake.bodies() {
            assert!(
                !body.contains(['<', '>', '&']) && !body.chars().any(char::is_control),
                "{body:?}"
            );
        }
        // the state is still named
        assert!(everything.contains("Waiting for you"), "{everything}");
        assert!(everything.contains("Failing"), "{everything}");
        assert!(
            everything.contains("abc"),
            "the clean project part stays: {everything}"
        );
    }

    /// AC 4 (engine half; the route half is in `api_tests.rs`).
    #[test]
    fn paused_stops_popups_never_the_list_and_drops_what_waited() {
        let mut rig = Rig::new();
        rig.shared.set_paused(true);
        rig.look(1, None, Some(&disk(95)), None);
        rig.look(1, None, Some(&ram(95)), None);
        assert_eq!(rig.count(), 2, "the list goes on");
        assert!(rig.fake.bodies().is_empty(), "no popup while paused");
        rig.shared.set_paused(false);
        rig.look(60, None, Some(&disk(95)), None);
        assert!(
            rig.fake.bodies().is_empty(),
            "what was raised while paused is not shown later"
        );
        rig.look(1, None, Some(&disk(10)), None);
        rig.look(1, None, Some(&disk(95)), None);
        assert_eq!(rig.fake.bodies(), ["Disk 95 % used"]);
        assert_eq!(rig.count(), 3);
    }

    #[test]
    fn at_most_one_popup_per_ten_seconds_and_the_rest_is_summarised() {
        let mut rig = Rig::new();
        let ids = ["aaaaaaaa", "bbbbbbbb", "cccccccc", "dddddddd"];
        let one = live(json!([session(ids[0], "p", "waiting", "AskUserQuestion")]));
        rig.look(1, Some(&one), None, None);
        assert_eq!(rig.fake.bodies().len(), 1, "the first popup at once");
        let many: Vec<Value> = ids
            .iter()
            .map(|i| session(i, "p", "waiting", "AskUserQuestion"))
            .collect();
        rig.look(3, Some(&live(json!(many))), None, None);
        rig.look(3, Some(&live(json!(many))), None, None);
        assert_eq!(rig.fake.bodies().len(), 1, "inside 10 s: held");
        assert_eq!(rig.count(), 4, "but listed");
        rig.look(4, Some(&live(json!(many))), None, None);
        assert_eq!(rig.fake.bodies().len(), 2);
        assert_eq!(rig.fake.bodies()[1], "3 sessions waiting");
        rig.look(30, Some(&live(json!(many))), None, None);
        assert_eq!(rig.fake.bodies().len(), 2, "nothing new, nothing shown");
    }

    #[test]
    fn a_mix_is_counted_per_group() {
        let (title, body) = popup(&[
            alert("session_waiting"),
            alert("session_waiting"),
            alert("session_failing"),
            alert("disk"),
            alert("battery"),
            alert("plan_limit"),
        ]);
        assert_eq!(title, "Easy Personal");
        assert_eq!(
            body,
            "2 sessions waiting, 1 session failing, 1 plan limit alert, 2 machine alerts"
        );
    }

    fn alert(kind: &'static str) -> Alert {
        Alert {
            t: 0,
            kind,
            text: "x".into(),
            account: None,
            session: None,
            open: None,
        }
    }

    /// The throttle runs on monotonic time: a wall clock that jumps back and forth makes no burst and no stall.
    #[test]
    fn a_wall_clock_jump_changes_nothing_about_the_popup_gap() {
        let shared = Arc::new(Shared::default());
        let fake = Fake::default();
        let mut engine = Engine::new(Arc::clone(&shared), Box::new(fake.clone()));
        let base = Instant::now();
        let at = |s: u64| base + Duration::from_secs(s);
        engine.tick(T0, at(0), None, Some(&disk(95)), None);
        engine.tick(T0 - 86_400, at(1), None, Some(&ram(95)), None); // back a day
        engine.tick(
            T0 + 86_400 * 30,
            at(2),
            None,
            Some(&battery(5, Some(false))),
            None,
        ); // a month ahead
        assert_eq!(fake.bodies().len(), 1);
        engine.tick(T0, at(11), None, None, None);
        assert_eq!(fake.bodies().len(), 2);
        assert_eq!(fake.bodies()[1], "2 machine alerts");
    }

    #[test]
    fn the_list_keeps_the_last_fifty_newest_first() {
        let shared = Shared::default();
        for i in 0..60 {
            shared.push(Alert {
                t: i,
                ..alert("disk")
            });
        }
        let json = shared.json();
        let list = json["alerts"].as_array().unwrap();
        assert_eq!(list.len(), KEEP);
        assert_eq!(list[0]["t"], 59);
        assert_eq!(list[49]["t"], 10);
        assert_eq!(json["paused"], false);
    }

    /// T097 AC 1: every popup names the app icon and the desktop entry; nothing else in the call changes.
    #[test]
    fn the_notify_call_names_the_app_icon_and_the_desktop_entry() {
        use zbus::zvariant::Value as Variant;
        let (app, replaces, icon, summary, body, actions, hints, expire) =
            notify_args("Easy Personal", "Disk 95 % used", Vec::new());
        assert_eq!(app, "easy-personal");
        assert_eq!(replaces, 0);
        assert_eq!(icon, "easy-personal");
        assert_eq!((summary, body), ("Easy Personal", "Disk 95 % used"));
        assert!(actions.is_empty());
        assert_eq!(expire, 10_000);
        assert_eq!(hints.len(), 1);
        assert_eq!(
            hints.get("desktop-entry"),
            Some(&Variant::from("easy-personal"))
        );
    }

    /// AC 5, the soft half: a bus that is not there costs no panic and one log line (`warned`), not one per popup.
    #[test]
    fn no_dbus_does_not_panic_and_warns_once() {
        let mut n = DBusNotifier::new();
        n.address = Some("unix:path=/nonexistent-easy-personal-test/bus".into());
        assert!(!n.warned);
        n.notify("Easy Personal", "one", None);
        assert!(n.warned, "the first failure is logged");
        n.notify("Easy Personal", "two", None); // no panic, no second line (nothing to assert on stderr; `warned` guards it)
        assert!(n.warned);
    }

    /// The whole path from a transcript: a call to `AskUserQuestion` with no result makes the live tail say *waiting*, and
    /// the engine thread, reading that tail, raises the alert with the tool, the project folder and the short session id.
    #[test]
    fn a_waiting_session_in_a_real_live_tail_raises_one_alert() {
        use crate::live_feed::LiveFeed;
        use easy_personal_core::live::Root;
        use easy_personal_core::prices::PriceTable;
        let dir =
            std::env::temp_dir().join(format!("easy-personal-rs-t074-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("p")).unwrap();
        let roots = vec![Root {
            account: None,
            projects: dir.clone(),
        }];
        let feed = LiveFeed::start(
            PriceTable::shipped().unwrap(),
            now_micros,
            move |tail, now| tail.poll_once(&roots, now, None),
        )
        .unwrap();
        std::thread::sleep(Duration::from_millis(400)); // the first scan is over: what comes next is new
        let (days, secs) = (
            now_micros() / 1_000_000 / 86_400,
            now_micros() / 1_000_000 % 86_400,
        );
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z.rem_euclid(146_097);
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let (day, month) = (
            doy - (153 * mp + 2) / 5 + 1,
            if mp < 10 { mp + 3 } else { mp - 9 },
        );
        let year = yoe + era * 400 + i64::from(month <= 2);
        let ts = format!(
            "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
            secs / 3600,
            secs / 60 % 60,
            secs % 60
        );
        let line = format!(
            "{{\"type\":\"assistant\",\"sessionId\":\"0123abcd-ffff-4000-8000-000000000001\",\"cwd\":\"/home/x/shop-front\",\"entrypoint\":\"cli\",\"timestamp\":\"{ts}\",\"message\":{{\"id\":\"m1\",\"model\":\"x\",\"content\":[{{\"type\":\"text\",\"text\":\"my password is hunter2-planted\"}},{{\"type\":\"tool_use\",\"id\":\"b1\",\"name\":\"AskUserQuestion\",\"input\":{{\"questions\":[{{\"question\":\"planted question text\",\"header\":\"planted header\",\"options\":[{{\"label\":\"planted label\",\"description\":\"planted description\"}}]}}]}}}}]}}}}\n"
        );
        std::fs::write(dir.join("p/s.jsonl"), line).unwrap();
        let fake = Fake::default();
        // the session is already waiting when the engine starts: wait for the tail to say so first
        let end = Instant::now() + Duration::from_secs(10);
        while feed.tail().lock().unwrap().snapshot(now_micros())["sessions"]
            .as_array()
            .is_none_or(|s| {
                s.iter()
                    .all(|s| s["attention"].as_array().is_none_or(Vec::is_empty))
            })
        {
            assert!(Instant::now() < end, "the live tail never said waiting");
            std::thread::sleep(Duration::from_millis(50));
        }
        let probe = Arc::new(Shared::default());
        let t = start_every(
            Duration::from_millis(30),
            Arc::clone(&probe),
            Box::new(fake.clone()),
            Some(feed.tail()),
            None,
            None,
        )
        .unwrap();
        wait_until(|| probe.list.lock().unwrap().len() == 1);
        std::thread::sleep(Duration::from_millis(200)); // several more ticks: still one alert, one popup
        assert_eq!(probe.list.lock().unwrap().len(), 1, "exactly one alert");
        assert_eq!(fake.bodies().len(), 1, "exactly one popup");
        let thread = (t, probe);
        let text = thread.1.json()["alerts"][0]["text"]
            .as_str()
            .unwrap()
            .to_string();
        assert_eq!(
            text,
            "Waiting for you, AskUserQuestion, project shop-front, session 0123abcd"
        );
        let all = format!("{} {}", thread.1.json(), fake.bodies().join(" "));
        assert!(
            !all.contains("hunter2") && !all.contains("planted"),
            "{all}"
        );
        // T094 positive control: the tail does hold the question text (for the stream only, FR-106).
        let held = format!("{:?}", feed.tail().lock().unwrap().waiting_questions());
        assert!(held.contains("planted question text"), "{held}");
        thread.0.stop();
        feed.stop();
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn wait_until(mut done: impl FnMut() -> bool) {
        let end = Instant::now() + Duration::from_secs(10);
        while !done() {
            assert!(Instant::now() < end, "the engine thread never looked");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    pub(super) fn hot_machine() -> History<Sample> {
        let machine: History<Sample> =
            Arc::new(Mutex::new(easy_personal_core::machine::Ring::new(4)));
        machine.lock().unwrap().push(disk(97));
        machine
    }

    /// The engine on its own thread through the sampler: it looks on the first tick, reads the shared inputs, and stops quickly.
    #[test]
    fn the_thread_looks_at_the_inputs_and_stops_quickly() {
        let shared = Arc::new(Shared::default());
        let fake = Fake::default();
        let thread = start_every(
            Duration::from_millis(20),
            Arc::clone(&shared),
            Box::new(fake.clone()),
            None,
            Some(hot_machine()),
            None,
        )
        .unwrap();
        wait_until(|| !fake.bodies().is_empty());
        assert_eq!(shared.list.lock().unwrap().len(), 1);
        assert_eq!(fake.bodies(), ["Disk 97 % used"]);
        let began = Instant::now();
        thread.stop();
        assert!(began.elapsed() < Duration::from_secs(2));
    }

    /// T084 AC 1: a notifier that hangs never delays the start. The look runs on the engine thread, not on the caller's.
    #[test]
    fn a_hung_notifier_never_blocks_the_start() {
        use std::sync::atomic::AtomicBool;
        use std::sync::mpsc;
        struct Hung(mpsc::Receiver<()>, Arc<AtomicBool>);
        impl Notifier for Hung {
            fn notify(&mut self, _: &str, _: &str, _: Option<&str>) {
                self.1.store(true, Ordering::SeqCst);
                let _ = self.0.recv(); // returns when the sender is dropped
            }
        }
        let (release, hold) = mpsc::channel::<()>();
        let entered = Arc::new(AtomicBool::new(false));
        let began = Instant::now();
        let thread = start_every(
            Duration::from_millis(20),
            Arc::new(Shared::default()),
            Box::new(Hung(hold, Arc::clone(&entered))),
            None,
            Some(hot_machine()),
            None,
        )
        .unwrap();
        assert!(
            began.elapsed() < Duration::from_millis(500),
            "start waited for the notifier: {:?}",
            began.elapsed()
        );
        wait_until(|| entered.load(Ordering::SeqCst)); // the popup is still sent, from the thread
        drop(release);
        let stopping = Instant::now();
        thread.stop();
        assert!(
            stopping.elapsed() < Duration::from_secs(2),
            "stop is bounded"
        );
    }

    /// T084: `stop` right after the start, before the first tick, hangs on nothing and no popup goes out.
    #[test]
    fn stop_before_the_first_tick_shows_nothing() {
        let shared = Arc::new(Shared::default());
        let fake = Fake::default();
        let thread = start_every(
            Duration::from_secs(3600),
            Arc::clone(&shared),
            Box::new(fake.clone()),
            None,
            Some(hot_machine()),
            None,
        )
        .unwrap();
        let began = Instant::now();
        thread.stop();
        assert!(began.elapsed() < Duration::from_secs(2));
        assert!(fake.bodies().is_empty());
        assert!(shared.list.lock().unwrap().is_empty());
    }

    /// T084: paused before the first tick, the alert is listed and no popup goes out.
    #[test]
    fn paused_before_the_first_tick_lists_the_alert_and_shows_nothing() {
        let shared = Arc::new(Shared::default());
        shared.set_paused(true);
        let fake = Fake::default();
        let thread = start_every(
            Duration::from_millis(20),
            Arc::clone(&shared),
            Box::new(fake.clone()),
            None,
            Some(hot_machine()),
            None,
        )
        .unwrap();
        wait_until(|| shared.list.lock().unwrap().len() == 1);
        std::thread::sleep(Duration::from_millis(100));
        assert!(fake.bodies().is_empty());
        assert_eq!(shared.list.lock().unwrap().len(), 1);
        thread.stop();
    }

    /// T088: `recent(n)` is the newest `n`, newest first, and holds no lock afterwards.
    #[test]
    fn recent_is_newest_first_and_cut() {
        let shared = Shared::default();
        assert!(shared.recent(6).is_empty());
        for i in 0..60 {
            shared.push(Alert {
                t: i,
                ..alert("disk")
            });
        }
        let got = shared.recent(6);
        assert_eq!(
            got.iter().map(|a| a.t).collect::<Vec<_>>(),
            [59, 58, 57, 56, 55, 54]
        );
        assert_eq!(shared.recent(0).len(), 0);
        assert_eq!(
            shared.recent(500).len(),
            KEEP,
            "no more than the list holds"
        );
        shared.push(alert("ram")); // the lock was let go
    }

    // ---- T191: limit pace and runaway sessions ----

    /// A round at `t` (seconds) for account 1 with the 5-hour use and its reset time.
    fn pace_round(t: i64, five: f64, five_resets: Option<i64>) -> Round {
        Round {
            t,
            rows: Some(vec![LimitPercents {
                id: 1,
                label: "secret-label-1".into(),
                five_h_pct: Some(five),
                five_h_resets: five_resets.map(|r| r as f64),
                ..Default::default()
            }]),
        }
    }

    /// Feeds one round a minute from `T0`, the use going `from` -> `to` by `step` a minute, with `live` sessions.
    fn climb(
        rig: &mut Rig,
        minutes: std::ops::RangeInclusive<i64>,
        pct: impl Fn(i64) -> f64,
        resets: Option<i64>,
        live: Option<&Value>,
    ) {
        for m in minutes {
            rig.look(
                60,
                live,
                None,
                Some(&pace_round(T0 + m * 60, pct(m), resets)),
            );
        }
    }

    fn texts(rig: &Rig) -> Vec<String> {
        rig.shared
            .list
            .lock()
            .unwrap()
            .iter()
            .map(|a| a.text.clone())
            .collect()
    }

    /// AC 2, 3: 50 -> 62 % over 12 min (1 point a minute), reset 3 h after the last reading: one pace alert, raised at
    /// the first look with 10 min of readings (60 %), with the time to full (40 min), the reset and the sessions active.
    #[test]
    fn a_fast_climb_raises_one_pace_alert() {
        let mut rig = Rig::new();
        let sessions = live(json!([
            { "session_id": "aaaaaaaa-1", "project": "orderly", "tool_calls": 3 },
            { "session_id": "bbbbbbbb-2", "project": "web", "tool_calls": 4 },
            { "session_id": "cccccccc-3", "project": "web", "tool_calls": 5 },
        ]));
        climb(
            &mut rig,
            0..=12,
            |m| 50.0 + m as f64,
            Some(T0 + 12 * 60 + 3 * 3600),
            Some(&sessions),
        );
        assert_eq!(rig.kinds(), ["limit_pace"]);
        assert_eq!(
            texts(&rig),
            [
                "5-hour limit at 60 %: full in about 40 min at this pace, resets in 3 h 2 min (account 1, 3 sessions active)"
            ]
        );
        // it holds: more of the same climb raises nothing new
        climb(
            &mut rig,
            13..=20,
            |m| 50.0 + m as f64,
            Some(T0 + 12 * 60 + 3 * 3600),
            Some(&sessions),
        );
        assert_eq!(rig.kinds(), ["limit_pace"]);
    }

    /// AC 2: the same climb with the reset 10 min away is no alert: the window resets before it is full.
    #[test]
    fn a_climb_that_ends_after_the_reset_raises_nothing() {
        let mut rig = Rig::new();
        climb(
            &mut rig,
            0..=12,
            |m| 50.0 + m as f64,
            Some(T0 + 22 * 60),
            None,
        );
        assert_eq!(rig.count(), 0);
    }

    /// AC 2: flat use, a climb under 50 %, fewer than 10 min of readings, and a climb at or over 90 % raise no pace alert.
    #[test]
    fn flat_low_short_or_high_raises_no_pace_alert() {
        let far = Some(T0 + 10 * 3600);
        let mut rig = Rig::new();
        climb(&mut rig, 0..=20, |_| 70.0, far, None);
        assert_eq!(rig.count(), 0, "flat");
        let mut rig = Rig::new();
        climb(&mut rig, 0..=20, |m| 20.0 + m as f64, far, None);
        assert_eq!(rig.count(), 0, "under 50 %");
        let mut rig = Rig::new();
        climb(&mut rig, 0..=8, |m| 60.0 + 2.0 * m as f64, far, None);
        assert_eq!(rig.count(), 0, "8 min of readings");
        let mut rig = Rig::new();
        climb(&mut rig, 0..=12, |m| 80.0 + m as f64, far, None);
        assert_eq!(
            rig.kinds(),
            ["plan_limit"],
            "at 90 % the plan limit alert speaks, not pace"
        );
    }

    /// AC 2: with no reset time, the 5-hour window warns only when full within 1 h.
    #[test]
    fn no_reset_time_means_within_one_hour() {
        let mut rig = Rig::new();
        climb(&mut rig, 0..=12, |m| 50.0 + m as f64 / 4.0, None, None); // 53 %, 0.25/min: full in 188 min
        assert_eq!(rig.count(), 0);
        let mut rig = Rig::new();
        climb(&mut rig, 0..=12, |m| 50.0 + m as f64, None, None); // at 10 min: 60 %, full in 40 min
        assert_eq!(rig.kinds(), ["limit_pace"]);
        assert!(
            texts(&rig)[0]
                .starts_with("5-hour limit at 60 %: full in about 40 min at this pace (account 1)"),
            "{:?}",
            texts(&rig)
        );
    }

    /// AC 4: a raised pace alert re-arms when use drops under 50 % (a reset), then a new climb raises again. The same
    /// round seen on several ticks counts once.
    #[test]
    fn pace_rearms_after_a_reset_and_counts_a_round_once() {
        let mut rig = Rig::new();
        let resets = Some(T0 + 10 * 3600);
        climb(&mut rig, 0..=12, |m| 50.0 + m as f64, resets, None);
        assert_eq!(rig.count(), 1);
        // the window resets: 3 %, then a new fast climb from 50 %
        rig.look(60, None, None, Some(&pace_round(T0 + 13 * 60, 3.0, resets)));
        climb(&mut rig, 14..=26, |m| 50.0 + (m - 14) as f64, resets, None);
        assert_eq!(rig.kinds(), ["limit_pace", "limit_pace"]);
        // one round looked at 12 times (the engine ticks faster than the sampler) is one reading
        let mut rig = Rig::new();
        for _ in 0..12 {
            rig.look(5, None, None, Some(&pace_round(T0, 60.0, resets)));
        }
        rig.look(5, None, None, Some(&pace_round(T0 + 60, 70.0, resets)));
        assert_eq!(
            rig.count(),
            0,
            "two readings a minute apart are not 10 min of readings"
        );
    }

    /// AC 2: a stale reading (no percent) keeps the readings and raises nothing.
    #[test]
    fn a_missing_reading_changes_nothing() {
        let mut rig = Rig::new();
        let resets = Some(T0 + 10 * 3600);
        climb(&mut rig, 0..=6, |m| 50.0 + m as f64, resets, None);
        rig.look(60, None, None, Some(&limit(None, None)));
        climb(&mut rig, 7..=12, |m| 50.0 + m as f64, resets, None);
        assert_eq!(rig.kinds(), ["limit_pace"]);
    }

    /// Review P2-2: the status line writes whole percents, so one 1-point step (60 -> 61 % of the 7-day window, reset
    /// in 72 h) must not read as a climb; a rise of at least 3 points over the readings does.
    #[test]
    fn a_single_whole_point_step_is_not_a_pace() {
        let seven = |t: i64, v: f64| Round {
            t,
            rows: Some(vec![LimitPercents {
                id: 1,
                seven_d_pct: Some(v),
                seven_d_resets: Some((T0 + 72 * 3600) as f64),
                ..Default::default()
            }]),
        };
        let mut rig = Rig::new();
        for m in 0..=30 {
            rig.look(
                60,
                None,
                None,
                Some(&seven(T0 + m * 60, if m < 15 { 60.0 } else { 61.0 })),
            );
        }
        assert_eq!(rig.count(), 0, "one step of 1 point");
        let mut rig = Rig::new();
        for m in 0..=30 {
            rig.look(
                60,
                None,
                None,
                Some(&seven(T0 + m * 60, 60.0 + (m / 10) as f64)),
            );
        }
        assert_eq!(
            rig.kinds(),
            ["limit_pace"],
            "3 points in 30 min, full long before the reset"
        );
    }

    /// Review P2-1: paused, the new kinds raise no popup and no herdr note, and still reach the list.
    #[test]
    fn pause_keeps_the_new_kinds_in_the_list_only() {
        let mut rig = Rig::new();
        rig.shared.set_paused(true);
        climb(
            &mut rig,
            0..=12,
            |m| 50.0 + m as f64,
            Some(T0 + 10 * 3600),
            None,
        );
        rig.look(11, Some(&live(json!([busy("s9", "a", 900)]))), None, None); // the first look only records
        rig.look(11, Some(&live(json!([busy("s9", "a", 1_000)]))), None, None);
        assert_eq!(rig.kinds(), ["limit_pace", "session_runaway"]);
        assert!(rig.fake.bodies().is_empty(), "no popup while paused");
    }

    fn busy(id: &str, project: &str, calls: i64) -> Value {
        json!({ "session_id": id, "project": project, "account": 1, "tool_calls": calls, "attention": [] })
    }

    /// AC 5: one runaway alert at 1,000 tool calls and one more at each next 1,000; the popup opens the session.
    #[test]
    fn a_runaway_session_alerts_at_each_thousand() {
        let mut rig = Rig::new();
        for calls in [999, 1_001, 1_500, 1_999, 2_000, 2_400] {
            rig.look(
                11,
                Some(&live(json!([busy("ab12cd34-full-id", "orderly", calls)]))),
                None,
                None,
            );
        }
        assert_eq!(rig.kinds(), ["session_runaway", "session_runaway"]);
        assert_eq!(
            texts(&rig),
            [
                "Session ab12cd34 in orderly: 1,001 tool calls",
                "Session ab12cd34 in orderly: 2,000 tool calls"
            ]
        );
        assert_eq!(
            rig.fake.opens(),
            [
                Some("ab12cd34-full-id".to_string()),
                Some("ab12cd34-full-id".to_string())
            ]
        );
        assert_eq!(rig.shared.json()["alerts"][0]["session"], "ab12cd34");
    }

    /// AC 5: a session that leaves the snapshot and comes back is not told again for the same thousand; one already
    /// past 3,000 at the first look raises nothing (review P2-1) and is told at 4,000.
    #[test]
    fn a_runaway_is_told_once_per_thousand() {
        let mut rig = Rig::new();
        // review P2-1: the first look records a session already past 3,000 silently (no burst at app start)
        rig.look(11, Some(&live(json!([busy("s1", "a", 3_666)]))), None, None);
        rig.look(11, Some(&live(json!([]))), None, None);
        rig.look(11, Some(&live(json!([busy("s1", "a", 3_700)]))), None, None);
        assert_eq!(rig.count(), 0);
        rig.look(11, Some(&live(json!([busy("s1", "a", 4_000)]))), None, None);
        assert_eq!(texts(&rig), ["Session s1 in a: 4,000 tool calls"]);
    }

    /// AC 6: a secret-looking project name is left out; the text keeps only fixed words, the short id and the number.
    #[test]
    fn a_runaway_text_drops_a_secret_project() {
        let mut rig = Rig::new();
        let secret = "sk-ant-api03-AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA";
        rig.look(
            11,
            Some(&live(json!([busy("s2", secret, 900)]))),
            None,
            None,
        ); // the first look only records
        rig.look(
            11,
            Some(&live(json!([busy("s2", secret, 1_000)]))),
            None,
            None,
        );
        assert_eq!(texts(&rig), ["Session s2: 1,000 tool calls"]);
    }

    /// AC 7: several of the new kinds in one popup are counted in groups of their own.
    #[test]
    fn popup_groups_the_new_kinds() {
        let (_, body) = popup(&[
            alert("limit_pace"),
            alert("limit_pace"),
            alert("session_runaway"),
            alert("disk"),
        ]);
        assert_eq!(body, "2 pace alerts, 1 runaway session, 1 machine alert");
    }

    // ---- T192: the herdr sink in the engine ----

    #[derive(Clone, Default)]
    struct FakeHerdr(Arc<Mutex<Vec<String>>>);
    impl crate::herdr::Herdr for FakeHerdr {
        fn run(&mut self, args: &[&str]) -> Option<String> {
            self.0.lock().unwrap().push(args.join(" "));
            None
        }
    }

    /// AC 1: a raised plan limit goes to herdr as a notification, a waiting session does not, and pause stops it; the
    /// list keeps every alert.
    #[test]
    fn the_engine_sends_act_alerts_to_herdr_unless_paused() {
        let mut rig = Rig::new();
        let herdr = FakeHerdr::default();
        let engine = std::mem::replace(
            &mut rig.engine,
            Engine::new(Arc::clone(&rig.shared), Box::new(rig.fake.clone())),
        );
        rig.engine = engine.with_herdr(Some(crate::herdr::Sink::new(Box::new(herdr.clone()))));
        rig.look(
            11,
            Some(&live(json!([session(
                "s1",
                "a",
                "waiting",
                "AskUserQuestion"
            )]))),
            None,
            Some(&limit(Some(95.0), None)),
        );
        let sent: Vec<String> = herdr
            .0
            .lock()
            .unwrap()
            .iter()
            .filter(|c| c.starts_with("notification"))
            .cloned()
            .collect();
        assert_eq!(
            sent,
            [
                "notification show Easy Personal --body Plan limit 5-hour at 95 % (account 1) --sound request"
            ]
        );
        rig.shared.set_paused(true);
        rig.look(11, None, None, Some(&limit(None, Some(95.0))));
        let sent = herdr
            .0
            .lock()
            .unwrap()
            .iter()
            .filter(|c| c.starts_with("notification"))
            .count();
        assert_eq!(sent, 1, "paused: no herdr notification");
        assert_eq!(rig.count(), 3, "the list keeps all three");
    }
}

#[cfg(test)]
#[path = "notify_tests.rs"]
mod notify_tests;
