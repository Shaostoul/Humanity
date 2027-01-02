//! The admin console's state (`GuiState.servers.admin_console`, 2026-10-22): Server Settings'
//! topics Warnings, Linked servers and Every action, and the admin log, all drawn from
//! what the connected server answers through its action registry (src/relay/admin/,
//! docs/design/in-app-ops.md). The views are kept as the JSON the server sent, so a field the
//! server adds reaches the panel without a type change here.

use std::collections::HashMap;
use std::sync::mpsc::{channel, Receiver, Sender};

/// An answer from a worker thread.
pub enum AdminReply {
    /// GET /api/admin/actions, parsed.
    Registry { server: String, result: Result<crate::relay::admin::Registry, String> },
    /// POST /api/admin/actions/run: the server's whole answer, or why there was none.
    Ran { server: String, action: String, result: Result<serde_json::Value, String> },
}

/// A new alert channel, or a change to one, as typed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AlertDraft {
    pub kind: String,
    pub label: String,
    pub address: String,
    pub chat_id: String,
}

/// What the console holds between frames.
pub struct AdminConsoleState {
    pub tx: Sender<AdminReply>,
    pub rx: Receiver<AdminReply>,
    /// Requests sent and not yet answered.
    pub in_flight: usize,
    /// The server the views below came from; when the app talks to another, they are dropped.
    pub server: String,
    pub registry: Option<crate::relay::admin::Registry>,
    pub registry_status: String,
    /// `alerts.*`'s view: `{channels, file, kinds}`.
    pub alerts: Option<serde_json::Value>,
    /// The last alert action's sentence, and whether it worked.
    pub alerts_status: (bool, String),
    pub alert_draft: AlertDraft,
    /// The alert channel being changed, and what has been typed for it.
    pub alert_edit: Option<(usize, AlertDraft)>,
    /// `federation.*`'s view: `{peers, channels, own_key, local_room_guaranteed}`.
    pub federation: Option<serde_json::Value>,
    pub federation_status: (bool, String),
    pub fed_add_url: String,
    pub fed_add_name: String,
    pub fed_add_key: String,
    pub fed_add_key_name: String,
    /// `flood.*`'s view (src/relay/flood.rs `status`): `{settings, attack, slots, counts}`.
    pub flood: Option<serde_json::Value>,
    pub flood_status: (bool, String),
    /// Whose allowance is shown there, by its place in `flood::TIERS`.
    pub flood_tier: usize,
    /// The numbers typed in the forms over an action, and what their last Save replaced (pages/server_settings/numbers.rs).
    pub numbers: HashMap<String, crate::gui::pages::server_settings::numbers::Form>,
    /// `line.*`'s view (src/relay/world_line.rs `status`): `{rules, in_world, waiting, freed}`.
    pub line: Option<serde_json::Value>,
    pub line_status: (bool, String),
    /// `traffic.*`'s view (src/relay/traffic.rs `status`).
    pub traffic: Option<serde_json::Value>,
    pub traffic_status: (bool, String),
    /// `system.servers`'s rows (src/relay/admin/servers.rs), and what each of the others told this app itself: None, it
    /// tells us nothing (server_settings/all_servers.rs).
    pub servers: Option<serde_json::Value>,
    pub servers_status: (bool, String),
    pub servers_told: HashMap<String, Option<crate::gui::RelayAdminStats>>,
    pub servers_asked: HashMap<String, Receiver<Result<crate::gui::RelayAdminStats, String>>>,
    /// `homes.*`'s view (src/relay/admin/homes.rs): `{rules}`, and the panel's typed numbers.
    pub homes: Option<serde_json::Value>,
    pub homes_status: (bool, String),
    pub homes_drafts: HashMap<String, String>,
    /// `log.recent`'s entries, newest first.
    pub log: Option<Vec<serde_json::Value>>,
    pub log_status: String,
    /// The word typed to go ahead with a destructive one.
    pub confirm_typed: String,
    /// Every admin action: the action whose form is open, its inputs as typed, and the last
    /// sentence each action answered with (and whether it worked).
    pub open_action: Option<String>,
    pub forms: HashMap<String, HashMap<String, String>>,
    pub results: HashMap<String, (bool, String)>,
    /// What each action last answered with (its `data`).
    pub answers: HashMap<String, serde_json::Value>,
    /// Presses whose answer is said on the page once it is here (pages/server_settings/doing.rs).
    pub doing: Vec<crate::gui::pages::server_settings::doing::Doing>,
    /// The search box over every admin action.
    pub filter: String,
    /// Gameplay rules (2026-11-21, pages/gameplay_rules_admin.rs): the admin's unapplied pick,
    /// None while it follows the server's.
    pub rules_draft: Option<crate::relay::storage::GameplayRules>,
    /// The server's books (2026-12-22, pages/server_settings/books.rs): the open form and the preview.
    pub books: crate::gui::pages::server_settings::books::Editor,
    /// What giving goes to (2027-01-01, pages/server_settings/giving.rs): the open form.
    pub giving: crate::gui::pages::server_settings::giving::Editor,
    /// Who runs this server (2026-11-30, pages/server_settings/operator.rs): the public route's
    /// answer, and the owner's form.
    pub operator: crate::gui::pages::server_settings::operator::OperatorPanel,
    /// In a test, what the server was asked to run, in place of asking it: the action, its inputs and its word.
    #[cfg(test)]
    pub asked: Option<Vec<(String, serde_json::Value, Option<String>)>>,
}

impl Default for AdminConsoleState {
    fn default() -> Self {
        let (tx, rx) = channel();
        AdminConsoleState {
            tx,
            rx,
            in_flight: 0,
            server: String::new(),
            registry: None,
            registry_status: String::new(),
            alerts: None,
            alerts_status: (true, String::new()),
            alert_draft: AlertDraft { kind: "ntfy".into(), ..Default::default() },
            alert_edit: None,
            federation: None,
            federation_status: (true, String::new()),
            fed_add_url: String::new(),
            fed_add_name: String::new(),
            fed_add_key: String::new(),
            fed_add_key_name: String::new(),
            flood: None,
            flood_status: (true, String::new()),
            flood_tier: 0,
            numbers: HashMap::new(),
            line: None,
            line_status: (true, String::new()),
            traffic: None,
            traffic_status: (true, String::new()),
            servers: None,
            servers_status: (true, String::new()),
            servers_told: HashMap::new(),
            servers_asked: HashMap::new(),
            homes: None,
            homes_status: (true, String::new()),
            homes_drafts: HashMap::new(),
            log: None,
            log_status: String::new(),
            confirm_typed: String::new(),
            open_action: None,
            forms: HashMap::new(),
            results: HashMap::new(),
            answers: HashMap::new(),
            doing: Vec::new(),
            filter: String::new(),
            rules_draft: None,
            books: Default::default(),
            giving: Default::default(),
            operator: Default::default(),
            #[cfg(test)]
            asked: None,
        }
    }
}

impl AdminConsoleState {
    /// Forget every view (the app is talking to another server now).
    pub fn forget_views(&mut self) {
        let keep = std::mem::take(&mut self.filter);
        let (tx, rx) = channel();
        #[cfg(test)]
        let asked = self.asked.take();
        *self = AdminConsoleState { tx, rx, filter: keep, ..Default::default() };
        #[cfg(test)]
        {
            self.asked = asked;
        }
    }
}
