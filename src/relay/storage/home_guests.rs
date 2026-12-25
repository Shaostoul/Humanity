//! Who may come into each home (docs/design/who-may-come-in.md, rung 2): the choice of the person who lives
//! there. One row in `game_home_guests` (world_id, plot_id, owner_did, who) for each home whose door is open to
//! friends or to everybody; most homes have none, which is nobody.
//!
//! A row counts only while its person holds that very plot, so a home that goes to somebody else is shut from the
//! first moment. Moving house takes it along (plots.rs `move_plot`). It says nothing of who anybody's friends
//! are: a friend shows the pass their friend gave them (handlers/home_guests.rs).

use super::Storage;
use humanity_core::build_permission::HomeGuests;
use rusqlite::{params, OptionalExtension};
use std::collections::BTreeSet;

/// The one reading of a row: with the plot its person really holds.
const HELD: &str = "FROM game_home_guests g JOIN game_plots p ON p.world_id = g.world_id AND p.plot_id = g.plot_id AND p.owner_did = g.owner_did";

impl Storage {
    /// `owner` opens or shuts the home they hold on `world`, if they hold one.
    pub fn set_home_guests(&self, world: &str, owner: &str, who: HomeGuests) -> Result<(), rusqlite::Error> {
        self.with_conn_mut(|conn| {
            let tx = conn.transaction()?;
            tx.execute("DELETE FROM game_home_guests WHERE world_id = ?1 AND owner_did = ?2", params![world, owner])?;
            if who != HomeGuests::Nobody {
                tx.execute(
                    "INSERT INTO game_home_guests (world_id, plot_id, owner_did, who)
                     SELECT world_id, plot_id, owner_did, ?3 FROM game_plots WHERE world_id = ?1 AND owner_did = ?2",
                    params![world, owner, who.as_str()],
                )?;
            }
            tx.commit()
        })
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
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(&format!("SELECT p.plot_id {HELD} WHERE p.world_id = ?1 AND g.who = ?2"))?;
            let rows = stmt.query_map(params![world, HomeGuests::Everybody.as_str()], |r| r.get(0))?;
            rows.collect()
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
