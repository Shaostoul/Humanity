//! Who may come into each home (docs/design/who-may-come-in.md, rung 2): the choice of the person who lives
//! there. One row in `game_home_guests` (world_id, plot_id, owner_did, who) for each home whose door is open to
//! friends or to everybody; most homes have none, which is nobody.
//!
//! A row counts only while its person holds that very plot, so a home that goes to somebody else is shut from the
//! first moment. Moving house takes it along (plots.rs `move_plot`). It says nothing of who anybody's friends
//! are: a friend shows the pass their friend gave them (handlers/home_guests.rs).
//!
//! And the copy of a home that visitors are shown (home_copies.rs), in `game_home_copies`: one anybody can read while it is open to
//! everybody and never longer, and a sealed one while it is not. It goes whenever the choice becomes another: it was made for whoever
//! might come in before, and the owner's app sends the next one at once.

//!
//! And where the house stands on a plot whose person's app said so (handlers/home_houses.rs), in `game_houses`: flat boxes, read while
//! its person holds that very plot, and by nobody but the gate.

use super::Storage;
use humanity_core::build_permission::HomeGuests;
use rusqlite::{params, OptionalExtension};
use std::collections::{BTreeSet, HashMap};

/// The one reading of a row: with the plot its person really holds.
const HELD: &str = "FROM game_home_guests g JOIN game_plots p ON p.world_id = g.world_id AND p.plot_id = g.plot_id AND p.owner_did = g.owner_did";
/// The same from the plot's side: a home with no row is there too. Whether it is open to everybody is [`TO_ALL`].
const HOME: &str = "FROM game_plots p LEFT JOIN game_home_guests g ON g.world_id = p.world_id AND g.plot_id = p.plot_id AND g.owner_did = p.owner_did";
const TO_ALL: &str = "COALESCE(g.who, '') = 'everybody'";
/// A house with the plot its person really holds.
const STANDS: &str = "FROM game_houses h JOIN game_plots p ON p.world_id = h.world_id AND p.plot_id = h.plot_id AND p.owner_did = h.owner_did WHERE p.world_id = ?1";
const FORGET_COPY: &str = "DELETE FROM game_home_copies WHERE world_id = ?1 AND owner_did = ?2";

impl Storage {
    /// `owner` opens or shuts the home they hold on `world`, if they hold one.
    pub fn set_home_guests(&self, world: &str, owner: &str, who: HomeGuests) -> Result<(), rusqlite::Error> {
        self.with_conn_mut(|conn| {
            let tx = conn.transaction()?;
            let was: Option<String> = tx.query_row("SELECT who FROM game_home_guests WHERE world_id = ?1 AND owner_did = ?2", params![world, owner], |r| r.get(0)).optional()?;
            tx.execute("DELETE FROM game_home_guests WHERE world_id = ?1 AND owner_did = ?2", params![world, owner])?;
            if who != HomeGuests::Nobody {
                tx.execute(
                    "INSERT INTO game_home_guests (world_id, plot_id, owner_did, who)
                     SELECT world_id, plot_id, owner_did, ?3 FROM game_plots WHERE world_id = ?1 AND owner_did = ?2",
                    params![world, owner, who.as_str()],
                )?;
            }
            if was.as_deref().unwrap_or(HomeGuests::Nobody.as_str()) != who.as_str() {
                tx.execute(FORGET_COPY, params![world, owner])?;
            }
            tx.commit()
        })
    }

    /// The copy of `owner`'s home on `world` goes: nobody may be shown it any more, says their app.
    pub fn forget_home_copy(&self, world: &str, owner: &str) -> Result<(), rusqlite::Error> {
        self.with_conn(|conn| conn.execute(FORGET_COPY, params![world, owner]).map(|_| ()))
    }

    /// The home `owner` holds on `world` whose door is open to more than nobody, and to whom.
    pub fn open_home_of(&self, world: &str, owner: &str) -> Result<Option<(String, HomeGuests)>, rusqlite::Error> {
        self.with_conn(|conn| {
            let sql = format!("SELECT p.plot_id, g.who {HELD} WHERE p.world_id = ?1 AND p.owner_did = ?2");
            let row: Option<(String, String)> = conn.query_row(&sql, params![world, owner], |r| Ok((r.get(0)?, r.get(1)?))).optional()?;
            Ok(row.and_then(|(plot, who)| Some((plot, HomeGuests::read(&who)?))))
        })
    }

    /// Every home of `world` open to everybody. Never whose they are.
    pub fn open_homes(&self, world: &str) -> Result<BTreeSet<String>, rusqlite::Error> {
        self.look_up(|conn| {
            let mut stmt = conn.prepare(&format!("SELECT p.plot_id {HELD} WHERE p.world_id = ?1 AND g.who = ?2"))?;
            let rows = stmt.query_map(params![world, HomeGuests::Everybody.as_str()], |r| r.get(0))?;
            rows.collect()
        })
    }

    /// `boxes` are where the house of `owner` stands on `plot` of `world`, in place of what was said before. False, and nothing is kept, when
    /// that plot is not theirs.
    pub fn keep_house(&self, world: &str, owner: &str, plot: &str, boxes: &str) -> Result<bool, rusqlite::Error> {
        self.with_conn(|conn| {
            let sql = "INSERT OR REPLACE INTO game_houses (world_id, owner_did, plot_id, boxes) SELECT world_id, owner_did, plot_id, ?4 FROM game_plots WHERE world_id = ?1 AND owner_did = ?2 AND plot_id = ?3";
            Ok(conn.execute(sql, params![world, owner, plot, boxes])? > 0)
        })
    }

    /// The plots of `world` whose people's apps said where the house stands, and whose each is.
    pub fn houses(&self, world: &str) -> Result<HashMap<String, String>, rusqlite::Error> {
        self.look_up(|conn| {
            let mut stmt = conn.prepare(&format!("SELECT p.plot_id, p.owner_did {STANDS}"))?;
            let rows = stmt.query_map(params![world], |r| Ok((r.get(0)?, r.get(1)?)))?;
            rows.collect()
        })
    }

    /// Where the house of `owner` stands on their plot, as their app said it.
    pub fn house_of(&self, world: &str, owner: &str) -> Result<Option<String>, rusqlite::Error> {
        self.with_conn(|conn| conn.query_row(&format!("SELECT h.boxes {STANDS} AND p.owner_did = ?2"), params![world, owner], |r| r.get(0)).optional())
    }

    /// Keep `copy` of the home `owner` holds on `world` in place of the one before. False, and nothing is kept, when they
    /// have none, when it is open to everybody and the copy is `sealed`, or when it is not and the copy is not: read with the same
    /// statement that writes it, so a door shut meanwhile counts.
    pub fn keep_home_copy(&self, world: &str, owner: &str, copy: &[u8], sealed: bool) -> Result<bool, rusqlite::Error> {
        self.with_conn(|conn| {
            let sql = format!("INSERT OR REPLACE INTO game_home_copies (world_id, owner_did, copy) SELECT p.world_id, p.owner_did, ?3 {HOME} WHERE p.world_id = ?1 AND p.owner_did = ?2 AND ({TO_ALL}) <> ?4");
            Ok(conn.execute(&sql, params![world, owner, copy, sealed])? > 0)
        })
    }

    /// The copy of the home on `plot`, for somebody whom its door lets in (`let_in`) or, while it is open to everybody, for
    /// anybody. Never whose it is.
    pub fn home_copy(&self, world: &str, plot: &str, let_in: bool) -> Result<Option<Vec<u8>>, rusqlite::Error> {
        self.with_conn(|conn| {
            let sql = format!("SELECT c.copy {HOME} JOIN game_home_copies c ON c.world_id = p.world_id AND c.owner_did = p.owner_did WHERE p.world_id = ?1 AND p.plot_id = ?2 AND (?3 OR {TO_ALL})");
            conn.query_row(&sql, params![world, plot, let_in], |r| r.get(0)).optional()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHIP: &str = "ship";

    /// The choice is of whoever holds the home: it goes with them when they move, somebody who gets the plot
    /// after them starts with a shut door, and somebody with no home has none to open.
    #[test]
    fn an_open_door_goes_with_its_person_and_never_with_the_plot() {
        let db = Storage::open_temp("home_guests");
        let all = ["p1", "p2"];
        db.claim_plot(SHIP, "ann", &all, &["p1"]).unwrap();
        assert_eq!(db.open_home_of(SHIP, "ann").unwrap(), None, "every home starts shut");
        db.set_home_guests(SHIP, "ann", HomeGuests::Everybody).unwrap();
        db.set_home_guests(SHIP, "bo", HomeGuests::Everybody).unwrap();
        assert_eq!(db.open_home_of(SHIP, "bo").unwrap(), None, "Bo has no home");
        assert_eq!(db.open_home_of(SHIP, "ann").unwrap(), Some(("p1".into(), HomeGuests::Everybody)));
        assert_eq!(db.open_homes(SHIP).unwrap(), BTreeSet::from(["p1".to_string()]));

        let moved = db.move_plot(SHIP, "ann", "p2", |p| format!("plot:{p}"), |p| p.clone(), i64::MAX, 0).unwrap();
        assert!(matches!(moved, crate::relay::storage::PlotMove::Moved { .. }), "{moved:?}");
        assert_eq!(db.open_homes(SHIP).unwrap(), BTreeSet::from(["p2".to_string()]), "it moved with her");
        db.claim_plot(SHIP, "bo", &all, &["p1"]).unwrap();
        assert_eq!(db.open_home_of(SHIP, "bo").unwrap(), None, "Bo's door, where hers was, is shut");

        db.set_home_guests(SHIP, "ann", HomeGuests::Friends).unwrap();
        assert!(db.open_homes(SHIP).unwrap().is_empty(), "friends are not everybody");
        assert_eq!(db.open_home_of(SHIP, "ann").unwrap(), Some(("p2".into(), HomeGuests::Friends)));
        db.set_home_guests(SHIP, "ann", HomeGuests::Everybody).unwrap();
        db.release_plot(SHIP, "ann").unwrap();
        db.release_plot(SHIP, "bo").unwrap();
        db.claim_plot(SHIP, "cy", &all, &["p2"]).unwrap();
        assert!(db.open_homes(SHIP).unwrap().is_empty(), "and so is Cy's, who got it after her");
        db.set_home_guests(SHIP, "cy", HomeGuests::Nobody).unwrap();
        assert_eq!(db.open_home_of(SHIP, "cy").unwrap(), None);
    }
}
