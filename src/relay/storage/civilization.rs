//! The Civilization dashboard's numbers (`get_civilization_stats`, served at `/api/civilization`):
//! population, infrastructure, economy, resources, social and activity counts from the relay's
//! tables.
//! It counts no follows: there is no server-side follow graph to count, and a test keeps it
//! that way.
use super::Storage;
use serde::Serialize;
use std::collections::HashMap;

#[derive(Debug, Serialize)]
pub struct CivilizationStats {
    pub population: PopulationStats,
    pub infrastructure: InfrastructureStats,
    pub economy: EconomyStats,
    pub resources: ResourceStats,
    pub social: SocialStats,
    pub activity: ActivityStats,
}

#[derive(Debug, Serialize)]
pub struct PopulationStats {
    pub total_members: u32,
    pub online_now: u32,
    pub new_this_week: u32,
    pub roles: HashMap<String, u32>,
}

#[derive(Debug, Serialize)]
pub struct InfrastructureStats {
    pub channels: u32,
    pub voice_channels: u32,
    pub projects: u32,
    pub total_messages: u32,
    pub messages_today: u32,
}

#[derive(Debug, Serialize)]
pub struct EconomyStats {
    pub active_listings: u32,
    pub total_reviews: u32,
}

#[derive(Debug, Serialize)]
pub struct ResourceStats {
    pub total_tasks: u32,
    pub tasks_completed: u32,
    pub tasks_in_progress: u32,
    pub tasks_open: u32,
}

#[derive(Debug, Serialize)]
pub struct SocialStats {
    pub total_dms: u32,
}

#[derive(Debug, Serialize)]
pub struct ActivityStats {
    pub most_active_channel: String,
    pub messages_today: u32,
    pub peak_online: u32,
}

impl Storage {
    pub fn get_civilization_stats(&self, online_count: u32) -> CivilizationStats {
        let db = self.lock_conn(); // recovers from a panic elsewhere (conn_lock.rs)
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as i64;
        let today_start = now - (now % (24 * 60 * 60 * 1000));

        // Population
        let total_members: u32 = db
            .query_row("SELECT COUNT(*) FROM server_members", [], |r| r.get(0))
            .unwrap_or(0);
        // `joined_at` is text, as `datetime('now')` writes it, so it is compared with text: beside a number it is always the later one, and
        // everybody who ever joined counted as new.
        let new_this_week: u32 = db
            .query_row("SELECT COUNT(*) FROM server_members WHERE joined_at > datetime('now', '-7 days')", [], |r| r.get(0))
            .unwrap_or(0);

        // Each member's role as the relay enforces it (BUG-564, 2026-12-19): read as the member
        // directory reads it (`members::MEMBER_DIR_ROLE`: the role table, `user_roles`, first), and
        // 'member' for a key with neither. Until then this grouped the member row's own `role`,
        // written once as 'member' at joining, so every admin and moderator was counted a member.
        let roles_sql = format!(
            "SELECT COALESCE({}, 'member') AS r, COUNT(*) FROM server_members m GROUP BY r",
            super::members::MEMBER_DIR_ROLE
        );
        let mut roles = HashMap::new();
        if let Ok(mut stmt) = db.prepare(&roles_sql) {
            if let Ok(rows) = stmt.query_map([], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, u32>(1)?))
            }) {
                for row in rows.flatten() {
                    roles.insert(row.0, row.1);
                }
            }
        }

        // Infrastructure
        let channels: u32 = db
            .query_row("SELECT COUNT(*) FROM channels", [], |r| r.get(0))
            .unwrap_or(0);
        let voice_channels: u32 = db
            .query_row(
                "SELECT COUNT(*) FROM channels WHERE name LIKE '%voice%'",
                [],
                |r| r.get(0),
            )
            .unwrap_or(0);
        let projects: u32 = db
            .query_row("SELECT COUNT(*) FROM projects", [], |r| r.get(0))
            .unwrap_or(0);
        let total_messages: u32 = db
            .query_row("SELECT COUNT(*) FROM messages", [], |r| r.get(0))
            .unwrap_or(0);
        let messages_today: u32 = db
            .query_row(
                "SELECT COUNT(*) FROM messages WHERE timestamp > ?1",
                [today_start],
                |r| r.get(0),
            )
            .unwrap_or(0);

        // Economy
        let active_listings: u32 = db
            .query_row(
                "SELECT COUNT(*) FROM listings WHERE status = 'active'",
                [],
                |r| r.get(0),
            )
            .unwrap_or_else(|_| {
                db.query_row("SELECT COUNT(*) FROM listings", [], |r| r.get(0))
                    .unwrap_or(0)
            });
        let total_reviews: u32 = db
            .query_row("SELECT COUNT(*) FROM listing_reviews", [], |r| r.get(0))
            .unwrap_or(0);

        // Resources (tasks).
        //
        // THESE COUNTED A TABLE THAT DOES NOT EXIST until 2026-09-20. The table
        // is `project_tasks`; `tasks` has never been its name. Every query here
        // ends in `.unwrap_or(0)`, so a `no such table` error was swallowed and
        // the Mission Dashboard reported a flat zero for every task figure, with
        // nothing logged anywhere. The status vocabulary was wrong too:
        // `project_tasks.status` defaults to 'backlog' and the clients write
        // 'backlog', 'in_progress' and 'done' - never 'todo', 'open' or the
        // hyphenated 'in-progress' these asked for.
        let total_tasks: u32 = db
            .query_row("SELECT COUNT(*) FROM project_tasks", [], |r| r.get(0))
            .unwrap_or(0);
        let tasks_completed: u32 = db
            .query_row(
                "SELECT COUNT(*) FROM project_tasks WHERE status = 'done'",
                [],
                |r| r.get(0),
            )
            .unwrap_or(0);
        let tasks_in_progress: u32 = db
            .query_row(
                "SELECT COUNT(*) FROM project_tasks WHERE status = 'in_progress'",
                [],
                |r| r.get(0),
            )
            .unwrap_or(0);
        let tasks_open: u32 = db
            .query_row(
                "SELECT COUNT(*) FROM project_tasks WHERE status = 'backlog'",
                [],
                |r| r.get(0),
            )
            .unwrap_or(0);

        // Social.
        //
        // THERE IS NO FOLLOW COUNT, AND THERE MUST NOT BE ONE. The `follows`
        // table was the last server-side social graph and it was DELETED on
        // 2026-08-24 in the privacy-maximization pass: following is now sealed
        // control DMs plus client-held friendship certificates, verified
        // statelessly, so the relay genuinely cannot know this number. This
        // query survived the deletion and returned 0 through `.unwrap_or(0)`,
        // which read as "nobody follows anybody" rather than as "not knowable".
        // Do not re-add the table to make this work; see the removed-tables note
        // in CLAUDE.md. The answer carried a `total_follows` fixed at 0 until
        // 2026-12-18; it went once neither app showed it.
        // Same story, twice over: the column is `channel_id`, not `channel`, and
        // DMs have not lived in `messages` since the sealed-sender cutover of
        // 2026-08-23. They are in `dm_mailbox`, which deliberately has no sender
        // column and expires. Counting the mailbox is the honest replacement: it
        // is undelivered-or-unexpired mail, not lifetime DMs, and it cannot be
        // attributed to anyone.
        let total_dms: u32 = db
            .query_row(
                "SELECT COUNT(*) FROM dm_mailbox WHERE content <> ''",
                [],
                |r| r.get(0),
            )
            .unwrap_or(0);

        // Activity. The busiest channel anyone may read: /api/civilization is public, and a
        // members' channel's name is theirs to share (docs/design/chat-access.md). BUG-232: this
        // asked for a `channel` column, which `messages` has never had (it is `channel_id`), so it
        // always fell back.
        let most_active_channel: String = db
            .query_row(
                "SELECT m.channel_id FROM messages m JOIN channels c ON c.id = m.channel_id
                 WHERE c.read_level = 'anyone'
                 GROUP BY m.channel_id ORDER BY COUNT(*) DESC LIMIT 1",
                [],
                |r| r.get(0),
            )
            .unwrap_or_else(|_| humanity_protocol::chat_access::MAIN_CHANNEL.to_string());

        CivilizationStats {
            population: PopulationStats {
                total_members,
                online_now: online_count,
                new_this_week,
                roles,
            },
            infrastructure: InfrastructureStats {
                channels,
                voice_channels,
                projects,
                total_messages,
                messages_today,
            },
            economy: EconomyStats {
                active_listings,
                total_reviews,
            },
            resources: ResourceStats {
                total_tasks,
                tasks_completed,
                tasks_in_progress,
                tasks_open,
            },
            social: SocialStats {
                total_dms,
            },
            activity: ActivityStats {
                most_active_channel,
                messages_today,
                peak_online: online_count,
            },
        }
    }
}

#[cfg(test)]
mod civilization_counter_tests {
    use super::*;

    fn test_storage() -> Storage {
        Storage::open_temp("civ")
    }

    /// The population's roles are the ones the server enforces (BUG-564, 2026-12-19): `user_roles`,
    /// which `/admin`, `/mod` and the rest write (`Storage::set_role`), read through the member
    /// directory's own expression (`members::MEMBER_DIR_ROLE`), not the member row's `role`, which is
    /// written once, as 'member', when someone joins and never changed (BUG-557's fault, in the
    /// directory). Every member is counted once, so the roles add up to the members; a role held by a
    /// key that never joined is no member's.
    ///
    /// Seen red 2026-12-19 before the fix: "the population's roles are the ones set_role gave" with
    /// left {"member": 4} and right {"mod": 1, "admin": 1, "member": 2}: all four counted members.
    #[test]
    fn the_population_counts_the_roles_the_server_enforces() {
        let db = test_storage();
        for (key, name) in [("KEY_ANN", "ann"), ("KEY_BEN", "ben"), ("KEY_CAT", "cat"), ("KEY_DAN", "dan")] {
            db.register_name(name, key).unwrap();
            db.join_server(key, name).unwrap();
        }
        db.set_role("KEY_ANN", "admin").unwrap();
        db.set_role("KEY_BEN", "mod").unwrap();
        db.set_role("KEY_EVE", "mod").unwrap(); // a moderator's key that never joined this server
        let population = db.get_civilization_stats(0).population;
        let want: HashMap<String, u32> = [("admin", 1), ("mod", 1), ("member", 2)].into_iter().map(|(r, n)| (r.to_string(), n)).collect();
        assert_eq!(population.roles, want, "the population's roles are the ones set_role gave");
        assert_eq!(population.roles.values().sum::<u32>(), population.total_members, "every member counted once");
    }

    /// "+n this week" is who joined in the last seven days, not everybody (2026-12-31: united-humanity.us said 109 of 109).
    #[test]
    fn new_this_week_is_who_joined_this_week() {
        let db = test_storage();
        for (key, name, days) in [("KEY_ANN", "ann", 0), ("KEY_BEN", "ben", 6), ("KEY_CAT", "cat", 8), ("KEY_DAN", "dan", 200)] {
            db.join_server(key, name).unwrap();
            db.with_conn(|c| c.execute("UPDATE server_members SET joined_at = datetime('now', ?2) WHERE public_key = ?1", [key.to_string(), format!("-{days} days")]))
                .unwrap();
        }
        let population = db.get_civilization_stats(0).population;
        assert_eq!((population.total_members, population.new_this_week), (4, 2), "ann and ben joined this week, cat and dan before");
    }

    /// THE DASHBOARD MUST COUNT TASKS THAT EXIST.
    ///
    /// Every counter in `get_civilization_stats` ends in `.unwrap_or(0)`, so a
    /// query against a table that does not exist returns a perfectly ordinary
    /// zero and nothing is logged. Four of them asked for `FROM tasks`, which
    /// has never been the table's name - it is `project_tasks` - so the
    /// Mission Dashboard reported a flat zero for every task figure and read
    /// to a user as "nobody has made any tasks" rather than as "we asked the
    /// wrong question".
    ///
    /// The status vocabulary was wrong in the same way: these asked for
    /// 'todo', 'open' and the hyphenated 'in-progress', while the schema
    /// defaults to 'backlog' and the clients write 'backlog', 'in_progress'
    /// and 'done'. So even against the right table three of the four would
    /// have stayed at zero.
    ///
    /// PROVEN RED: change any of the four queries back to `FROM tasks`, or a
    /// status back to 'todo' / 'in-progress', and this fails on that figure.
    #[test]
    fn the_dashboard_counts_tasks_that_exist_in_every_status() {
        let db = test_storage();
        db.register_name("Ann", "ann_key").unwrap();
        db.create_task("done one", "", "done", "medium", None, "ann_key", "").unwrap();
        db.create_task("doing one", "", "in_progress", "medium", None, "ann_key", "").unwrap();
        db.create_task("backlog one", "", "backlog", "medium", None, "ann_key", "").unwrap();
        db.create_task("backlog two", "", "backlog", "medium", None, "ann_key", "").unwrap();

        let s = db.get_civilization_stats(0);
        assert_eq!(s.resources.total_tasks, 4, "four tasks exist; a zero here means the query missed the table");
        assert_eq!(s.resources.tasks_completed, 1, "one is done");
        assert_eq!(s.resources.tasks_in_progress, 1, "one is in_progress (underscore, not hyphen)");
        assert_eq!(s.resources.tasks_open, 2, "two are backlog");
    }

    /// The busiest channel anyone may read is the one named (BUG-232). The query asked for a
    /// `channel` column that `messages` does not have, so it always fell back to #global. A
    /// busier members' channel is never named: /api/civilization is public.
    ///
    /// PROVEN RED (2026-11-03): with the old query it named "global" (the fallback), not
    /// "feedback"; without the read-level join it named "team", the members' channel.
    #[test]
    fn the_most_active_channel_is_the_busiest_one_anyone_may_read() {
        use humanity_protocol::chat_access::{PostLevel, ReadLevel};
        let db = test_storage();
        for id in ["feedback", "team"] {
            db.create_channel(id, id, None, "system", PostLevel::Members).unwrap();
        }
        db.set_channel_access("feedback", ReadLevel::Anyone, PostLevel::Members).unwrap();
        let lines = [("feedback", 2), ("team", 5)];
        let conn = db.lock_conn();
        let mut ts = 1_793_700_000_000i64;
        for (channel, n) in lines {
            for _ in 0..n {
                ts += 1;
                conn.execute(
                    "INSERT INTO messages (msg_type, from_key, from_name, content, timestamp, raw_json, channel_id)
                     VALUES ('chat', 'pk', 'Ann', 'hello', ?1, '{}', ?2)",
                    rusqlite::params![ts, channel],
                )
                .unwrap();
            }
        }
        drop(conn);
        let s = db.get_civilization_stats(0);
        assert_eq!(s.activity.most_active_channel, "feedback", "the busiest channel anyone may read");
    }

    /// The relay CANNOT know a follow count, so its answer carries none.
    ///
    /// `follows` was the last server-side social graph and it was deleted on
    /// 2026-08-24: following is sealed control DMs plus client-held friendship
    /// certificates verified statelessly. The old query survived the deletion
    /// and returned 0 through `.unwrap_or(0)`, which is indistinguishable from
    /// a real zero, and a `total_follows` fixed at 0 stayed in the answer until
    /// 2026-12-18, after both apps had stopped showing it. This pins both halves:
    /// no follow count in what `/api/civilization` serves, and no `follows`
    /// table, so whoever re-adds the table to make a number appear meets this
    /// test and reads why first.
    ///
    /// Seen red 2026-12-18, before the field went: "the answer counts follows it
    /// cannot know: {... \"social\":{\"total_follows\":0,\"total_dms\":0} ...}".
    #[test]
    fn there_is_no_server_side_follow_graph_to_count() {
        let db = test_storage();
        let answer = serde_json::to_string(&db.get_civilization_stats(0)).unwrap();
        assert!(!answer.contains("follow"), "the answer counts follows it cannot know: {answer}");

        let exists: i64 = db
            .conn
            .lock()
            .unwrap()
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'follows'",
                [],
                |r| r.get(0),
            )
            .unwrap_or(0);
        assert_eq!(
            exists, 0,
            "a `follows` table is back. It was deleted on purpose (privacy maximization, \
             2026-08-24) - following lives in sealed control DMs and client-held \
             certificates. See the removed-tables note in CLAUDE.md before re-adding it."
        );
    }
}
