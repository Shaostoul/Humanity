//! WHAT PEOPLE PUT DOWN IN THE SHARED WORLD (2026-12-23; docs/design/game-modes.md, section 7.6, rung G1).
//!
//! ```text
//! lying_things (id, owner_key, by_name, home, item, qty, wear, quality, age_s, x, y, z, since_s, since_world_s)
//! thing_moves  (n, public_key, id, home, way, item, qty, wear, quality, age_s, real_day, had)
//! ```
//!
//! ONE ROW IS ONE THING that lies somewhere, and it goes in the same transaction that writes down who has it now. So two
//! people who reach for it at once cannot both have it, and one that a cut line kept from its new owner is still theirs.
//!
//! `thing_moves` is one person's own list of what left them ("down"), came to them ("up") or was brought to their storage
//! ("home"), in the order in which it happened. Their game asks for it after it joins, and puts right whatever its save does
//! not know of. A line is kept for as many days as data/world/giving.ron says, and one that brought them something for as long
//! as their game has not said that it has saved it (`had`): until then the line is the only place that thing is in. Each line has an id of its own and the day only, so the table does not say who gave what to
//! whom: a server keeps no list of who is friends with whom.
//!
//! Erasing an account deletes its lines and exporting it lists them (storage/account.rs).

use humanity_systems::giving::{Goods, Lying, Rules, Way};
use rusqlite::{params, OptionalExtension};

use super::{real_day_now, Storage};

/// When something happens: the real time in seconds, and the shared world's own clock, by which food ages.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Now {
    pub real_s: i64,
    pub world_s: f64,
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
}

/// What became of putting something down.
#[derive(Debug, Clone, PartialEq)]
pub enum PutDown {
    /// It lies there; and these were taken home to make room.
    Lies(Lying, Vec<Gone>),
    /// It was put down before: the answer was lost on the way.
    Already,
    /// That is as many as one person may put down in a day.
    TooMany,
}

/// A row of lying_things.
struct Row {
    lying: Lying,
    home: String,
    since: Now,
}

const COLUMNS: &str = "id, owner_key, by_name, home, item, qty, wear, quality, age_s, x, y, z, since_s, since_world_s";

fn row(r: &rusqlite::Row) -> rusqlite::Result<Row> {
    let goods = Goods { item: r.get(4)?, qty: r.get(5)?, wear: r.get(6)?, quality: r.get(7)?, age_s: r.get(8)? };
    let lying = Lying { id: r.get(0)?, goods, at: [r.get(9)?, r.get(10)?, r.get(11)?], by: r.get(2)?, by_key: r.get(1)? };
    Ok(Row { lying, home: r.get(3)?, since: Now { real_s: r.get(12)?, world_s: r.get(13)? } })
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
    Ok(Gone { id: r.lying.id, to: to.to_string(), home: home.to_string(), line })
}

/// Take these home to whoever put them down.
fn brought_home(tx: &rusqlite::Transaction, rows: Vec<Row>, now: Now, is_food: &dyn Fn(&str) -> bool) -> rusqlite::Result<Vec<Gone>> {
    rows.into_iter()
        .map(|r| {
            let (owner, home) = (r.lying.by_key.clone(), r.home.clone());
            goes_to(tx, r, Way::Home, &owner, &home, now, is_food)
        })
        .collect()
}

impl Storage {
    /// Somebody puts `thing` down, out of the save whose home is `home`. Its `id` is their own game's for it, and it gets
    /// another.
    pub fn put_down(&self, home: &str, thing: Lying, now: Now, rules: &Rules, is_food: &dyn Fn(&str) -> bool) -> Result<PutDown, rusqlite::Error> {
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
            // The oldest of theirs make room for it, and then the oldest of anybody's.
            let mut over = Vec::new();
            for (whose, most) in [(Some(key), rules.most_own), (None, rules.most_all)] {
                let n: usize = tx.query_row("SELECT COUNT(*) FROM lying_things WHERE ?1 IS NULL OR owner_key = ?1", params![whose], |r| r.get(0))?;
                let mut oldest = tx.prepare(&format!("SELECT {COLUMNS} FROM lying_things WHERE ?1 IS NULL OR owner_key = ?1 ORDER BY since_s, id LIMIT ?2"))?;
                let rows: Vec<Row> = oldest.query_map(params![whose, (n + 1).saturating_sub(most) as i64], row)?.collect::<Result<_, _>>()?;
                drop(oldest);
                over.extend(brought_home(&tx, rows, now, is_food)?);
            }
            write_down(&tx, key, home, &Moved { id: thing.id.clone(), way: Way::Down, goods: thing.goods.clone(), had: false })?;
            let lies = Lying { id: new_id(), ..thing.clone() };
            let (g, at) = (&lies.goods, lies.at);
            tx.execute(
                &format!("INSERT INTO lying_things ({COLUMNS}) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)"),
                params![lies.id, key, lies.by, home, g.item, g.qty, g.wear, g.quality, g.age_s, at[0], at[1], at[2], now.real_s, now.world_s],
            )?;
            tx.commit()?;
            Ok(PutDown::Lies(lies, over))
        })
    }

    /// Has `key` put down what their game calls `id`?
    pub fn was_put_down(&self, key: &str, id: &str) -> Result<bool, rusqlite::Error> {
        self.with_conn(|conn| conn.query_row("SELECT EXISTS(SELECT 1 FROM thing_moves WHERE public_key = ?1 AND id = ?2)", params![key, id], |r| r.get(0)))
    }

    /// `key` picks up the thing `id`, into the save whose home is `home`. None: it no longer lies there.
    pub fn pick_up(&self, key: &str, home: &str, id: &str, now: Now, is_food: &dyn Fn(&str) -> bool) -> Result<Option<Gone>, rusqlite::Error> {
        self.with_conn_mut(|conn| {
            let tx = conn.transaction()?;
            let Some(r) = tx.query_row(&format!("SELECT {COLUMNS} FROM lying_things WHERE id = ?1"), params![id], row).optional()? else { return Ok(None) };
            let gone = goes_to(&tx, r, Way::Up, key, home, now, is_food)?;
            tx.commit()?;
            Ok(Some(gone))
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

    /// Take home what has lain there too long, and forget the lines older than `rules` say, but for those that brought
    /// something which no game has saved yet.
    pub fn tidy_up(&self, now: Now, rules: &Rules, is_food: &dyn Fn(&str) -> bool) -> Result<Vec<Gone>, rusqlite::Error> {
        self.with_conn_mut(|conn| {
            let tx = conn.transaction()?;
            let mut late = tx.prepare(&format!("SELECT {COLUMNS} FROM lying_things WHERE since_s <= ?1 ORDER BY since_s, id"))?;
            let rows: Vec<Row> = late.query_map(params![now.real_s - rules.lies_s() as i64], row)?.collect::<Result<_, _>>()?;
            drop(late);
            let gone = brought_home(&tx, rows, now, is_food)?;
            tx.execute("DELETE FROM thing_moves WHERE real_day < ?1 AND (had OR way = ?2)", params![real_day_now() - rules.remember_days, Way::Down.as_str()])?;
            tx.commit()?;
            Ok(gone)
        })
    }

    /// Everything that lies there, oldest first.
    pub fn all_lying(&self) -> Result<Vec<Lying>, rusqlite::Error> {
        self.with_conn(|conn| {
            let mut all = conn.prepare(&format!("SELECT {COLUMNS} FROM lying_things ORDER BY since_s, id"))?;
            let rows = all.query_map([], |r| Ok(row(r)?.lying))?;
            rows.collect()
        })
    }

    /// One that lies there.
    pub fn lying(&self, id: &str) -> Result<Option<Lying>, rusqlite::Error> {
        self.with_conn(|conn| conn.query_row(&format!("SELECT {COLUMNS} FROM lying_things WHERE id = ?1"), params![id], |r| Ok(row(r)?.lying)).optional())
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
