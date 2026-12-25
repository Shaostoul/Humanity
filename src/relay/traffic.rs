//! The month's traffic (2026-12-23, docs/design/flood-defense.md section 17). Some hosts switch a server off for the
//! rest of the month when its traffic allowance is used up, so this server counts what it uses and spends it so that
//! it lasts: staff are told at half, three quarters and nine tenths; when the pace of the last day would use it up too
//! early the shared world takes fewer people at once (world_line.rs `Allowed`), so the line grows instead of the
//! server going dark; near the end it takes nobody new, and the chat and the website keep the rest. Nobody inside is
//! ever put out. The numbers: data/server/traffic.ron ([`Rules`]).
//!
//! **What is counted.** On Linux the network cards' own counters, which hold all the machine sends: this server, the
//! web server beside it and every download. Elsewhere only what this server sends to the people connected to it. The
//! page says which. The count is kept over a restart of the server and of the machine.

use std::collections::VecDeque;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::Arc;
use std::time::Duration;

use humanity_protocol::calendar::{civil_from_days, date_string, days_from_civil};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

use super::owner_rules::OwnerRules;
use super::relay::RelayState;
use super::storage::Storage;
use super::world_line::Allowed;

/// What a host calls a GB.
const GB: f64 = 1e9;
const DAY_S: i64 = 86_400;
/// The month so far, in the server's database.
const MONTH_KEY: &str = "traffic_month";
/// How often it looks, and how many looks apart the count is saved.
const LOOK_EVERY_S: u64 = 10;
const SAVE_EVERY: u64 = 6;
/// How long it measures before it says how fast the traffic goes, seconds.
const TELL_AFTER_S: i64 = 3600;
/// What one message costs on the way besides its own bytes: the headers of the internet and of the encryption.
const AROUND_A_MESSAGE: u64 = 90;

/// The numbers (data/server/traffic.ron says what each one does).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rules {
    pub allowance_gb: u32,
    pub begins_on: u32,
    pub count_incoming: bool,
    pub notices_percent: Vec<u32>,
    pub close_at_percent: u32,
    pub fewest_people: u32,
    pub enough_again_percent: u32,
    pub person_bytes_a_second: u32,
}

impl OwnerRules for Rules {
    const REL: &'static str = "server/traffic.ron";
    const KEY: &'static str = "traffic";

    fn in_range(mut self) -> Rules {
        self.allowance_gb = self.allowance_gb.min(100_000_000);
        self.begins_on = self.begins_on.clamp(1, 28);
        self.close_at_percent = self.close_at_percent.clamp(1, 100);
        self.enough_again_percent = self.enough_again_percent.clamp(1, 100);
        self.person_bytes_a_second = self.person_bytes_a_second.max(1);
        self
    }
}

/// What the counters say now.
#[derive(Debug, Clone, PartialEq)]
pub struct Counters {
    /// Which run they belong to: they begin at zero again when the machine (or this server) starts.
    pub run: String,
    pub sent: u64,
    pub came: u64,
}

/// One hour of the last day.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
struct Hour {
    hour: i64,
    seconds: i64,
    used: u64,
    /// Of that, what people in the shared world were sent, and how long how many of them were there.
    world: u64,
    person_seconds: u64,
}

/// The month so far, as it is kept.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Month {
    used: u64,
    /// The day the next one begins (days since 1970, by UTC).
    ends: i64,
    /// The last notice staff had, percent.
    noticed: u32,
    /// The shared world takes fewer people, so that the month lasts.
    fewer: bool,
    /// The last look: when, and what the counters said.
    looked: i64,
    run: String,
    sent: u64,
    came: u64,
    hours: VecDeque<Hour>,
}

/// The day the month after `today`'s begins.
fn month_ends(today: i64, begins_on: u32) -> i64 {
    let (y, m, d) = civil_from_days(today);
    match (d < begins_on, m) {
        (true, _) => days_from_civil(y, m, begins_on),
        (false, 12) => days_from_civil(y + 1, 1, begins_on),
        (false, _) => days_from_civil(y, m + 1, begins_on),
    }
}

impl Month {
    /// Count what went by since the last look. `world` is what people in the shared world were sent since then, `people`
    /// how many of them there are. Some(percent): that much is used now, and staff have not been told yet.
    pub fn look(&mut self, rules: &Rules, c: &Counters, world: u64, people: usize, now: i64) -> Option<u32> {
        let today = now.div_euclid(DAY_S);
        if today >= self.ends {
            (self.used, self.noticed, self.fewer) = (0, 0, false);
        }
        self.ends = month_ends(today, rules.begins_on);
        if self.looked > 0 {
            // A counter that began again counts from zero.
            let since = |now: u64, last: u64| if c.run == self.run && now >= last { now - last } else { now };
            let used = since(c.sent, self.sent) + if rules.count_incoming { since(c.came, self.came) } else { 0 };
            let (hour, seconds) = (now.div_euclid(3600), (now - self.looked).max(0));
            self.used += used;
            self.hours.retain(|h| h.hour > hour - 24 && h.hour <= hour);
            if self.hours.back().is_none_or(|h| h.hour != hour) {
                self.hours.push_back(Hour { hour, ..Default::default() });
            }
            if let Some(h) = self.hours.back_mut() {
                h.seconds += seconds;
                h.used += used;
                h.world += world;
                h.person_seconds += people as u64 * seconds as u64;
            }
        }
        (self.looked, self.run, self.sent, self.came) = (now, c.run.clone(), c.sent, c.came);
        let percent = self.percent(rules)?;
        let told = rules.notices_percent.iter().copied().filter(|n| f64::from(*n) <= percent).max().unwrap_or(0);
        let news = told > self.noticed;
        self.noticed = told;
        news.then_some(told)
    }

    /// How much of the allowance is used, percent. None: there is no limit.
    fn percent(&self, rules: &Rules) -> Option<f64> {
        (rules.allowance_gb > 0).then(|| self.used as f64 / (f64::from(rules.allowance_gb) * GB) * 100.0)
    }

    /// The last day, added up.
    fn day(&self) -> Hour {
        self.hours.iter().fold(Hour::default(), |a, h| Hour {
            hour: h.hour,
            seconds: a.seconds + h.seconds,
            used: a.used + h.used,
            world: a.world + h.world,
            person_seconds: a.person_seconds + h.person_seconds,
        })
    }

    /// Bytes a second over the last day, or over the hours there are. None in the first hour: nobody can tell yet.
    fn pace(&self) -> Option<f64> {
        let day = self.day();
        (day.seconds >= TELL_AFTER_S).then(|| day.used as f64 / day.seconds as f64)
    }

    /// What one person in the shared world costs, bytes a second: measured, once there was one for an hour.
    fn person(&self) -> Option<f64> {
        let day = self.day();
        (day.person_seconds >= TELL_AFTER_S as u64).then(|| (day.world as f64 / day.person_seconds as f64).max(1.0))
    }

    /// How many people the shared world takes at once, so that the month lasts.
    pub fn world(&mut self, rules: &Rules, now: i64) -> Allowed {
        let Some(percent) = self.percent(rules) else {
            self.fewer = false;
            return Allowed::default();
        };
        if percent >= f64::from(rules.close_at_percent) {
            return Allowed { people: Some(0), closed_until: Some(self.ends) };
        }
        let Some(pace) = self.pace() else { return Allowed::default() };
        let left = (self.ends * DAY_S - now).max(1) as f64;
        let allowance = f64::from(rules.allowance_gb) * GB;
        let enough = if self.fewer { f64::from(rules.enough_again_percent) / 100.0 } else { 1.0 };
        self.fewer = self.used as f64 + pace * left > allowance * enough;
        if !self.fewer {
            return Allowed::default();
        }
        // What the rest (the website, the downloads, the chat) uses, and what that leaves for the world.
        let day = self.day();
        let rest = day.used.saturating_sub(day.world) as f64 / day.seconds as f64;
        let each = self.person().unwrap_or(f64::from(rules.person_bytes_a_second));
        let world = (allowance * f64::from(rules.close_at_percent) / 100.0 - self.used as f64) / left - rest;
        Allowed { people: Some(((world / each).max(0.0) as u32).max(rules.fewest_people)), closed_until: None }
    }

    /// The day it runs out at this pace: `Some(None)` when it lasts the month, None when nobody can tell or there is no
    /// limit.
    fn runs_out(&self, rules: &Rules, now: i64) -> Option<Option<i64>> {
        self.percent(rules)?;
        let left = f64::from(rules.allowance_gb) * GB - self.used as f64;
        let day = (now as f64 + left.max(0.0) / self.pace()?.max(1.0)) / DAY_S as f64;
        Some((day < self.ends as f64).then_some(day as i64))
    }
}

/// The count and its rules, held by the server.
pub struct Traffic {
    /// Bytes this server sent over its connections since it started, and of those the ones to people in the shared world.
    sent: AtomicU64,
    world: AtomicU64,
    run: String,
    now: std::sync::Mutex<Now>,
}

struct Now {
    rules: Rules,
    month: Month,
    allowed: Allowed,
    /// What of `world` was counted already.
    world: u64,
    /// The numbers are the network cards' own.
    cards: bool,
}

impl Traffic {
    pub fn load(db: &Storage) -> Traffic {
        let month = db.get_state(MONTH_KEY).ok().flatten().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        let now = Now { rules: Rules::load(db), month, allowed: Allowed::default(), world: 0, cards: false };
        Traffic { sent: AtomicU64::new(0), world: AtomicU64::new(0), run: format!("server {}", unix_s()), now: std::sync::Mutex::new(now) }
    }

    /// `bytes` in one message went out.
    pub fn sent(&self, bytes: usize) {
        self.sent.fetch_add(bytes as u64 + AROUND_A_MESSAGE, Relaxed);
    }

    /// And it was the shared world's.
    pub fn sent_of_the_world(&self, bytes: usize) {
        self.world.fetch_add(bytes as u64 + AROUND_A_MESSAGE, Relaxed);
    }

    fn now(&self) -> std::sync::MutexGuard<'_, Now> {
        self.now.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Look at the counters: what the shared world may take, and what staff are to be told, if anything.
    fn look(&self, rules: Rules, cards: Option<Counters>, people: usize, now_s: i64) -> (Allowed, Option<String>) {
        let mut now = self.now();
        let now = &mut *now;
        let world = self.world.load(Relaxed);
        now.cards = cards.is_some();
        let counters = cards.unwrap_or_else(|| Counters { run: self.run.clone(), sent: self.sent.load(Relaxed), came: 0 });
        let news = now.month.look(&rules, &counters, world - now.world, people, now_s);
        now.world = world;
        now.allowed = now.month.world(&rules, now_s);
        now.rules = rules;
        (now.allowed.clone(), news.map(|percent| now.words(percent, now_s)))
    }

    /// What Server Settings shows.
    pub fn status(&self) -> Value {
        let now = self.now();
        let (m, at) = (&now.month, unix_s());
        let tenth = |n: f64| (n * 10.0).round() / 10.0;
        let lasts = m.runs_out(&now.rules, at);
        json!({
            "rules": now.rules,
            "used_gb": tenth(m.used as f64 / GB),
            "percent": m.percent(&now.rules).map(tenth),
            "ends": date_string(m.ends),
            // "month": it lasts; "until": to that day; null: nobody can tell yet, or there is no limit.
            "lasts": lasts.map(|day| if day.is_some() { "until" } else { "month" }),
            "until": lasts.flatten().map(date_string),
            "gb_a_day": m.pace().map(|p| tenth(p * DAY_S as f64 / GB)),
            "person_kb_s": m.person().map(|p| tenth(p / 1000.0)),
            "counts": if now.cards { "machine" } else { "server" },
            // How many people the shared world takes because of it; 0: nobody new.
            "people": now.allowed.people,
        })
    }

    /// The owner's numbers, and what the host says is used already.
    pub fn change(&self, db: &Storage, changes: &Map<String, Value>, used_gb: Option<u32>) -> Result<(), String> {
        let rules = Rules::change(db, changes)?;
        let mut now = self.now();
        if let Some(gb) = used_gb {
            now.month.used = (f64::from(gb) * GB) as u64;
        }
        let at = unix_s();
        now.month.ends = month_ends(at.div_euclid(DAY_S), rules.begins_on);
        now.allowed = now.month.world(&rules, at);
        now.rules = rules;
        drop(now);
        self.save(db)
    }

    fn save(&self, db: &Storage) -> Result<(), String> {
        let month = json!(self.now().month).to_string();
        db.set_state(MONTH_KEY, &month).map_err(|e| e.to_string())
    }

    /// What the shared world may take now.
    pub fn allowed(&self) -> Allowed {
        self.now().allowed.clone()
    }
}

impl Now {
    /// A notice for staff.
    fn words(&self, percent: u32, now: i64) -> String {
        let gb = |bytes: f64| (bytes / GB).round() as u64;
        let mut words = format!("This server has used {percent}% of this month's traffic: {} of {} GB.", gb(self.month.used as f64), self.rules.allowance_gb);
        match self.month.runs_out(&self.rules, now) {
            Some(Some(day)) => words += &format!(" At this rate it lasts until {}.", date_string(day)),
            Some(None) => words += " At this rate it lasts the month.",
            None => {}
        }
        match self.allowed.people {
            Some(0) => words += &format!(" The shared world takes nobody new until {}, so that the chat and the website go on.", date_string(self.month.ends)),
            Some(n) => words += &format!(" The shared world takes {n} people at once for now, so that it lasts."),
            None => {}
        }
        words + " Server Settings > Traffic this month has the numbers."
    }
}

fn unix_s() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

/// What the machine's network cards have sent and received since it started, from Linux's own files under `root` ("/").
/// Real cards only, where there are any: a bridge or a tunnel counts the same bytes again. None on another system.
fn cards(root: &Path) -> Option<Counters> {
    let read = |file: &Path| std::fs::read_to_string(file).ok().map(|t| t.trim().to_string());
    let run = read(&root.join("proc/sys/kernel/random/boot_id"))?;
    let all: Vec<_> = std::fs::read_dir(root.join("sys/class/net")).ok()?.flatten().filter(|c| c.file_name() != "lo").map(|c| c.path()).collect();
    let real: Vec<_> = all.iter().filter(|c| c.join("device").exists()).cloned().collect();
    let these = if real.is_empty() { all } else { real };
    let sum = |file: &str| these.iter().filter_map(|c| read(&c.join("statistics").join(file))?.parse::<u64>().ok()).sum::<u64>();
    (!these.is_empty()).then(|| Counters { run, sent: sum("tx_bytes"), came: sum("rx_bytes") })
}

/// For as long as the server runs: look, tell the line what the shared world may take, tell staff, save.
pub async fn run(state: Arc<RelayState>) {
    let mut every = tokio::time::interval(Duration::from_secs(LOOK_EVERY_S));
    every.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    for look in 1u64.. {
        every.tick().await;
        let people = state.line().people_inside();
        let (allowed, news) = state.traffic.look(Rules::load(&state.db), cards(Path::new("/")), people, unix_s());
        state.line().allowed = allowed;
        if let Some(words) = news {
            super::handlers::reports::tell_staff(&state, &words, None).await;
            super::backup_stream::alert_channels(&words, "warn");
        }
        if look % SAVE_EVERY == 0 {
            if let Err(e) = state.traffic.save(&state.db) {
                tracing::warn!("The month's traffic was not saved: {e}");
            }
        }
    }
}

#[cfg(test)]
#[path = "traffic_tests.rs"]
mod tests;
