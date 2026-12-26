//! The writer connection's lock (the owner branch's sixth review, L3, 2026-11-21).
//!
//! `Storage::with_conn` and `with_conn_mut` used to take the writer connection with
//! `lock().unwrap()`: a panic inside any closure (a bug in one handler's SQL glue, say) poisoned the
//! mutex, and every later write on the whole relay panicked in turn until it restarted. Now the lock
//! recovers: it takes the inner guard, rolls back a transaction the panicking closure left open (so
//! the next writer never commits half of it), logs it, and clears the poison.
//!
//! WHOEVER HOLDS IT WAITS FOR THE DISK (2026-12-26, docs/design/flood-defense.md section 22): SQLite says "done" to a change only
//! when it is safely written down, up to 157 ms for one chat line where this was measured. The relay has one thread for each
//! processor core, so a core stood still for that long, and everybody's movement on it. So:
//! - [`aside`]: another thread takes over what else that thread had to do, until the database is done;
//! - [`Storage::look_up`]: what is asked all the time, or while the shared world is held, never stands in line behind a change.

use std::sync::MutexGuard;

use rusqlite::Connection;

use super::Storage;

/// Do `f`, which may wait for the disk or for whoever else writes, without keeping anything else on this thread waiting.
pub(super) fn aside<T>(f: impl FnOnce() -> T) -> T {
    use tokio::runtime::{Handle, RuntimeFlavor};
    match Handle::try_current() {
        Ok(here) if here.runtime_flavor() == RuntimeFlavor::MultiThread => tokio::task::block_in_place(f),
        _ => f(),
    }
}

impl Storage {
    /// Read something on a connection of its own, beside whoever writes. Only when all of those are taken for longer than one waits for
    /// them (pool.rs) does it stand in line for the writer's, so "busy" is never an answer. For reading only.
    #[track_caller]
    pub(crate) fn look_up<F, T>(&self, f: F) -> Result<T, rusqlite::Error>
    where
        F: Fn(&Connection) -> Result<T, rusqlite::Error>,
    {
        match self.with_read_conn(&f) {
            Err(e) if e.sqlite_error_code() == Some(rusqlite::ErrorCode::DatabaseBusy) => self.with_conn(f),
            got => got,
        }
    }

    /// The writer connection, locked; recovered if a closure panicked while holding it (this
    /// module's header).
    pub(crate) fn lock_conn(&self) -> MutexGuard<'_, Connection> {
        match self.conn.lock() {
            Ok(guard) => guard,
            Err(poisoned) => {
                let guard = poisoned.into_inner();
                if !guard.is_autocommit() {
                    match guard.execute_batch("ROLLBACK") {
                        Ok(()) => tracing::error!("Storage: a panic while the database was in use left a transaction open; it was rolled back"),
                        Err(e) => tracing::error!("Storage: a panic while the database was in use left a transaction open, and rolling it back failed: {e}"),
                    }
                } else {
                    tracing::error!("Storage: a panic while the database was in use; the connection is used again");
                }
                self.conn.clear_poison();
                guard
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::relay::storage::Storage;
    use std::sync::{mpsc, Arc};
    use std::time::{Duration, Instant};

    /// WHAT IS LOOKED UP ALL THE TIME WAITS FOR NO WRITER: a chat line being written down for good takes as long as the disk
    /// does, and meanwhile every other line's rights, the server's settings and, with the shared world held, the homes of whoever comes in are
    /// still answered.
    #[test]
    fn what_is_looked_up_all_the_time_waits_for_no_writer() {
        let db = Arc::new(Storage::open_temp("look_up_beside_a_writer"));
        db.set_state("a_key", "a value").unwrap();
        let (has_it, got_it) = mpsc::channel();
        let (let_go, may_go) = mpsc::channel::<()>();
        let writer = std::thread::spawn({
            let db = db.clone();
            move || {
                db.with_conn(|_| {
                    has_it.send(()).unwrap();
                    let _ = may_go.recv_timeout(Duration::from_secs(20));
                })
            }
        });
        got_it.recv().unwrap();
        let mut waited = Vec::new();
        let asks: [(&str, fn(&Storage)); 7] = [
            ("a role", |db| assert_eq!(db.role_def("admin").id, "admin")),
            ("the settings", |db| drop(db.get_server_settings().unwrap())),
            ("the server's state", |db| assert_eq!(db.get_state("a_key").unwrap().as_deref(), Some("a value"))),
            ("what lies there", |db| assert!(db.all_lying().unwrap().is_empty())),
            ("the open homes", |db| assert!(db.open_homes("ship").unwrap().is_empty())),
            ("the held homes", |db| assert!(db.held_plots("ship").unwrap().is_empty())),
            ("a home that was let go", |db| assert!(db.home_let_go("ship", "somebody").unwrap().is_none())),
        ];
        for (what, ask) in asks {
            let (done, answered) = mpsc::channel();
            let db = db.clone();
            std::thread::spawn(move || {
                ask(&db);
                let _ = done.send(());
            });
            if answered.recv_timeout(Duration::from_secs(2)).is_err() {
                waited.push(what);
            }
        }
        drop(let_go);
        writer.join().unwrap();
        assert!(waited.is_empty(), "waited for the writer: {waited:?}");
    }

    /// WHOEVER WAITS FOR THE DATABASE HOLDS NOBODY UP: on a server with one thread, something that has to happen every ten
    /// milliseconds goes on while another task is at the database for half a second.
    #[test]
    fn whoever_waits_for_the_database_holds_nobody_up() {
        let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(1).enable_all().build().unwrap();
        let db = Arc::new(Storage::open_temp("aside"));
        let longest = runtime.block_on(async move {
            let beats = tokio::spawn(async {
                let (mut last, mut longest) = (Instant::now(), Duration::ZERO);
                for _ in 0..80 {
                    tokio::time::sleep(Duration::from_millis(10)).await;
                    longest = longest.max(last.elapsed());
                    last = Instant::now();
                }
                longest
            });
            tokio::time::sleep(Duration::from_millis(50)).await;
            let busy = tokio::spawn(async move {
                db.with_conn(|_| std::thread::sleep(Duration::from_millis(500)));
                db.with_conn_mut(|_| std::thread::sleep(Duration::from_millis(500)));
            });
            let longest = beats.await.unwrap();
            busy.await.unwrap();
            longest
        });
        assert!(longest < Duration::from_millis(400), "nothing happened for {longest:?}");
    }

    /// THE STORAGE LOCK RECOVERS AFTER A PANIC INSIDE THE CLOSURE (the sixth review's L3): a bug that
    /// panics inside `with_conn_mut` in the middle of a transaction it opened by hand leaves the
    /// connection usable: the next read and write work, and what the panicking closure wrote is
    /// rolled back, not committed by the next writer.
    ///
    /// Seen red 2026-11-21 (scratchpad ownfix9-red-relay.log) against `lock().unwrap()`: the next
    /// `with_conn` panicked "called `Result::unwrap()` on an `Err` value: PoisonError".
    #[test]
    fn the_storage_lock_recovers_after_a_panic_inside_the_closure() {
        let db = Storage::open_temp("conn_lock_panic");
        db.with_conn(|c| c.execute_batch("CREATE TABLE lock_test (n INTEGER)")).unwrap();
        let hit = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            db.with_conn_mut(|c| {
                c.execute_batch("BEGIN; INSERT INTO lock_test (n) VALUES (1);").unwrap();
                panic!("a bug inside the closure, mid-transaction");
            })
        }));
        assert!(hit.is_err(), "the closure panicked");
        let n: i64 = db.with_conn(|c| c.query_row("SELECT COUNT(*) FROM lock_test", [], |r| r.get(0))).unwrap();
        assert_eq!(n, 0, "what the panicking closure wrote was rolled back");
        db.with_conn_mut(|c| c.execute("INSERT INTO lock_test (n) VALUES (2)", [])).unwrap();
        let n: i64 = db.with_conn(|c| c.query_row("SELECT COUNT(*) FROM lock_test WHERE n = 2", [], |r| r.get(0))).unwrap();
        assert_eq!(n, 1, "and the next write works");
        assert!(db.with_conn(|c| c.is_autocommit()), "no transaction is left open");
    }
}
