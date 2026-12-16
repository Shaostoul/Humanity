//! The person's synced notification switches as their server sends them (`notification_prefs_data`,
//! v0.641): direct messages, mentions and tasks on or off, quiet hours and their exceptions. Read by
//! the router (engine/frame_ws_poll.rs) into the page state, where THE rule reads them
//! (`decide::Synced`); here since base service rung 1 piece 1d (2026-12-15), so the base service
//! reads them the same way (it was engine/ipc_parse.rs's).

/// Parsed `notification_prefs_data` payload (v0.641). Pulled out of the WS-message match so
/// the parsing is directly testable: a missing/malformed `dm`/`mentions`/`tasks` field must
/// default to `true` (matching the server's own `notification_prefs` table column defaults
/// -- see `src/relay/storage/mod.rs`'s `CREATE TABLE`), never silently default to `false`
/// and mute someone who never asked to be muted.
pub(crate) struct NotifPrefsPayload {
    pub(crate) dm: bool,
    pub(crate) mentions: bool,
    pub(crate) tasks: bool,
    pub(crate) dnd_start: Option<String>,
    pub(crate) dnd_end: Option<String>,
    /// The quiet-hours exceptions (rung 2): off when missing, the server's own default, because an
    /// exception lets MORE through quiet hours, so its safe default is off.
    pub(crate) quiet_friends: bool,
    pub(crate) quiet_mentions: bool,
}

pub(crate) fn parse_notification_prefs(val: &serde_json::Value) -> NotifPrefsPayload {
    NotifPrefsPayload {
        dm: val.get("dm").and_then(|v| v.as_bool()).unwrap_or(true),
        mentions: val.get("mentions").and_then(|v| v.as_bool()).unwrap_or(true),
        tasks: val.get("tasks").and_then(|v| v.as_bool()).unwrap_or(true),
        dnd_start: val.get("dnd_start").and_then(|v| v.as_str()).map(|s| s.to_string()),
        dnd_end: val.get("dnd_end").and_then(|v| v.as_str()).map(|s| s.to_string()),
        quiet_friends: val.get("quiet_friends").and_then(|v| v.as_bool()).unwrap_or(false),
        quiet_mentions: val.get("quiet_mentions").and_then(|v| v.as_bool()).unwrap_or(false),
    }
}

#[cfg(test)]
mod tests {
    use super::parse_notification_prefs;

    #[test]
    fn real_payload_parses_every_field() {
        let v = serde_json::json!({
            "dm": false, "mentions": true, "tasks": false,
            "dnd_start": "22:00", "dnd_end": "07:00",
        });
        let p = parse_notification_prefs(&v);
        assert!(!p.dm);
        assert!(p.mentions);
        assert!(!p.tasks);
        assert_eq!(p.dnd_start.as_deref(), Some("22:00"));
        assert_eq!(p.dnd_end.as_deref(), Some("07:00"));
    }

    #[test]
    fn missing_dnd_is_none_not_a_default_string() {
        let v = serde_json::json!({"dm": true, "mentions": true, "tasks": true});
        let p = parse_notification_prefs(&v);
        assert_eq!(p.dnd_start, None);
        assert_eq!(p.dnd_end, None);
    }

    #[test]
    fn malformed_or_missing_bool_fields_default_to_true_not_false() {
        // Fail OPEN here specifically: a malformed payload must never silently mute
        // someone who never asked to be muted -- true (notified) is the safe default,
        // matching the server's own column defaults.
        let v = serde_json::json!({});
        let p = parse_notification_prefs(&v);
        assert!(p.dm);
        assert!(p.mentions);
        assert!(p.tasks);

        let wrong_type = serde_json::json!({"dm": "yes", "mentions": 1, "tasks": null});
        let p2 = parse_notification_prefs(&wrong_type);
        assert!(p2.dm);
        assert!(p2.mentions);
        assert!(p2.tasks);
    }

    /// The quiet-hours exceptions (rung 2, 2026-10-31) fail CLOSED: an exception lets more through
    /// quiet hours, so a missing or malformed one is off. Seen red 2026-10-31 with `quiet_friends`
    /// read `unwrap_or(true)`.
    #[test]
    fn quiet_hours_exceptions_are_off_unless_the_server_says_on() {
        let p = parse_notification_prefs(&serde_json::json!({}));
        assert!(!p.quiet_friends && !p.quiet_mentions);
        let p = parse_notification_prefs(&serde_json::json!({"quiet_friends": "yes", "quiet_mentions": 1}));
        assert!(!p.quiet_friends && !p.quiet_mentions);
        let p = parse_notification_prefs(&serde_json::json!({"quiet_friends": true, "quiet_mentions": false}));
        assert!(p.quiet_friends && !p.quiet_mentions);
    }
}
