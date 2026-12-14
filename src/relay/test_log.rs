// The relay's log lines, heard by a test (test builds only). Moved here from features.rs's tests on
// 2026-12-13 (BUG-517) so a storage test can hear what the relay says about a stored row it skipped,
// the way features.rs's socket tests hear the relay.

/// Every log line the relay writes on this test's thread while the guard from `listen` lives.
/// `#[tokio::test]` runs on one thread and the relay's tasks run on the test's own runtime, so
/// a subscriber scoped to this thread hears the relay and no other test.
#[derive(Clone, Default)]
pub(crate) struct LogLines(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);
impl std::io::Write for LogLines {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for LogLines {
    type Writer = LogLines;
    fn make_writer(&'a self) -> LogLines {
        self.clone()
    }
}
/// What [`LogLines::listen`] holds while it listens: this thread's subscriber, and a second one
/// that is nobody's default. While only one subscriber exists, `tracing` asks the CURRENT
/// thread's subscriber whether a log line is wanted the first time that line runs anywhere
/// (tracing-core `Rebuilder::JustOne`), and keeps the answer for every thread. A line first run
/// by a test on another thread, which has no subscriber, was then dropped here for good: seen
/// 2026-10-12, when `Game: permit for p1 checked (ok)` never reached this log because another
/// permit check test ran that line first. With two alive it asks both, and both want it.
pub(crate) struct Listening {
    _guard: tracing::subscriber::DefaultGuard,
    _second: tracing::Dispatch,
}
impl LogLines {
    pub(crate) fn listen(&self) -> Listening {
        let sub = tracing_subscriber::fmt().with_writer(self.clone()).with_ansi(false).with_max_level(tracing::Level::TRACE).finish();
        let guard = tracing::subscriber::set_default(sub);
        Listening { _guard: guard, _second: tracing::Dispatch::new(tracing_subscriber::registry()) }
    }
    pub(crate) fn text(&self) -> String {
        String::from_utf8_lossy(&self.0.lock().unwrap()).into_owned()
    }
}
