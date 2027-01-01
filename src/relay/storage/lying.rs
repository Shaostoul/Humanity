//! WHAT PEOPLE PUT DOWN IN THE SHARED WORLD, OR HOLD OUT TO SOMEBODY THERE (2026-12-23; docs/design/game-modes.md, section 7.6,
//! rungs G1 and G2).
//!
//! ```text
//! lying_things (id, owner_key, by_name, home, item, qty, wear, quality, age_s, x, y, z, since_s, since_world_s, to_key)
//! thing_moves  (n, public_key, id, home, way, item, qty, wear, quality, age_s, real_day, had)
//! ```
//!
//! ONE ROW IS ONE THING that lies somewhere, and it goes in the same transaction that writes down who has it now. So two
//! people who reach for it at once cannot both have it, and one that a cut line kept from its new owner is still theirs.
//!
//! One that is held out (`to_key`) is one person's to take, and nobody else hears of it. Who that is goes with the row, a minute later at
//! the latest.
//!
//! `thing_moves` is one person's own list of what left them ("down"), came to them ("up") or was brought to their storage
//! ("home") or their hand ("back"), in the order in which it happened. Their game asks for it after it joins, and puts right whatever its save does
//! not know of. A line is kept for as many days as data/world/giving.ron says, and one that brought them something for as long
//! as their game has not said that it has saved it (`had`): until then the line is the only place that thing is in. Each line has an id of its own and the day only, so the table does not say who gave what to
//! whom: a server keeps no list of who is friends with whom.
//!
//! Erasing an account deletes its lines and exporting it lists them (storage/account.rs).

use humanity_systems::giving::{Goods, Rules, Way};
use rusqlite::{params, OptionalExtension};

use super::{real_day_now, Storage};

/// When something happens: the real time in seconds, and the shared world's own clock, by which food ages.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Now {
    pub real_s: i64,
    pub world_s: f64,
}

/// One that lies there, in the ship's metres, as the server knows it. Nobody is sent this: handlers/names_shown.rs `things_told` makes of
/// it what each person may know, and so it cannot be written as JSON.
#[derive(Debug, Clone, PartialEq)]
pub struct Laid {
    pub id: String,
    pub goods: Goods,
    pub at: [f32; 3],
    /// Whose it was: their name, and their key.
    pub by: String,
    pub by_key: String,
    /// It is its owner's still, who is down, and can only be borrowed (handlers/lending.rs).
    pub lent: bool,
}

/// A line of somebody's own list.
#[derive(Debug, Clone, PartialEq)]
pub struct Moved {
    pub id: String,
    pub way: Way,
    pub goods: Goods,
    /// Their game has saved what it brought them.
    pub had: bool,
}

/// Something that has gone from where it lay: its id there, whose list it is on now, for which of their homes, and the line.
#[derive(Debug, Clone, PartialEq)]
pub struct Gone {
    pub id: String,
    pub to: String,
    pub home: String,
    pub line: Moved,
    /// Who held it out and to whom, if it was not there for anybody.
    pub between: Option<[String; 2]>,
}

/// What became of putting something down.
#[derive(Debug, Clone, PartialEq)]
pub enum PutDown {
    /// It lies there; and these were taken home to make room.
    Lies(Laid, Vec<Gone>),
    /// It was put down before: the answer was lost on the way.
    Already,
    /// That is as many as one person may put down in a day.
    TooMany,
    /// They hold something out to somebody already.
    HandsFull,
}

/// A row of lying_things.
struct Row {
    lying: Laid,
    home: String,
    since: Now,
    to: Option<String>,
}

const COLUMNS: &str = "id, owner_key, by_name, home, item, qty, wear, quality, age_s, x, y, z, since_s, since_world_s, to_key";

fn row(r: &rusqlite::Row) -> rusqlite::Result<Row> {
    let goods = Goods { item: r.get(4)?, qty: r.get(5)?, wear: r.get(6)?, quality: r.get(7)?, age_s: r.get(8)? };
    let lying = Laid { id: r.get(0)?, goods, at: [r.get(9)?, r.get(10)?, r.get(11)?], by: r.get(2)?, by_key: r.get(1)?, lent: false };
    Ok(Row { lying, home: r.get(3)?, since: Now { real_s: r.get(12)?, world_s: r.get(13)? }, to: r.get(14)? })
}

fn new_id() -> String {
    format!("{:016x}", rand::random::<u64>())
}

/// Write a line of `key`'s list.
fn write_down(tx: &rusqlite::Transaction, key: &str, home: &str, line: &Moved) -> rusqlite::Result<()> {
    let g = &line.goods;
    tx.execute(
        "INSERT INTO thing_moves (public_key, id, home, way, item, qty, wear, quality, age_s, real_day) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![key, line.id, home, line.way.as_str(), g.item, g.qty, g.wear, g.quality, g.age_s, real_day_now()],
    )?;
    Ok(())
}

/// Take `r` from where it lies and write it on the list of whoever has it now.
fn goes_to(tx: &rusqlite::Transaction, r: Row, way: Way, to: &str, home: &str, now: Now, is_food: &dyn Fn(&str) -> bool) -> rusqlite::Result<Gone> {
    tx.execute("DELETE FROM lying_things WHERE id = ?1", params![r.lying.id])?;
    let mut goods = r.lying.goods;
    if is_food(&goods.item) {
        goods.age_s += (now.world_s - r.since.world_s).max(0.0);
    }
    let line = Moved { id: new_id(), way, goods, had: false };
    write_down(tx, to, home, &line)?;
    let between = r.to.map(|t| [r.lying.by_key, t]);
    Ok(Gone { id: r.lying.id, to: to.to_string(), home: home.to_string(), line, between })
}

/// Take these to whoever put them down: home, or back into their hand if they held it out to somebody.
fn brought_back(tx: &rusqlite::Transaction, rows: Vec<Row>, now: Now, is_food: &dyn Fn(&str) -> bool) -> rusqlite::Result<Vec<Gone>> {
    rows.into_iter()
        .map(|r| {
            let (owner, home) = (r.lying.by_key.clone(), r.home.clone());
            let way = if r.to.is_some() { Way::Back } else { Way::Home };
            goes_to(tx, r, way, &owner, &home, now, is_food)
        })
        .collect()
}

impl Storage {
    /// Somebody puts `thing` down, out of the save whose home is `home`, for anybody or for `to`. Its `id` is their own game's for it, and
    /// it gets another.
    pub fn put_down(&self, home: &str, thing: Laid, to: Option<&str>, now: Now, rules: &Rules, is_food: &dyn Fn(&str) -> bool) -> Result<PutDown, rusqlite::Error> {
        let key = thing.by_key.as_str();
        if self.was_put_down(key, &thing.id)? {
            return Ok(PutDown::Already);
        }
        self.with_conn_mut(|conn| {
            let tx = conn.transaction()?;
            let today: u32 = tx.query_row(
                "SELECT COUNT(*) FROM thing_moves WHERE public_key = ?1 AND real_day = ?2 AND way = ?3",
                params![key, real_day_now(), Way::Down.as_str()],
                |r| r.get(0),
            )?;
            if today >= rules.most_a_day {
                return Ok(PutDown::TooMany);
            }
            let mut over = Vec::new();
            if to.is_some() {
                if tx.query_row("SELECT EXISTS(SELECT 1 FROM lying_things WHERE owner_key = ?1 AND to_key IS NOT NULL)", params![key], |r| r.get(0))? {
                    return Ok(PutDown::HandsFull);
                }
            } else {
                // The oldest of theirs make room for it, and then the oldest of anybody's.
                for (whose, most) in [(Some(key), rules.most_own), (None, rules.most_all)] {
                    let n: usize = tx.query_row("SELECT COUNT(*) FROM lying_things WHERE to_key IS NULL AND (?1 IS NULL OR owner_key = ?1)", params![whose], |r| r.get(0))?;
                    let mut oldest = tx.prepare(&format!("SELECT {COLUMNS} FROM lying_things WHERE to_key IS NULL AND (?1 IS NULL OR owner_key = ?1) ORDER BY since_s, id LIMIT ?2"))?;
                    let rows: Vec<Row> = oldest.query_map(params![whose, (n + 1).saturating_sub(most) as i64], row)?.collect::<Result<_, _>>()?;
                    drop(oldest);
                    over.extend(brought_back(&tx, rows, now, is_food)?);
                }
            }
            write_down(&tx, key, home, &Moved { id: thing.id.clone(), way: Way::Down, goods: thing.goods.clone(), had: false })?;
            let lies = Laid { id: new_id(), ..thing.clone() };
            let (g, at) = (&lies.goods, lies.at);
            tx.execute(
                &format!("INSERT INTO lying_things ({COLUMNS}) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)"),
                params![lies.id, key, lies.by, home, g.item, g.qty, g.wear, g.quality, g.age_s, at[0], at[1], at[2], now.real_s, now.world_s, to],
            )?;
            tx.commit()?;
            Ok(PutDown::Lies(lies, over))
        })
    }

    /// Has `key` put down what their game calls `id`?
    pub fn was_put_down(&self, key: &str, id: &str) -> Result<bool, rusqlite::Error> {
        self.with_conn(|conn| conn.query_row("SELECT EXISTS(SELECT 1 FROM thing_moves WHERE public_key = ?1 AND id = ?2)", params![key, id], |r| r.get(0)))
    }

    /// `key` picks up the thing `id`, into the save whose home is `home`. None: it no longer lies there, or is held out to somebody else.
    pub fn pick_up(&self, key: &str, home: &str, id: &str, now: Now, is_food: &dyn Fn(&str) -> bool) -> Result<Option<Gone>, rusqlite::Error> {
        self.with_conn_mut(|conn| {
            let tx = conn.transaction()?;
            let Some(r) = tx.query_row(&format!("SELECT {COLUMNS} FROM lying_things WHERE id = ?1"), params![id], row).optional()? else { return Ok(None) };
            if r.to.as_deref().is_some_and(|to| to != key) {
                return Ok(None);
            }
            let gone = goes_to(&tx, r, Way::Up, key, home, now, is_food)?;
            tx.commit()?;
            Ok(Some(gone))
        })
    }

    /// `key` does not take what is held out to them under `id`, or takes back what they hold out: it goes back to whoever held it
    /// out. None: there is no such thing between them and anybody.
    pub fn call_off(&self, key: &str, id: &str, now: Now, is_food: &dyn Fn(&str) -> bool) -> Result<Option<Gone>, rusqlite::Error> {
        self.with_conn_mut(|conn| {
            let tx = conn.transaction()?;
            let one = tx.query_row(&format!("SELECT {COLUMNS} FROM lying_things WHERE id = ?1 AND (to_key = ?2 OR (to_key IS NOT NULL AND owner_key = ?2))"), params![id, key], row).optional()?;
            let gone = brought_back(&tx, one.into_iter().collect(), now, is_food)?.pop();
            tx.commit()?;
            Ok(gone)
        })
    }

    /// `key`'s game has saved what the lines `ids` brought to the home `home`.
    pub fn moves_had(&self, key: &str, home: &str, ids: &[String]) -> Result<(), rusqlite::Error> {
        self.with_conn_mut(|conn| {
            let tx = conn.transaction()?;
            for id in ids {
                tx.execute("UPDATE thing_moves SET had = 1 WHERE public_key = ?1 AND home = ?2 AND id = ?3", params![key, home, id])?;
            }
            tx.commit()
        })
    }

    /// Take back what has lain there or been held out too long, and forget the lines older than `rules` say, but for those that brought
    /// something which no game has saved yet.
    pub fn tidy_up(&self, now: Now, rules: &Rules, is_food: &dyn Fn(&str) -> bool) -> Result<Vec<Gone>, rusqlite::Error> {
        self.with_conn_mut(|conn| {
            let tx = conn.transaction()?;
            let mut late = tx.prepare(&format!("SELECT {COLUMNS} FROM lying_things WHERE since_s <= CASE WHEN to_key IS NULL THEN ?1 ELSE ?2 END ORDER BY since_s, id"))?;
            let rows: Vec<Row> = late.query_map(params![now.real_s - rules.lies_s() as i64, now.real_s - rules.offer_s as i64], row)?.collect::<Result<_, _>>()?;
            drop(late);
            let gone = brought_back(&tx, rows, now, is_food)?;
            tx.execute("DELETE FROM thing_moves WHERE real_day < ?1 AND (had OR way = ?2)", params![real_day_now() - rules.remember_days, Way::Down.as_str()])?;
            tx.commit()?;
            Ok(gone)
        })
    }

    /// The world's clock was set, `by` seconds on or back: what lies there is as old as it was.
    pub fn lying_things_clock_moved(&self, by: f64) -> Result<(), rusqlite::Error> {
        self.with_conn(|conn| conn.execute("UPDATE lying_things SET since_world_s = since_world_s + ?1", params![by])).map(|_| ())
    }

    /// Everything that lies there for anybody, oldest first.
    pub fn all_lying(&self) -> Result<Vec<Laid>, rusqlite::Error> {
        self.look_up(|conn| {
            let mut all = conn.prepare(&format!("SELECT {COLUMNS} FROM lying_things WHERE to_key IS NULL ORDER BY since_s, id"))?;
            let rows = all.query_map([], |r| Ok(row(r)?.lying))?;
            rows.collect()
        })
    }

    /// One that lies there, or is held out: and whether it is.
    pub fn lying(&self, id: &str) -> Result<Option<(Laid, bool)>, rusqlite::Error> {
        self.with_conn(|conn| conn.query_row(&format!("SELECT {COLUMNS} FROM lying_things WHERE id = ?1"), params![id], |r| row(r).map(|r| (r.lying, r.to.is_some()))).optional())
    }

    /// `key`'s own list, of the save whose home is `home`, in the order in which it happened.
    pub fn moves_of(&self, key: &str, home: &str) -> Result<Vec<Moved>, rusqlite::Error> {
        self.with_conn(|conn| {
            let mut all = conn.prepare("SELECT id, way, item, qty, wear, quality, age_s, had FROM thing_moves WHERE public_key = ?1 AND home = ?2 ORDER BY n")?;
            let rows = all.query_map(params![key, home], |r| {
                let way = Way::parse(&r.get::<_, String>(1)?).ok_or(rusqlite::Error::InvalidQuery)?;
                Ok(Moved { id: r.get(0)?, way, goods: Goods { item: r.get(2)?, qty: r.get(3)?, wear: r.get(4)?, quality: r.get(5)?, age_s: r.get(6)? }, had: r.get(7)? })
            })?;
            rows.collect()
        })
    }
}

#[cfg(test)]
#[path = "lying_tests.rs"]
mod tests;
