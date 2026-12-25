//! THE FLEET LEDGER's table: what each player used from the fleet and what they gave it
//! (the operator's decision of 2026-10-04 on question 12 of
//! docs/design/ship-homes-and-logistics.md: "track what they player uses and contributes.
//! That way they can be in the red or black").
//!
//! ```text
//! fleet_ledger (id, public_key, kind, direction, item_id, quantity,
//!               game_time, real_day, give_id, home, adjusted)
//!   INDEX        (public_key, id)                       a player's lines, newest last
//!   UNIQUE INDEX (public_key, give_id) WHERE give_id    a give is recorded once
//! ```
//!
//! One row is one line of a player's ledger: `kind` is an id of data/ship/fleet_ledger.ron
//! ("meal", "item", "item_creative", "power_drawn", "power_returned"), `direction` is "used"
//! or "contributed", copied from the kind when the line is written. A line says what and how
//! many, and nothing here has a price (there is no money in the game): the handler weighs the
//! things in kilograms and counts power in kilowatt-hours (handlers/fleet_ledger.rs).
//!
//! WHEN, AND HOW FINELY (the review of 2026-10-04, finding 10). `real_day` is the real date
//! (unix days, the sealed mailbox's granularity). `game_time` is the shared world's clock
//! ROUNDED DOWN TO THE START OF ITS GAME DAY (handlers/fleet_ledger.rs `LedgerData::line`), so
//! two lines written in one game day carry the same time. At the default clock, real time
//! (1x), a game day is a real day, so a line says when it was written to within a day (the
//! game day need not start when the real day does, so the two together can narrow that to
//! the part of a day they share). A faster clock an admin sets says more: at 72 game seconds
//! to the real second a game day is 20 real minutes, so anyone holding this file can say when
//! a line was written to within about 20 minutes. It is never the minute and second the
//! player ate, which the unrounded clock gave away.
//!
//! `give_id` is chosen by the game for each give, so a give it sends again (after a
//! reconnect, the answer lost on the way) is recorded once: the unique index refuses the
//! second row and `record_fleet_entry` hands back the first. `home` is the id the game keeps
//! with the backpack the give came out of (saved with it), so the game can ask for the gives
//! of ITS home and settle again any its loaded save has not (`fleet_gives_for_home`); no other
//! home's gives are ever handed back to it. `adjusted` is set once, when the game said fewer
//! of a give's items were there to take than the give claimed (`adjust_fleet_give`).
//!
//! A line of a "per day" kind (power, a flow that never stops) is added to the player's line
//! of that kind for that real day instead of becoming a new row each report. A kind with a
//! daily cap (gives) refuses a line past it (`Recorded::OverCap`, nothing written), so no game
//! can write rows without end (finding 11).
//!
//! The relay holds no inventories yet (holdings are increment 8), so what a give says the
//! player handed over is what their game says; the game takes the items out of its own
//! backpack when it sends the give (engine/fleet.rs).
//!
//! Erasing an account deletes its lines and exporting it lists them (storage/account.rs).

use super::{now_millis, Storage};
use rusqlite::{params, OptionalExtension};

/// Unix days, the coarse real date a line carries.
pub fn real_day_now() -> i64 {
    (now_millis() / 86_400_000) as i64
}

/// One line about to be written.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct NewFleetEntry {
    pub kind: String,
    /// "used" or "contributed".
    pub direction: String,
    /// The item the line is about ("" for a meal or power).
    pub item_id: String,
    pub quantity: f64,
    /// The shared world's clock at the start of the game day (see the module doc).
    pub game_time: f64,
    pub real_day: i64,
    /// The game's id for a give; None for anything else.
    pub give_id: Option<String>,
    /// The home a give came from (the game's id for it); "" for anything else.
    pub home: String,
    /// Add to this player's line of the same kind for the same real day (a flow).
    pub per_day: bool,
    /// The most lines of this kind one player may write in one real day; None for no cap.
    pub day_cap: Option<u32>,
}

/// One line as stored.
#[derive(Debug, Clone, PartialEq)]
pub struct FleetEntry {
    /// The row's number. Shared by every player's lines, so it is never sent to a game: the
    /// gap between two of one player's numbers would say how many lines everyone else wrote
    /// in between (finding 8 of the 2026-10-04 review).
    pub id: i64,
    pub kind: String,
    pub direction: String,
    pub item_id: String,
    pub quantity: f64,
    pub game_time: f64,
    pub real_day: i64,
    pub give_id: Option<String>,
    pub home: String,
}

/// What writing a line did.
#[derive(Debug, Clone, PartialEq)]
pub enum Recorded {
    /// A new line (or, for a per-day kind, today's line grown by it).
    New(FleetEntry),
    /// A give whose id this player had already recorded: the line from then, unchanged.
    Already(FleetEntry),
    /// Past this kind's daily cap: nothing was written.
    OverCap,
}

/// A give as the game needs it to settle one again (`fleet_gives_for_home`).
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct FleetGiveRecord {
    pub give_id: String,
    pub item_id: String,
    /// How many the fleet counts: the give's quantity, or fewer once the game said fewer
    /// were there to take (`adjust_fleet_give`).
    pub quantity: f64,
}

/// What `adjust_fleet_give` did.
#[derive(Debug, Clone, PartialEq)]
pub enum Adjusted {
    /// The line now counts fewer.
    Changed(FleetEntry),
    /// Nothing changed: the line was adjusted before, or the game said as many or more were
    /// there (a correction only ever lowers a give, once).
    Unchanged(FleetEntry),
    /// This player recorded no give with that id.
    NotFound,
}

/// How much of one thing one kind of line comes to, over a player's ledger or everyone's.
#[derive(Debug, Clone, PartialEq)]
pub struct FleetSum {
    pub kind: String,
    pub direction: String,
    pub item_id: String,
    pub quantity: f64,
}

/// The whole fleet's totals, for an admin: how many players have a ledger, how many of them
/// are someone other than the admin asking, and their sums.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FleetTotals {
    pub players: i64,
    pub others: i64,
    pub sums: Vec<FleetSum>,
}

/// The sums of the lines `which` picks, in the order each kind first came.
fn sums(conn: &rusqlite::Connection, which: &str, p: &[&dyn rusqlite::ToSql]) -> Result<Vec<FleetSum>, rusqlite::Error> {
    let mut stmt = conn.prepare(&format!("SELECT kind, direction, item_id, SUM(quantity) FROM fleet_ledger {which} GROUP BY kind, direction, item_id ORDER BY MIN(id)"))?;
    let rows = stmt.query_map(p, |r| Ok(FleetSum { kind: r.get(0)?, direction: r.get(1)?, item_id: r.get(2)?, quantity: r.get(3)? }))?;
    rows.collect()
}

fn map_entry(r: &rusqlite::Row) -> rusqlite::Result<FleetEntry> {
    Ok(FleetEntry {
        id: r.get(0)?,
        kind: r.get(1)?,
        direction: r.get(2)?,
        item_id: r.get(3)?,
        quantity: r.get(4)?,
        game_time: r.get(5)?,
        real_day: r.get(6)?,
        give_id: r.get(7)?,
        home: r.get(8)?,
    })
}

const ENTRY_COLUMNS: &str = "id, kind, direction, item_id, quantity, game_time, real_day, give_id, home";

impl Storage {
    /// Write one line of `key`'s ledger, in one transaction: a give whose id is already
    /// recorded for this key is not written again (`Recorded::Already`); a line past its
    /// kind's daily cap is not written (`Recorded::OverCap`); a per-day line is added to
    /// today's line of its kind when there is one.
    pub fn record_fleet_entry(&self, key: &str, e: &NewFleetEntry) -> Result<Recorded, rusqlite::Error> {
        self.with_conn_mut(|conn| {
            let tx = conn.transaction()?;
            if let Some(gid) = e.give_id.as_deref() {
                let had = tx
                    .query_row(
                        &format!("SELECT {ENTRY_COLUMNS} FROM fleet_ledger WHERE public_key = ?1 AND give_id = ?2"),
                        params![key, gid],
                        map_entry,
                    )
                    .optional()?;
                if let Some(had) = had {
                    tx.commit()?;
                    return Ok(Recorded::Already(had));
                }
            }
            if let Some(cap) = e.day_cap {
                let today: i64 = tx.query_row(
                    "SELECT COUNT(*) FROM fleet_ledger WHERE public_key = ?1 AND kind = ?2 AND real_day = ?3",
                    params![key, e.kind, e.real_day],
                    |r| r.get(0),
                )?;
                if today >= i64::from(cap) {
                    tx.commit()?;
                    return Ok(Recorded::OverCap);
                }
            }
            let today: Option<i64> = if e.per_day {
                tx.query_row(
                    "SELECT id FROM fleet_ledger
                     WHERE public_key = ?1 AND kind = ?2 AND real_day = ?3 AND give_id IS NULL
                     ORDER BY id DESC LIMIT 1",
                    params![key, e.kind, e.real_day],
                    |r| r.get(0),
                )
                .optional()?
            } else {
                None
            };
            let id = match today {
                Some(id) => {
                    tx.execute(
                        "UPDATE fleet_ledger SET quantity = quantity + ?1, game_time = ?2 WHERE id = ?3",
                        params![e.quantity, e.game_time, id],
                    )?;
                    id
                }
                None => {
                    tx.execute(
                        "INSERT INTO fleet_ledger
                            (public_key, kind, direction, item_id, quantity, game_time, real_day, give_id, home)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                        params![key, e.kind, e.direction, e.item_id, e.quantity, e.game_time, e.real_day, e.give_id, e.home],
                    )?;
                    tx.last_insert_rowid()
                }
            };
            let row = tx.query_row(&format!("SELECT {ENTRY_COLUMNS} FROM fleet_ledger WHERE id = ?1"), params![id], map_entry)?;
            tx.commit()?;
            Ok(Recorded::New(row))
        })
    }

    /// The line `key`'s give `give_id` wrote, if it was recorded.
    pub fn fleet_give_of(&self, key: &str, give_id: &str) -> Result<Option<FleetEntry>, rusqlite::Error> {
        self.with_conn(|conn| {
            conn.query_row(
                &format!("SELECT {ENTRY_COLUMNS} FROM fleet_ledger WHERE public_key = ?1 AND give_id = ?2"),
                params![key, give_id],
                map_entry,
            )
            .optional()
        })
    }

    /// `key`'s newest `limit` gives from the home `home` (newest first): what the game needs
    /// to settle again a give its loaded save does not list (a crash before the save, or a
    /// snapshot from before the give put back). Only that player's, and only that home's.
    pub fn fleet_gives_for_home(&self, key: &str, home: &str, limit: usize) -> Result<Vec<FleetGiveRecord>, rusqlite::Error> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT give_id, item_id, quantity FROM fleet_ledger
                 WHERE public_key = ?1 AND home = ?2 AND give_id IS NOT NULL
                 ORDER BY id DESC LIMIT ?3",
            )?;
            let rows = stmt.query_map(params![key, home, limit as i64], |r| {
                Ok(FleetGiveRecord { give_id: r.get(0)?, item_id: r.get(1)?, quantity: r.get(2)? })
            })?;
            rows.collect()
        })
    }

    /// The game found only `delivered` of give `give_id`'s items to take (they had left the
    /// backpack some other way first): count the give as that many, ONCE. A correction only ever lowers a give; a second one, or one claiming as many or
    /// more, changes nothing.
    pub fn adjust_fleet_give(&self, key: &str, give_id: &str, delivered: f64) -> Result<Adjusted, rusqlite::Error> {
        self.with_conn_mut(|conn| {
            let tx = conn.transaction()?;
            let found = tx
                .query_row(
                    &format!("SELECT {ENTRY_COLUMNS}, adjusted FROM fleet_ledger WHERE public_key = ?1 AND give_id = ?2"),
                    params![key, give_id],
                    |r| Ok((map_entry(r)?, r.get::<_, bool>(9)?)),
                )
                .optional()?;
            let Some((line, adjusted)) = found else {
                tx.commit()?;
                return Ok(Adjusted::NotFound);
            };
            let delivered = delivered.max(0.0);
            if adjusted || !delivered.is_finite() || delivered >= line.quantity {
                tx.commit()?;
                return Ok(Adjusted::Unchanged(line));
            }
            tx.execute("UPDATE fleet_ledger SET quantity = ?1, adjusted = 1 WHERE id = ?2", params![delivered, line.id])?;
            let row = tx.query_row(&format!("SELECT {ENTRY_COLUMNS} FROM fleet_ledger WHERE id = ?1"), params![line.id], map_entry)?;
            tx.commit()?;
            Ok(Adjusted::Changed(row))
        })
    }

    /// How much of what `key` used and gave, by kind and item, and their newest `recent` lines (newest
    /// first). Only ever `key`'s own: there is no way here to read another player's.
    pub fn fleet_ledger_of(&self, key: &str, recent: usize) -> Result<(Vec<FleetSum>, Vec<FleetEntry>), rusqlite::Error> {
        self.with_conn(|conn| {
            let all = sums(conn, "WHERE public_key = ?1", &[&key])?;
            let mut stmt = conn.prepare(&format!("SELECT {ENTRY_COLUMNS} FROM fleet_ledger WHERE public_key = ?1 ORDER BY id DESC LIMIT ?2"))?;
            let lines = stmt.query_map(params![key, recent as i64], map_entry)?.collect::<Result<Vec<_>, _>>()?;
            Ok((all, lines))
        })
    }

    /// The whole fleet's totals over every player (an admin's view: sums only, no names), and
    /// how many of the players are someone other than `asker` (the handler holds the sums back
    /// when that is too few to hide any one person in them).
    pub fn fleet_totals(&self, asker: &str) -> Result<FleetTotals, rusqlite::Error> {
        self.with_conn(|conn| {
            let (players, others) = conn.query_row(
                "SELECT COUNT(DISTINCT public_key), COUNT(DISTINCT CASE WHEN public_key != ?1 THEN public_key END) FROM fleet_ledger",
                params![asker],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )?;
            Ok(FleetTotals { players, others, sums: sums(conn, "", &[])? })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_db(tag: &str) -> Storage {
        Storage::open_temp(&format!("fleet_{tag}"))
    }

    fn line(kind: &str, direction: &str) -> NewFleetEntry {
        NewFleetEntry {
            kind: kind.into(),
            direction: direction.into(),
            quantity: 1.0,
            game_time: 100.0,
            real_day: 20_000,
            ..Default::default()
        }
    }

    /// ONE PLAYER'S LINES ARE ONLY THEIRS: two players' lines in one table, and each one's
    /// ledger holds its own and sums its own.
    ///
    /// Seen red 2026-10-04 with the key left out of the sums' WHERE.
    #[test]
    fn one_players_ledger_holds_only_their_lines() {
        let db = temp_db("own");
        db.record_fleet_entry("aaaa", &line("meal", "used")).unwrap();
        db.record_fleet_entry("aaaa", &line("item", "contributed")).unwrap();
        db.record_fleet_entry("bbbb", &line("meal", "used")).unwrap();
        let sum = |kind: &str, direction: &str, quantity: f64| FleetSum { kind: kind.into(), direction: direction.into(), item_id: String::new(), quantity };
        let (sums, lines) = db.fleet_ledger_of("bbbb", 20).unwrap();
        assert_eq!(sums, [sum("meal", "used", 1.0)], "B's ledger holds only B's lines");
        assert_eq!(lines.len(), 1);
        let (sums, lines) = db.fleet_ledger_of("aaaa", 20).unwrap();
        assert_eq!(sums, [sum("meal", "used", 1.0), sum("item", "contributed", 1.0)]);
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].kind, "item", "newest first");
        let t = db.fleet_totals("aaaa").unwrap();
        assert_eq!((t.players, t.others, t.sums), (2, 1, vec![sum("meal", "used", 2.0), sum("item", "contributed", 1.0)]));
        drop(db);
    }

    /// A GIVE IS RECORDED ONCE: the same give id sent twice is one line, and the second
    /// write hands back the first; another player may use the same id.
    ///
    /// Seen red 2026-10-04 with the give-id lookup removed (the unique index then refused
    /// the second row, so the write failed instead of answering): "the second write of a
    /// give answers with the first: Err(SqliteFailure(Error { code: ConstraintViolation,
    /// extended_code: 2067 }, Some(\"UNIQUE constraint failed: fleet_ledger.public_key,
    /// fleet_ledger.give_id\")))".
    #[test]
    fn a_give_is_recorded_once() {
        let db = temp_db("give_once");
        let mut give = line("item", "contributed");
        give.item_id = "bread_0".into();
        give.quantity = 2.0;
        give.give_id = Some("g-1".into());
        give.home = "home-a".into();
        let first = match db.record_fleet_entry("aaaa", &give).unwrap() {
            Recorded::New(e) => e,
            other => panic!("the first write is new: {other:?}"),
        };
        let again = db.record_fleet_entry("aaaa", &give);
        assert!(matches!(again, Ok(Recorded::Already(ref e)) if *e == first), "the second write of a give answers with the first: {again:?}");
        assert!(matches!(db.record_fleet_entry("bbbb", &give), Ok(Recorded::New(_))), "another player's give with the same id is theirs");
        assert_eq!(db.fleet_ledger_of("aaaa", 20).unwrap().1.len(), 1, "one line");
        drop(db);
    }

    /// A PER-DAY KIND (power) IS ONE LINE A DAY: reports on one real day grow that day's
    /// line, a new day starts a new one, and a meal is never merged.
    ///
    /// Seen red 2026-10-04 with `per_day` ignored: "three power reports on one day are one
    /// line / left: 3 / right: 1".
    #[test]
    fn a_flow_is_one_line_a_day() {
        let db = temp_db("per_day");
        let mut p = line("power_drawn", "used");
        p.per_day = true;
        for _ in 0..3 {
            db.record_fleet_entry("aaaa", &p).unwrap();
        }
        let lines = db.fleet_ledger_of("aaaa", 20).unwrap().1;
        assert_eq!(lines.len(), 1, "three power reports on one day are one line / left: {} / right: 1", lines.len());
        assert_eq!(lines[0].quantity, 3.0);
        p.real_day += 1;
        db.record_fleet_entry("aaaa", &p).unwrap();
        db.record_fleet_entry("aaaa", &line("meal", "used")).unwrap();
        db.record_fleet_entry("aaaa", &line("meal", "used")).unwrap();
        assert_eq!(db.fleet_ledger_of("aaaa", 20).unwrap().1.len(), 4, "a new day, and two meals");
        drop(db);
    }

    /// A HOME'S GIVES ARE ITS OWN: the game asking for the gives of home A gets A's (newest
    /// first, as many as it asks for), never home B's and never another player's.
    ///
    /// Seen red 2026-10-04 with the home left out of the query's WHERE: "home A's gives only /
    /// left: [\"g-b1\", \"g-a2\", \"g-a1\"] / right: [\"g-a2\", \"g-a1\"]".
    #[test]
    fn a_homes_gives_are_its_own() {
        let db = temp_db("home");
        let give = |id: &str, home: &str| NewFleetEntry {
            item_id: "bread_0".into(),
            give_id: Some(id.into()),
            home: home.into(),
            ..line("item", "contributed")
        };
        db.record_fleet_entry("aaaa", &give("g-a1", "home-a")).unwrap();
        db.record_fleet_entry("aaaa", &give("g-a2", "home-a")).unwrap();
        db.record_fleet_entry("aaaa", &give("g-b1", "home-b")).unwrap();
        db.record_fleet_entry("bbbb", &give("g-x", "home-a")).unwrap();
        let ids: Vec<String> = db.fleet_gives_for_home("aaaa", "home-a", 10).unwrap().into_iter().map(|g| g.give_id).collect();
        assert_eq!(ids, vec!["g-a2".to_string(), "g-a1".to_string()], "home A's gives only / left: {ids:?} / right: [\"g-a2\", \"g-a1\"]");
        assert_eq!(db.fleet_gives_for_home("aaaa", "home-a", 1).unwrap().len(), 1, "as many as asked for");
        assert!(db.fleet_gives_for_home("aaaa", "home-c", 10).unwrap().is_empty());
        drop(db);
    }

    /// A GIVE IS CORRECTED DOWN, ONCE: the game found 1 of a give's 3 loaves to take, so the
    /// give counts 1; a second correction, and one claiming more,
    /// change nothing; an id never given is not found.
    ///
    /// Seen red 2026-10-04 with the `adjusted` check taken out: "a second correction changes
    /// nothing / left: Changed(FleetEntry { id: 1, kind: \"item\", ..., quantity: 0.0, ... }) / right: Unchanged" (the second correction took the give to 0).
    #[test]
    fn a_give_is_corrected_down_once() {
        let db = temp_db("adjust");
        let give = NewFleetEntry { item_id: "bread_0".into(), quantity: 3.0, give_id: Some("g-1".into()), home: "h".into(), ..line("item", "contributed") };
        db.record_fleet_entry("aaaa", &give).unwrap();
        match db.adjust_fleet_give("aaaa", "g-1", 1.0).unwrap() {
            Adjusted::Changed(e) => assert_eq!(e.quantity, 1.0),
            other => panic!("the correction lowers the give: {other:?}"),
        }
        let second = db.adjust_fleet_give("aaaa", "g-1", 0.0).unwrap();
        assert!(matches!(second, Adjusted::Unchanged(_)), "a second correction changes nothing / left: {second:?} / right: Unchanged");
        assert_eq!(db.fleet_ledger_of("aaaa", 5).unwrap().0[0].quantity, 1.0);
        assert_eq!(db.adjust_fleet_give("aaaa", "g-404", 0.0).unwrap(), Adjusted::NotFound);
        assert_eq!(db.fleet_gives_for_home("aaaa", "h", 5).unwrap()[0].quantity, 1.0, "the home's list counts what was delivered");
        // A correction claiming as many as recorded changes nothing either.
        let more = NewFleetEntry { give_id: Some("g-2".into()), ..give.clone() };
        db.record_fleet_entry("aaaa", &more).unwrap();
        assert!(matches!(db.adjust_fleet_give("aaaa", "g-2", 3.0).unwrap(), Adjusted::Unchanged(_)));
        drop(db);
    }

    /// GIVES PAST THE DAILY CAP RECORD NOTHING (finding 11 of the 2026-10-04 review): with a
    /// cap of 3 a day, the fourth give that day is refused and no row is written; a repeat of
    /// a recorded give is still answered; the next real day takes gives again; other kinds,
    /// with no cap, are not counted against it.
    ///
    /// Seen red 2026-10-04 with the cap check taken out of `record_fleet_entry`: "the fourth
    /// give of the day is refused / left: New(FleetEntry { id: 5, kind: \"item\", ..., give_id:
    /// Some(\"g-4\"), home: \"h\" }) / right: OverCap".
    #[test]
    fn gives_beyond_the_daily_cap_record_nothing() {
        let db = temp_db("cap");
        let give = |id: &str, day: i64| NewFleetEntry {
            item_id: "bread_0".into(),
            give_id: Some(id.into()),
            home: "h".into(),
            real_day: day,
            day_cap: Some(3),
            ..line("item", "contributed")
        };
        db.record_fleet_entry("aaaa", &line("meal", "used")).unwrap();
        for id in ["g-1", "g-2", "g-3"] {
            assert!(matches!(db.record_fleet_entry("aaaa", &give(id, 20_000)).unwrap(), Recorded::New(_)));
        }
        let fourth = db.record_fleet_entry("aaaa", &give("g-4", 20_000)).unwrap();
        assert_eq!(fourth, Recorded::OverCap, "the fourth give of the day is refused / left: {fourth:?} / right: OverCap");
        assert_eq!(db.fleet_ledger_of("aaaa", 50).unwrap().1.len(), 4, "no row was written for it");
        assert!(matches!(db.record_fleet_entry("aaaa", &give("g-2", 20_000)).unwrap(), Recorded::Already(_)), "a repeat is still answered");
        assert!(matches!(db.record_fleet_entry("aaaa", &give("g-5", 20_001)).unwrap(), Recorded::New(_)), "the next day takes gives again");
        assert!(matches!(db.record_fleet_entry("bbbb", &give("g-1", 20_000)).unwrap(), Recorded::New(_)), "another player has a cap of their own");
        drop(db);
    }

    /// A SERVER FROM WHEN THE GAME HAD MONEY OPENS: its players' lines still read, without what they were worth in
    /// credits, a new line goes in, and the trades and sell orders are gone from the file (2026-12-24).
    #[test]
    fn a_server_with_the_games_old_money_opens_without_it() {
        let path = humanity_core::test_temp::db("fleet_old_money");
        {
            let conn = rusqlite::Connection::open(&path).unwrap();
            conn.execute_batch(
                "CREATE TABLE fleet_ledger (
                    id INTEGER PRIMARY KEY AUTOINCREMENT, public_key TEXT NOT NULL, kind TEXT NOT NULL, direction TEXT NOT NULL,
                    item_id TEXT NOT NULL DEFAULT '', quantity REAL NOT NULL, value REAL NOT NULL, game_time REAL NOT NULL,
                    real_day INTEGER NOT NULL, give_id TEXT, home TEXT NOT NULL DEFAULT '', adjusted INTEGER NOT NULL DEFAULT 0
                );
                CREATE INDEX idx_fleet_ledger_key ON fleet_ledger(public_key, id);
                CREATE UNIQUE INDEX idx_fleet_ledger_give ON fleet_ledger(public_key, give_id) WHERE give_id IS NOT NULL;
                INSERT INTO fleet_ledger (public_key, kind, direction, item_id, quantity, value, game_time, real_day, give_id, home)
                    VALUES ('aaaa', 'item', 'contributed', 'bread_0', 3.0, 12.5, 100.0, 20000, 'g-1', 'h');
                CREATE TABLE trades (id TEXT PRIMARY KEY, initiator_key TEXT NOT NULL, recipient_key TEXT NOT NULL);
                INSERT INTO trades VALUES ('t-1', 'aaaa', 'bbbb');
                CREATE TABLE trade_orders (id INTEGER PRIMARY KEY, seller_key TEXT NOT NULL);
                CREATE TABLE trade_history (id INTEGER PRIMARY KEY, buyer_key TEXT NOT NULL);",
            )
            .unwrap();
        }
        // The second open finds nothing left to take out.
        for opened in ["first", "second"] {
            let db = Storage::open(&path).unwrap_or_else(|e| panic!("the {opened} open: {e}"));
            let old = db.fleet_give_of("aaaa", "g-1").unwrap().expect("the old line is there");
            assert_eq!((old.item_id.as_str(), old.quantity), ("bread_0", 3.0), "it says what and how many");
            let gone = |sql: &str| db.with_read_conn(|c| Ok(c.prepare(sql).is_err())).unwrap();
            assert!(gone("SELECT value FROM fleet_ledger"), "no line says what it was worth");
            for table in ["trades", "trade_orders", "trade_history"] {
                assert!(gone(&format!("SELECT 1 FROM {table}")), "{table} is gone ({opened} open)");
            }
            db.record_fleet_entry("aaaa", &line("meal", "used")).expect("a new line goes in");
        }
    }
}
