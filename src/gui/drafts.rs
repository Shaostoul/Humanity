//! Words the person has written and not yet sent or saved, every kind in one place (2026-11-28, the
//! batch critic's second review of the phone's install by itself).
//!
//! WHY. Android ends the app to replace it, and an install by itself starts when the person has left
//! the app (src/updater.rs `left_app`). Text typed into a box and not yet sent or saved lives only in
//! the app's memory, so the updater waits while any is held. The first rule looked at three boxes
//! (the chat message, a review, the bug report); a new event's description, a Market listing, a
//! Files form, a proposal, a task, a report's note and an organisation's About were all missed.
//!
//! HOW. [`DRAFTS`] lists every kind, each with the file holding its text box and a check that reads
//! the page's own state when the person leaves (not a flag set while drawing, which would go stale
//! when a form closes on its Save). A check says "unsent" only for words not kept anywhere: a box
//! that started empty and holds words, an open form, or an edit that differs from what was saved.
//! A box whose words are kept as typed (Notes) or that holds no words of the person's own (a pasted
//! code, a secret) is listed in the tests' `NOT_DRAFTS` with why. The test below fails when a file gains a
//! multi-line text box and is in neither list, so a new draft cannot be missed silently.
//!
//! One-line boxes hold words too (the batch critic's third look: a Market listing's title alone was
//! not counted). Each check covers the one-line boxes of words on its page as well (a title, a name,
//! a role, an interest or link not yet added, a review's comment); boxes of numbers, times and search
//! terms are left out, since nothing is lost with them. A state the check cannot compare (a copy of
//! the server's settings being edited while the saved copy is unknown) counts as unsent: the update
//! waits rather than guess.

use crate::gui::GuiState;

/// One kind of words a person writes and the app holds until sent or saved.
pub(crate) struct Draft {
    /// A short name, for the log.
    pub name: &'static str,
    /// The source files holding its text box, from the repository's root.
    pub files: &'static [&'static str],
    /// Whether it holds words not yet sent or saved, now.
    pub unsent: fn(&GuiState) -> bool,
}

fn words(text: &str) -> bool {
    !text.trim().is_empty()
}

/// Every kind of draft the app holds.
pub(crate) static DRAFTS: &[Draft] = &[
    Draft { name: "chat message", files: &["src/gui/pages/chat/composer.rs"], unsent: |gs| words(&gs.chat.chat_input) },
    Draft { name: "chat message being edited", files: &["src/gui/pages/chat/rows.rs"], unsent: |gs| gs.chat.chat_edit_target.is_some() },
    Draft {
        name: "chat report's note",
        files: &["src/gui/pages/chat/report_dialog.rs"],
        unsent: |gs| gs.chat.reports.dialog.as_ref().is_some_and(|d| words(&d.note)),
    },
    Draft { name: "bug report", files: &["src/gui/pages/bugs.rs"], unsent: |_| crate::gui::pages::bugs::unsent_report() },
    Draft { name: "report of why the game stopped", files: &["src/gui/pages/crash.rs"], unsent: |_| crate::gui::pages::crash::unsent() },
    Draft {
        name: "something being given (Give something you made)",
        files: &["src/gui/pages/give_made.rs"],
        unsent: |_| crate::gui::pages::give_made::unsent(),
    },
    Draft {
        name: "calendar event being added or edited",
        files: &["src/gui/pages/calendar.rs"],
        unsent: |_| crate::gui::pages::calendar::unsent_event(),
    },
    Draft { name: "new task", files: &["src/gui/pages/tasks.rs"], unsent: |gs| words(&gs.tools.task_new_title) || words(&gs.tools.task_new_description) },
    Draft {
        name: "new proposal",
        files: &["src/gui/pages/votes.rs"],
        unsent: |gs| words(&gs.governance.votes_new_title) || words(&gs.governance.votes_new_body),
    },
    Draft {
        name: "new Market listing or review",
        files: &["src/gui/pages/market.rs"],
        unsent: |gs| words(&gs.market.listing_new_title) || words(&gs.market.listing_new_description) || words(&gs.market.review_comment_draft),
    },
    Draft { name: "Market shop or offer", files: &["src/gui/pages/market_publish.rs"], unsent: |_| crate::gui::pages::market_publish::unsent() },
    Draft {
        name: "Files form (add, edit or suggest)",
        files: &["src/gui/pages/files/add.rs", "src/gui/pages/files/edit.rs"],
        unsent: |gs| gs.tools.files.form.is_some() || gs.tools.files.suggest.is_some() || gs.tools.files.item.as_ref().is_some_and(|page| page.edit.is_some()),
    },
    Draft {
        name: "Files takedown statement or note",
        files: &["src/gui/pages/files/takedown.rs"],
        unsent: |gs| gs.tools.files.takedown.form.is_some() || gs.tools.files.takedown.notes.values().any(|n| words(n)),
    },
    Draft { name: "file in the app's folder being edited", files: &["src/gui/pages/files/app_folder.rs"], unsent: |gs| gs.tools.files.app_folder.dirty },
    Draft {
        name: "recovery phrase being restored",
        files: &["src/gui/pages/title.rs", "src/gui/pages/settings.rs"],
        unsent: |gs| words(&gs.prefs.settings.seed_phrase_input),
    },
    Draft { name: "organisation's About or pasted card", files: &["src/gui/pages/orgs.rs"], unsent: |gs| crate::gui::pages::orgs::unsent(&gs.chat.orgs_page) },
    Draft {
        name: "profile on this server, or an interest or link typed and not added",
        files: &["src/gui/pages/profile.rs"],
        unsent: |gs| {
            crate::gui::pages::own_profile::unsent_bio(gs)
                || words(&gs.profile.profile_interest_input)
                || words(&gs.profile.profile_links.add_text)
        },
    },
    Draft {
        name: "server settings, a channel's boxes or a new channel",
        files: &["src/gui/pages/server_settings.rs", "src/gui/pages/server_settings/channels.rs"],
        unsent: |gs| {
            let new_channel = words(&gs.servers.server_settings_new_channel.name) || words(&gs.servers.server_settings_new_channel.description);
            // A copy being edited whose saved settings are not known counts (fail safe).
            let edited = match (&gs.servers.server_settings_draft, &gs.servers.server_settings) {
                (Some(draft), Some(saved)) => draft != saved,
                (Some(_), None) => true,
                (None, _) => false,
            };
            new_channel || edited || !gs.servers.server_settings_channel_drafts.is_empty()
        },
    },
    Draft {
        name: "a line of the server's books not yet written down",
        files: &["src/gui/pages/server_settings/books.rs"],
        unsent: |gs| gs.servers.admin_console.books.form.is_some(),
    },
    Draft {
        name: "the home numbers kept aside, not yet kept",
        files: &["src/gui/pages/server_settings/homes.rs"],
        unsent: |gs| gs.servers.admin_console.homes_drafts.contains_key(crate::gui::pages::server_settings::homes::ASIDE),
    },
    Draft { name: "test notes", files: &["src/gui/pages/testing.rs"], unsent: |gs| gs.tools.qa_test_note.values().any(|n| words(n)) },
    Draft { name: "Stuff page's add box, or a list not yet written", files: &["src/gui/pages/stuff.rs"], unsent: |gs| crate::gui::pages::stuff::unsent(gs) },
    Draft { name: "earnings not yet written", files: &["src/gui/pages/earnings.rs"], unsent: |gs| crate::gui::pages::earnings::unsent(gs) },
];

/// Whether the person holds words not yet sent or saved anywhere in the app ([`DRAFTS`]).
pub fn unsent_words(gs: &GuiState) -> bool {
    DRAFTS.iter().any(|d| {
        let unsent = (d.unsent)(gs);
        if unsent {
            log::info!("drafts: the {} ({}) holds words not yet sent or saved", d.name, d.files.join(", "));
        }
        unsent
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Files with a multi-line text box that holds no words to lose, and why (only the test below
    /// reads it: these boxes need no check at leave time).
    static NOT_DRAFTS: &[(&str, &str)] = &[
        ("src/gui/pages/notes.rs", "a note is saved as typed (notes_store::save_if_changed each frame the page draws)"),
        ("src/gui/pages/chat/modals.rs", "a read-only copy shown for selecting and copying, and a pasted group invite code, not words of the person's own"),
        ("src/gui/pages/theme_page/themes.rs", "a theme someone else sent, pasted from where it still is, not words of the person's own"),
        ("src/gui/pages/planet_tuner.rs", "a developer's tuning curve on a desktop dev page; the install by itself is the phone's"),
        ("src/gui/pages/server_settings/continuous_backup.rs", "a host key pasted from another server's Backups panel, not words of the person's own"),
        ("src/gui/widgets/secret_field.rs", "a passphrase or key typed into a secret box, which is never kept, by design"),
    ];

    /// Every file holding a multi-line text box, under src/gui (tests left out).
    fn files_with_text_boxes() -> Vec<String> {
        let root = std::path::Path::new(env!("HUMANITY_REPO_ROOT"));
        let mut out = Vec::new();
        let mut stack = vec![root.join("src/gui")];
        while let Some(dir) = stack.pop() {
            for entry in std::fs::read_dir(&dir).expect("read src/gui").flatten() {
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                    continue;
                }
                let name = path.to_string_lossy().replace('\\', "/");
                // This file names the pattern it looks for; it holds no text box.
                if !name.ends_with(".rs") || name.ends_with("_tests.rs") || name.ends_with("/tests.rs") || name.ends_with("/gui/drafts.rs") {
                    continue;
                }
                let text = std::fs::read_to_string(&path).unwrap_or_default();
                if text.contains("TextEdit::multiline(") {
                    let rel = path.strip_prefix(root).expect("under the repository").to_string_lossy().replace('\\', "/");
                    out.push(rel);
                }
            }
        }
        out.sort();
        out
    }

    /// EVERY MULTI-LINE TEXT BOX IS A KNOWN DRAFT OR SAYS WHY NOT (2026-11-28, the batch critic's
    /// second review): a file that gains a multi-line text box and is in neither DRAFTS nor
    /// NOT_DRAFTS fails here, so the phone's install by itself cannot start over words nobody listed.
    /// Each listed file still has one, so the lists do not rot.
    ///
    /// Seen red 2026-11-28 with only the chat message, the review and the bug report listed (the first
    /// rule): "src/gui/pages/calendar.rs holds a multi-line text box but is neither a draft nor
    /// excused".
    #[test]
    fn every_multi_line_text_box_is_a_known_draft_or_says_why_not() {
        let found = files_with_text_boxes();
        let listed: Vec<&str> = DRAFTS.iter().flat_map(|d| d.files.iter().copied()).chain(NOT_DRAFTS.iter().map(|(f, _)| *f)).collect();
        let missing: Vec<String> =
            found.iter().filter(|f| !listed.contains(&f.as_str())).map(|f| format!("{f} holds a multi-line text box but is neither a draft nor excused")).collect();
        assert!(missing.is_empty(), "{}\n(add it to DRAFTS in src/gui/drafts.rs with a check of its own state, or to NOT_DRAFTS with why)", missing.join("\n"));
        for f in &listed {
            assert!(found.iter().any(|g| g == f), "{f} is listed in src/gui/drafts.rs but holds no multi-line text box any more");
        }
        for (f, why) in NOT_DRAFTS {
            assert!(why.split_whitespace().count() >= 6, "{f}'s excuse is not a reason: {why:?}");
        }
    }

    /// WORDS NOT YET SENT COUNT, WHEREVER THEY ARE TYPED (2026-11-28): a chat message in its box, a
    /// new task, a bug report being written, an open Files form, none saved anywhere, each keep the
    /// install by itself waiting; nothing typed keeps nothing waiting.
    ///
    /// Seen red 2026-11-28 with unsent_words seeing only the review: "a chat message not yet sent is
    /// not words left behind"; and, in this list's form, with the new task's check answering no: "a
    /// new task not yet added is not words left behind"; and with only the listing's description
    /// counted: "a Market listing's title alone is not words left behind"; and with the profile's link
    /// box left out (a RED-CHECK): "a link typed on the profile and not added is not words left
    /// behind".
    #[test]
    fn words_not_yet_sent_count_wherever_they_are_typed() {
        let mut state = crate::gui::GuiState::default();
        crate::gui::pages::bugs::set_draft_for_test("", "");
        assert!(!unsent_words(&state), "nothing typed, yet words left behind");
        state.chat.chat_input = "Can you see this?".into();
        assert!(unsent_words(&state), "a chat message not yet sent is not words left behind");
        state.chat.chat_input.clear();
        state.tools.task_new_description = "Water the beans".into();
        assert!(unsent_words(&state), "a new task not yet added is not words left behind");
        state.tools.task_new_description.clear();
        // A single-line box holds words too: a Market listing's title alone (the third look).
        state.market.listing_new_title = "Ladder to lend".into();
        assert!(unsent_words(&state), "a Market listing's title alone is not words left behind");
        state.market.listing_new_title.clear();
        state.profile.profile_links.add_text = "https://example.org/me".into();
        assert!(unsent_words(&state), "a link typed on the profile and not added is not words left behind");
        state.profile.profile_links.add_text.clear();
        // The Stuff page writes a thing's fields as typed; a name in its add box is kept nowhere yet,
        // and nor is a list whose write failed.
        crate::gui::pages::stuff::set_new_name_for_test("Torque wrench");
        assert!(unsent_words(&state), "a thing's name typed on the Stuff page and not added is not words left behind");
        crate::gui::pages::stuff::set_new_name_for_test("");
        state.tools.stuff.failed = Some(("{}".into(), "the disk is full".into()));
        assert!(unsent_words(&state), "a Stuff list whose write failed is not words left behind");
        state.tools.stuff.failed = None;
        state.tools.earnings.failed = Some(("{}".into(), "the disk is full".into()));
        assert!(unsent_words(&state), "earnings whose write failed are not words left behind");
        state.tools.earnings.failed = None;
        crate::gui::pages::bugs::set_draft_for_test("It crashed when", "");
        assert!(unsent_words(&state), "a bug report being written is not words left behind");
        crate::gui::pages::bugs::set_draft_for_test("", "");
        assert!(!unsent_words(&state), "everything sent, yet words left behind");
    }

    /// AN EDIT WHOSE SAVED COPY IS UNKNOWN COUNTS (2026-11-28, the batch critic's third look: make an
    /// unknown state fail safe): a copy of the server's settings being edited while the saved copy is
    /// not known (the connection dropped) keeps the install by itself waiting, rather than guessing
    /// nothing was changed; opened and not changed, it keeps nothing waiting.
    ///
    /// Seen red 2026-11-28 in a RED-CHECK of the comparison made only when both copies were known (the
    /// check before): "server settings being edited with no saved copy to compare were taken for
    /// nothing typed".
    #[test]
    fn an_edit_whose_saved_copy_is_unknown_counts() {
        let mut state = crate::gui::GuiState::default();
        let saved = crate::relay::storage::ServerSettings::default();
        state.servers.server_settings_draft = Some(saved.clone());
        assert!(unsent_words(&state), "server settings being edited with no saved copy to compare were taken for nothing typed");
        state.servers.server_settings = Some(saved);
        assert!(!unsent_words(&state), "server settings opened and not changed were taken for words left behind");
    }
}
