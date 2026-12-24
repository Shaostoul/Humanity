//! Who holds which plot of the ship (increment 1b of
//! docs/design/ship-homes-and-logistics.md, section 5.10).
//!
//! A PLOT is where one household's home goes on the mothership: a cell of the ring,
//! named by it (`r0-32-0`, crates/humanity-ship/src/home_cells.rs `PlotKey`). Where it stands
//! comes from the ship the server and every client generate from data/ship/, never
//! from here. This table holds ownership only:
//!
//! ```text
//! game_plots (world_id, plot_id, owner_did, assigned_at)
//!   PRIMARY KEY (world_id, plot_id)   one holder per plot
//!   UNIQUE      (world_id, owner_did) one plot per player
//! ```
//!
//! `world_id` is the ship's id (data/ship/drums.ron), so a later fleet of ships
//! keeps one row set per ship. `owner_did` is the player's `did:hum:` (from
//! their Dilithium key), so a plot follows the person, not a socket.
//!
//! The two constraints are what make sharing impossible rather than unlikely:
//! two joins at the same moment can never both hold one plot (the primary
//! key), and one player can never hold two (the unique pair). Every claim also
//! runs on the single writer connection, inside one transaction, which reads who
//! holds what once: a claim costs the same however full the ship is.
//!
//! Privacy (design section 5.10): the owner is used for the claim only. No
//! endpoint lists who lives where.

use super::{now_millis, Storage};
use rusqlite::{params, Connection, OptionalExtension};
use std::collections::HashSet;

/// The id a plot is held under: the player's `did:hum:` from their Dilithium key (hex),
/// so a plot follows the person. Hex in either case reads as the same key (a key pasted in
/// upper case is the same person). A key that is not hex (a server bot's `bot_` key) is
/// used as it stands, marked so it can never collide with a DID. Here, beside the table,
/// because an account's erasure and export (storage/account.rs) find its rows by it too.
pub fn plot_owner_id(key: &str) -> String {
    match hex::decode(key) {
        Ok(bytes) if !bytes.is_empty() => humanity_protocol::did::did_for_pubkey(&bytes),
        _ => format!("key:{key}"),
    }
}

/// Every plot of `world` somebody holds.
fn held_on(conn: &Connection, world: &str) -> Result<HashSet<String>, rusqlite::Error> {
    let mut stmt = conn.prepare("SELECT plot_id FROM game_plots WHERE world_id = ?1")?;
    let rows = stmt.query_map(params![world], |r| r.get::<_, String>(0))?;
    rows.collect()
}

/// What came of asking to move house ([`Storage::move_plot`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlotMove {
    /// They hold the plot asked for now; `from` is free.
    Moved { from: String },
    /// They hold no plot on this ship.
    NoHome,
    /// Somebody holds it (they themselves, asked for the plot they live on).
    Taken,
    /// Their last plot was given them less than the wait ago: this many milliseconds are left.
    TooSoon { left_ms: i64 },
}

/// How much of the wait between two moves is left at `now_ms` for a home given at `since`, in ms; 0: none. A
/// clock set back makes nobody wait.
pub fn wait_left_ms(since: i64, now_ms: i64, wait_ms: i64) -> i64 {
    let been = now_ms - since;
    if (0..wait_ms).contains(&been) { wait_ms - been } else { 0 }
}

impl Storage {
    /// Move the home `owner` holds on `world` to the plot `to`, with every building piece kept on it
    /// (`frame_of`: the frame a plot's pieces are kept in, build_frames.rs `plot_frame_id`), unless
    /// someone holds that plot or their last plot was given them less than `wait_ms` before `now_ms`. One
    /// transaction: the home and its pieces are on the new plot, or nothing changed. That time is the row's
    /// `assigned_at`, so the wait outlives a restart.
    pub fn move_plot(&self, world: &str, owner: &str, to: &str, frame_of: fn(&str) -> String, now_ms: i64, wait_ms: i64) -> Result<PlotMove, rusqlite::Error> {
        self.with_conn_mut(|conn| {
            let tx = conn.transaction()?;
            let row: Option<(String, i64)> = tx
                .query_row(
                    "SELECT plot_id, assigned_at FROM game_plots WHERE world_id = ?1 AND owner_did = ?2",
                    params![world, owner],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()?;
            let Some((from, since)) = row else { return Ok(PlotMove::NoHome) };
            // The wait first: someone still waiting learns nothing of who moved in where by asking again and again.
            let left_ms = wait_left_ms(since, now_ms, wait_ms);
            if left_ms > 0 {
                return Ok(PlotMove::TooSoon { left_ms });
            }
            if held_on(&tx, world)?.contains(to) {
                return Ok(PlotMove::Taken);
            }
            tx.execute(
                "UPDATE game_plots SET plot_id = ?3, assigned_at = ?4 WHERE world_id = ?1 AND owner_did = ?2",
                params![world, owner, to, now_ms],
            )?;
            tx.execute("UPDATE world_pieces SET frame = ?3 WHERE world_id = ?1 AND frame = ?2", params![world, frame_of(&from), frame_of(to)])?;
            tx.commit()?;
            Ok(PlotMove::Moved { from })
        })
    }

    /// The plot `owner` holds on `world` when it is one of `all` (every plot of
    /// the ship, whatever its kind), or else the first of `free_order` (in the
    /// ship file's order) that nobody holds, claimed for them now. None when
    /// none of `free_order` is free: the caller makes them a guest.
    ///
    /// Two lists, because a person asks for a KIND of home (ship homes
    /// increment 6: a join's `start`, docs/design/ship-homes-increment-6-plan.md
    /// section 3.5) and the claim looks only among plots of that kind, while a
    /// plot they already hold is theirs whatever they ask for: asking for a
    /// cabin never gives up the homestead you live on. Moving to another kind
    /// is not built (question 2 of that plan).
    ///
    /// A held row whose plot is no longer in `all` (it left the ship)
    /// is dropped and the player claims afresh, so the data stays the one
    /// source of truth for which plots exist.
    pub fn claim_plot(&self, world: &str, owner: &str, all: &[&str], free_order: &[&str]) -> Result<Option<String>, rusqlite::Error> {
        self.with_conn_mut(|conn| {
            let tx = conn.transaction()?;
            let held: Option<String> = tx
                .query_row(
                    "SELECT plot_id FROM game_plots WHERE world_id = ?1 AND owner_did = ?2",
                    params![world, owner],
                    |r| r.get(0),
                )
                .optional()?;
            if let Some(id) = held {
                if all.contains(&id.as_str()) {
                    tx.commit()?;
                    return Ok(Some(id));
                }
                tx.execute(
                    "DELETE FROM game_plots WHERE world_id = ?1 AND owner_did = ?2",
                    params![world, owner],
                )?;
            }
            let taken = held_on(&tx, world)?;
            let claimed = free_order.iter().find(|id| !taken.contains(**id)).map(|id| id.to_string());
            if let Some(id) = &claimed {
                tx.execute(
                    "INSERT INTO game_plots (world_id, plot_id, owner_did, assigned_at) VALUES (?1, ?2, ?3, ?4)",
                    params![world, id, owner, now_millis() as i64],
                )?;
            }
            tx.commit()?;
            Ok(claimed)
        })
    }

    /// The plot `owner` holds on `world`, None when they hold none. Read only: what a person's
    /// own `game_home_request` is answered with (handlers/home_plots.rs `handle_home`), and only
    /// ever their own row.
    pub fn held_by(&self, world: &str, owner: &str) -> Result<Option<String>, rusqlite::Error> {
        Ok(self.held_since(world, owner)?.map(|(plot, _)| plot))
    }

    /// The plot `owner` holds on `world` and when it was given them (ms), which is what the wait between two
    /// moves counts from (`move_plot`).
    pub fn held_since(&self, world: &str, owner: &str) -> Result<Option<(String, i64)>, rusqlite::Error> {
        self.with_conn(|conn| {
            conn.query_row(
                "SELECT plot_id, assigned_at FROM game_plots WHERE world_id = ?1 AND owner_did = ?2",
                params![world, owner],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
        })
    }

    /// Every plot of `world` somebody holds: which, never who.
    pub fn held_plots(&self, world: &str) -> Result<HashSet<String>, rusqlite::Error> {
        self.with_conn(|conn| held_on(conn, world))
    }

    /// How many of `ids` nobody holds on `world`: a count, never who holds the others (design
    /// section 5.10, and plan 3.11 of increment 6: "the free counts are counts").
    pub fn free_of(&self, world: &str, ids: &[&str]) -> Result<u32, rusqlite::Error> {
        let held = self.held_plots(world)?;
        let unique: HashSet<&str> = ids.iter().copied().collect();
        Ok(unique.iter().filter(|id| !held.contains(**id)).count() as u32)
    }

    /// Give back the plot `owner` holds on `world`: Some(its id) when they
    /// held one, None when they held none. The next player without a plot
    /// claims it. Called when an admin releases a plot (Server Settings,
    /// `game_release_plot`) and when a game gives up a plot its home cannot
    /// stand on (`game_leave` with `give_up_plot`). Nothing releases a plot
    /// on its own: when an idle plot should go back is an open question for
    /// the operator (docs/design/ship-homes-and-logistics.md section 9).
    pub fn release_plot(&self, world: &str, owner: &str) -> Result<Option<String>, rusqlite::Error> {
        self.with_conn_mut(|conn| {
            let tx = conn.transaction()?;
            let held: Option<String> = tx
                .query_row(
                    "SELECT plot_id FROM game_plots WHERE world_id = ?1 AND owner_did = ?2",
                    params![world, owner],
                    |r| r.get(0),
                )
                .optional()?;
            tx.execute(
                "DELETE FROM game_plots WHERE world_id = ?1 AND owner_did = ?2",
                params![world, owner],
            )?;
            tx.commit()?;
            Ok(held)
        })
    }

    /// Who holds plot `plot` on `world` (their owner id, `plot_owner_id`), None when nobody
    /// does. For the admin's release by plot id: the relay checks that holder is not in the
    /// world before giving the plot back. Never sent anywhere: no endpoint lists who lives
    /// where (design section 5.10).
    pub fn plot_holder(&self, world: &str, plot: &str) -> Result<Option<String>, rusqlite::Error> {
        self.with_conn(|conn| {
            conn.query_row(
                "SELECT owner_did FROM game_plots WHERE world_id = ?1 AND plot_id = ?2",
                params![world, plot],
                |r| r.get(0),
            )
            .optional()
        })
    }

    /// Give back plot `plot` on `world`, whoever holds it: true when someone did. The
    /// admin's release by plot id (Server Settings, `game_release_plot` naming a plot), for
    /// a plot whose holder's key nobody has any more: after their account was erased the
    /// key is gone from every list, and a plot id is all an admin can name (the third review
    /// of 1b).
    pub fn release_plot_by_id(&self, world: &str, plot: &str) -> Result<bool, rusqlite::Error> {
        self.with_conn(|conn| {
            let n = conn.execute(
                "DELETE FROM game_plots WHERE world_id = ?1 AND plot_id = ?2",
                params![world, plot],
            )?;
            Ok(n > 0)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_db(tag: &str) -> Storage {
        Storage::open_temp(&format!("plots_store_{tag}"))
    }

    const PLOTS: [&str; 2] = ["r0-32-0", "r0-30-0"];

    #[test]
    fn claims_in_order_keeps_what_it_gave_and_fills_up() {
        let db = temp_db("order");
        assert_eq!(db.claim_plot("ship", "did:hum:a", &PLOTS, &PLOTS).unwrap().as_deref(), Some("r0-32-0"));
        assert_eq!(db.claim_plot("ship", "did:hum:b", &PLOTS, &PLOTS).unwrap().as_deref(), Some("r0-30-0"));
        // Asked again, each keeps their own.
        assert_eq!(db.claim_plot("ship", "did:hum:b", &PLOTS, &PLOTS).unwrap().as_deref(), Some("r0-30-0"));
        assert_eq!(db.claim_plot("ship", "did:hum:a", &PLOTS, &PLOTS).unwrap().as_deref(), Some("r0-32-0"));
        // A third player: the ship is full.
        assert_eq!(db.claim_plot("ship", "did:hum:c", &PLOTS, &PLOTS).unwrap(), None);
        // A freed plot goes to the next who asks; releasing names what was freed,
        // and releasing again frees nothing.
        assert_eq!(db.release_plot("ship", "did:hum:a").unwrap().as_deref(), Some("r0-32-0"));
        assert_eq!(db.release_plot("ship", "did:hum:a").unwrap(), None);
        assert_eq!(db.claim_plot("ship", "did:hum:c", &PLOTS, &PLOTS).unwrap().as_deref(), Some("r0-32-0"));
        // Another ship is another row set.
        assert_eq!(db.claim_plot("other", "did:hum:a", &PLOTS, &PLOTS).unwrap().as_deref(), Some("r0-32-0"));
    }

    /// A plot that left the ship file no longer holds anyone: its row is
    /// dropped and the player claims a plot that exists.
    #[test]
    fn a_plot_that_left_the_ship_file_is_dropped() {
        let db = temp_db("left");
        assert_eq!(db.claim_plot("ship", "did:hum:a", &PLOTS, &PLOTS).unwrap().as_deref(), Some("r0-32-0"));
        assert_eq!(db.claim_plot("ship", "did:hum:a", &["r0-30-0", "r0-38-0"], &["r0-30-0", "r0-38-0"]).unwrap().as_deref(), Some("r0-30-0"));
        let rows: i64 = db
            .with_conn(|c| c.query_row("SELECT COUNT(*) FROM game_plots WHERE owner_did = 'did:hum:a'", [], |r| r.get(0)))
            .unwrap();
        assert_eq!(rows, 1, "the old row went");
    }

    /// MOVING HOUSE, THE SERVER'S SIDE (docs/design/ship-homes-and-logistics.md 10.3): Ann's home goes to the plot
    /// she asks for with every piece on it, whoever built it, and her old plot is free at once. Not to a
    /// plot somebody holds, her own included; not twice within the wait, which the row remembers; and a
    /// refusal changes nothing.
    #[test]
    fn a_home_moves_with_its_pieces_once_in_the_wait() {
        let db = temp_db("move");
        let (ann, bo) = ("did:hum:ann", "did:hum:bo");
        let frame = |plot: &str| format!("plot:{plot}");
        let piece = |plot: &str, owner: &str| {
            db.with_conn(|c| {
                c.execute(
                    "INSERT INTO world_pieces (world_id, frame, blueprint_id, pos_x, pos_y, pos_z, rot_x, rot_y, rot_z, rot_w, scale_x, scale_y, scale_z, owner_did, placed_at)
                     VALUES ('ship', ?1, 'wood_wall', 1, 0, 1, 0, 0, 0, 1, 1, 1, 1, ?2, 0)",
                    params![format!("plot:{plot}"), owner],
                )
            })
            .unwrap()
        };
        let pieces = |plot: &str| -> i64 { db.with_conn(|c| c.query_row("SELECT COUNT(*) FROM world_pieces WHERE frame = ?1", params![frame(plot)], |r| r.get(0))).unwrap() };
        let go = |owner: &str, to: &str, now: i64| db.move_plot("ship", owner, to, |p| format!("plot:{p}"), now, 60_000).unwrap();

        assert_eq!(go(ann, "r0-30-0", 0), PlotMove::NoHome);
        db.claim_plot("ship", ann, &PLOTS, &PLOTS).unwrap();
        db.with_conn(|c| c.execute("UPDATE game_plots SET assigned_at = 1000", [])).unwrap();
        piece("r0-32-0", ann);
        piece("r0-32-0", bo);
        assert_eq!(go(ann, "r0-30-0", 60_999), PlotMove::TooSoon { left_ms: 1 }, "her first home counts as a move");
        assert_eq!((db.held_by("ship", ann).unwrap().as_deref(), pieces("r0-32-0")), (Some("r0-32-0"), 2), "and nothing changed");
        assert_eq!(go(ann, "r0-30-0", 61_000), PlotMove::Moved { from: "r0-32-0".into() });
        assert_eq!((db.held_by("ship", ann).unwrap().as_deref(), pieces("r0-32-0"), pieces("r0-30-0")), (Some("r0-30-0"), 0, 2));
        // Her old plot is free: Bo's.
        assert_eq!(db.claim_plot("ship", bo, &PLOTS, &PLOTS).unwrap().as_deref(), Some("r0-32-0"));
        db.with_conn(|c| c.execute("UPDATE game_plots SET assigned_at = 1000 WHERE owner_did = ?1", params![bo])).unwrap();
        assert_eq!(go(bo, "r0-30-0", 900_000), PlotMove::Taken, "Ann lives there");
        assert_eq!(go(bo, "r0-32-0", 900_000), PlotMove::Taken, "and he lives here");
        for to in ["r0-28-0", "r0-32-0"] {
            assert_eq!(go(ann, to, 61_001), PlotMove::TooSoon { left_ms: 59_999 }, "the wait starts again at each move, and tells nobody whether {to} is lived in");
        }
        // A clock set back an hour makes nobody wait an hour.
        assert_eq!(go(ann, "r0-28-0", -3_600_000), PlotMove::Moved { from: "r0-30-0".into() });
    }

    /// The table itself refuses a shared plot and a second plot for one
    /// player, whatever the code above does: the constraints are the guard.
    /// Seen red 2026-10-03 with the UNIQUE (world_id, owner_did) line taken
    /// out of the CREATE: "a second plot for one player is refused by the
    /// table" failed (the insert succeeded).
    #[test]
    fn the_table_refuses_a_shared_plot_and_a_second_plot_for_one_player() {
        let db = temp_db("constraints");
        let insert = |plot: &str, owner: &str| {
            db.with_conn(|c| {
                c.execute(
                    "INSERT INTO game_plots (world_id, plot_id, owner_did, assigned_at) VALUES ('ship', ?1, ?2, 0)",
                    params![plot, owner],
                )
            })
        };
        insert("r0-32-0", "did:hum:a").expect("the first claim");
        assert!(insert("r0-32-0", "did:hum:b").is_err(), "a plot already held is refused by the table");
        assert!(insert("r0-30-0", "did:hum:a").is_err(), "a second plot for one player is refused by the table");
    }

    /// The ship of these tests: two homesteads and three cabins, in the ship file's order.
    const SHIP: [&str; 5] = ["r0-32-0", "r0-30-0", "c1", "c2", "c3"];
    const HOMESTEADS: [&str; 2] = ["r0-32-0", "r0-30-0"];
    const CABINS: [&str; 3] = ["c1", "c2", "c3"];

    /// ASKING FOR A CABIN NEVER GIVES UP THE HOMESTEAD YOU HOLD (ship homes increment 6, plan
    /// 3.5, and section 7's "never cut: keeping a held plot whatever is asked"). Ann holds r0-30-0;
    /// her join asks for a cabin and is answered r0-30-0, her row unchanged, and no cabin is taken for
    /// her. Bo, holding nothing, asking for a cabin, gets the first cabin though r0-32-0 is free; Cy,
    /// asking for a homestead, gets r0-32-0. A plot that left the ship file still goes (it is not in
    /// `all`), and a claim then looks only among the kind asked for.
    ///
    /// Seen red 2026-10-12 with the keep checking `free_order` instead of `all` (the kind's ids
    /// as the only list): "assertion `left == right` failed: Ann's homestead p2 was given up when
    /// she asked for a cabin / left: Some(\"c1\") / right: Some(\"r0-30-0\")".
    #[test]
    fn a_held_plot_is_kept_whatever_kind_is_asked() {
        let db = temp_db("kept_any_kind");
        let (ann, bo, cy) = ("did:hum:ann", "did:hum:bo", "did:hum:cy");
        db.with_conn(|c| c.execute("INSERT INTO game_plots (world_id, plot_id, owner_did, assigned_at) VALUES ('ship', 'r0-30-0', ?1, 0)", params![ann]))
            .expect("Ann holds r0-30-0");
        assert_eq!(
            db.claim_plot("ship", ann, &SHIP, &CABINS).unwrap().as_deref(),
            Some("r0-30-0"),
            "Ann's homestead r0-30-0 was given up when she asked for a cabin"
        );
        assert_eq!(db.held_by("ship", ann).unwrap().as_deref(), Some("r0-30-0"), "her row is unchanged");
        assert_eq!(db.free_of("ship", &CABINS).unwrap(), 3, "no cabin was taken for her");
        assert_eq!(db.claim_plot("ship", bo, &SHIP, &CABINS).unwrap().as_deref(), Some("c1"), "Bo asks for a cabin: the first cabin, though r0-32-0 is free");
        assert_eq!(db.claim_plot("ship", cy, &SHIP, &HOMESTEADS).unwrap().as_deref(), Some("r0-32-0"), "Cy asks for a homestead: r0-32-0");
        assert_eq!(db.claim_plot("ship", bo, &SHIP, &HOMESTEADS).unwrap().as_deref(), Some("c1"), "Bo asking for a homestead keeps his cabin");
        // Every homestead is held now: one more asking for a homestead is a guest, and nothing of
        // another kind is handed out in its place.
        assert_eq!(db.claim_plot("ship", "did:hum:dee", &SHIP, &HOMESTEADS).unwrap(), None, "no homestead free: a guest");
        assert_eq!(db.held_by("ship", "did:hum:dee").unwrap(), None);
        // A plot that left the ship file is let go, and the claim looks among the kind asked for.
        assert_eq!(db.claim_plot("ship", ann, &["r0-32-0", "c1", "c2", "c3"], &CABINS).unwrap().as_deref(), Some("c2"), "r0-30-0 left the ship: Ann gets a cabin");
        assert_eq!(db.plot_holder("ship", "r0-30-0").unwrap(), None, "and her old row went");
    }

    /// THE FREE COUNTS COUNT ONLY PLOTS NOBODY HOLDS, on this ship, among the ids asked about: a
    /// homestead held changes no cabin count, a row on another ship changes nothing here, an id
    /// named twice counts once, and an id the table has never seen is free. A count is all it
    /// says (plan 3.11).
    ///
    /// Seen red 2026-10-12 with `free_of` counting every id it was given, held or not
    /// (`unique.len()`): "assertion `left == right` failed: one cabin held, two free / left: 3 /
    /// right: 2".
    #[test]
    fn free_counts_count_only_plots_nobody_holds() {
        let db = temp_db("free_counts");
        assert_eq!(db.free_of("ship", &CABINS).unwrap(), 3, "an empty ship: every cabin free");
        db.claim_plot("ship", "did:hum:a", &SHIP, &CABINS).unwrap();
        assert_eq!(db.free_of("ship", &CABINS).unwrap(), 2, "one cabin held, two free");
        db.claim_plot("ship", "did:hum:b", &SHIP, &HOMESTEADS).unwrap();
        assert_eq!(db.free_of("ship", &CABINS).unwrap(), 2, "a homestead held changes no cabin count");
        assert_eq!(db.free_of("ship", &HOMESTEADS).unwrap(), 1);
        db.claim_plot("other", "did:hum:c", &SHIP, &CABINS).unwrap();
        assert_eq!(db.free_of("ship", &CABINS).unwrap(), 2, "a cabin held on another ship is not held here");
        assert_eq!(db.free_of("ship", &["c2", "c2", "c3"]).unwrap(), 2, "an id named twice counts once");
        assert_eq!(db.free_of("ship", &[]).unwrap(), 0, "no ids, none free");
        db.claim_plot("ship", "did:hum:d", &SHIP, &CABINS).unwrap();
        db.claim_plot("ship", "did:hum:e", &SHIP, &CABINS).unwrap();
        assert_eq!(db.free_of("ship", &CABINS).unwrap(), 0, "every cabin held");
        assert_eq!(db.claim_plot("ship", "did:hum:f", &SHIP, &CABINS).unwrap(), None, "and the next asking for one is a guest");
    }

    /// Many joins at once, from many threads: every player gets a different
    /// plot, never two the same, and the extras are guests.
    #[test]
    fn simultaneous_claims_never_share_a_plot() {
        let db = temp_db("race");
        let db = std::sync::Arc::new(db);
        let plots: Vec<String> = (1..=8).map(|n| format!("p{n}")).collect();
        let handles: Vec<_> = (0..16)
            .map(|i| {
                let db = db.clone();
                let plots = plots.clone();
                std::thread::spawn(move || {
                    let refs: Vec<&str> = plots.iter().map(|s| s.as_str()).collect();
                    db.claim_plot("ship", &format!("did:hum:{i}"), &refs, &refs).unwrap()
                })
            })
            .collect();
        let got: Vec<Option<String>> = handles.into_iter().map(|h| h.join().unwrap()).collect();
        let held: Vec<&String> = got.iter().flatten().collect();
        let unique: std::collections::HashSet<&&String> = held.iter().collect();
        assert_eq!(held.len(), 8, "eight plots, eight holders: {got:?}");
        assert_eq!(unique.len(), 8, "no plot given twice: {got:?}");
    }
}
