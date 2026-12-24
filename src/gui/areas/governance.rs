//! Governance, laws, civilization and donations: one area of `GuiState`, the base service's (docs/design/base-service.md, prep B).
//!
//! Carved VERBATIM out of `GuiState` (src/gui/mod.rs) on 2026-12-15: the fields, their doc comments
//! and their default values are exactly as they were there; code reaches them as
//! `state.governance.<field>`. The area's fields, as the design's sort names them: Governance, laws, civilization, donations.

#[allow(unused_imports)]
use crate::gui::*;

pub struct GovernanceArea {
    /// The relay's aggregated community stats; None until the fetch lands.
    pub civ_stats: Option<GuiCivStats>,
    pub civ_stats_loaded: bool,
    pub civ_stats_rx: Option<std::sync::mpsc::Receiver<Result<GuiCivStats, String>>>,
    pub civ_status: String,
    /// The Devlog's list while it is on screen (pages/devlog.rs, 2026-12-17).
    pub devlog: crate::gui::pages::devlog::DevlogState,
    /// The Roadmap's filter, folds and newest three update cards (pages/roadmap.rs, 2026-12-17).
    pub roadmap: crate::gui::pages::roadmap::RoadmapState,
    /// The Rules page's legal-notices answer (pages/rules.rs, 2026-12-17).
    pub rules: crate::gui::pages::rules::RulesState,
    /// The People page's answers, its directory search and its look-up (pages/people.rs, 2026-12-19).
    pub people: crate::gui::pages::people::PeopleState,
    /// Dynamic addresses for tips configured LOCALLY in Settings (persisted to
    /// AppConfig -- this is a self-hosting operator's own list).
    pub donate_addresses: Vec<DonateAddress>,
    /// Addresses for tips fetched from the CONNECTED server's GET /api/server-info
    /// `funding.addresses` (v0.659). Kept separate from `donate_addresses` on
    /// purpose: this list is never persisted (AppConfig ignores it), so a server's
    /// funding info can never clobber an operator's hand-configured local list,
    /// and it refreshes from the server on every connect. The Donate page prefers
    /// this list when non-empty. Previously only the web client fetched this;
    /// native's Donate page stayed empty for everyone except a self-hosting
    /// operator who had manually filled in Settings.
    pub donate_addresses_server: Vec<DonateAddress>,
    /// The connected server's funding goal, from `funding.goal_usd` +
    /// `funding.goal_label` (v0.659). Replaces the Donate page's old hardcoded
    /// fake "$350 / $1000" progress bar -- the card only renders when a real
    /// goal exists.
    pub donate_funding_goal: Option<(f64, String)>,
    /// The server's books (2026-12-22, gui/server_books.rs): what it publishes, and its owner's own copy.
    pub books: crate::gui::server_books::ServerBooks,
    /// Which server (trimmed URL) the two fields above came from. Where tips go is
    /// MONEY-ROUTING data: server A's addresses must never be displayed while
    /// connected to server B (adversarial review, 2026-07-01), so the connect
    /// handler clears the fields whenever this doesn't match the new server, and
    /// `apply_server_funding` discards results that arrive tagged with a URL we
    /// are no longer connected to.
    pub donate_funding_server: String,
    /// In-flight GET {url}/api/server-info fetch spawned on connect (the
    /// `peer_list` handler in lib.rs), tagged with the trimmed server URL it was
    /// sent to (same style as `server_info_loader`); drained once per frame in
    /// the render loop via `apply_server_funding`. Replaced (old receiver
    /// dropped, its late send fails harmlessly) when a connect targets a
    /// different server, so a stalled fetch can't block future ones.
    pub donate_info_rx: Option<(String, std::sync::mpsc::Receiver<Result<ServerInfo, String>>)>,
    /// Temp fields for the "Add Address" form in settings.
    pub donate_new_network: String,
    /// Temp type for new address ("address" or "url").
    pub donate_new_type: String,
    /// Temp value for new address.
    pub donate_new_value: String,
    /// Temp label for new address.
    pub donate_new_label: String,
    /// Donate page FAQ entries (`data/donate/faq.json`).
    pub donate_faq: Vec<DonateFaqEntry>,
    /// More ways to send the maintainer a tip (`data/donate/methods.json`).
    pub donate_methods: Vec<DonateMethod>,
    /// Endorsed charities (`data/donate/charities.json`).
    pub donate_charities: Vec<DonateCharity>,
    /// The ways to give shown first on the Donate page (`data/donate/routes.json`).
    pub donate_routes: Vec<DonateRoute>,
    /// Active scope tab on the Governance page (0=All, 1=Local, 2=Civilization).
    pub governance_scope_tab: usize,
    /// Proposals joined from GET /api/v2/proposals + each object's payload +
    /// tally, loaded on a background thread (see pages/governance.rs).
    pub governance_proposals: Vec<crate::gui::pages::governance::ProposalView>,
    /// The proposal kinds the server takes, from GET /api/v2/proposal-types with the proposals
    /// (GitHub issue 15): the New proposal form lists these. Empty until they arrive, or when the
    /// server did not say; then the form says so and cannot be sent.
    pub governance_kinds: Vec<crate::gui::pages::governance::ProposalKind>,
    /// In-flight proposal fetch, tagged with the server URL it targets so a
    /// late result from a previous server is discarded (same staleness rule as
    /// `donate_info_rx`).
    pub governance_rx: Option<(String, std::sync::mpsc::Receiver<Result<crate::gui::pages::governance::Feed, String>>)>,
    /// Which server URL `governance_proposals` BELONGS TO (the data-origin tag,
    /// same rule as `donate_funding_server`): when it doesn't match the current
    /// server, the page clears the list immediately -- another server's
    /// proposals must never render or take votes.
    pub governance_fetched_for: String,
    /// Set to request a refetch (Refresh button; after a vote/proposal lands so
    /// the tally updates). Cleared ONLY when a fetch spawns, never by a fetch
    /// completing -- so an invalidation raised while a fetch was already in
    /// flight still triggers its own refetch instead of being clobbered.
    pub governance_refresh: bool,
    /// Last proposal-list fetch error, shown on the page.
    pub governance_error: String,
    /// Votes cast THIS SESSION: proposal_id -> choice. Server-side votes are
    /// final (INSERT OR IGNORE on (proposal, voter DID)), so this only needs to
    /// stop double-submits and relabel the row; it intentionally doesn't try to
    /// reconstruct votes from earlier sessions.
    pub governance_my_votes: std::collections::HashMap<String, String>,
    /// In-flight vote submission; Ok carries (proposal_id, choice) back.
    pub governance_vote_rx: Option<std::sync::mpsc::Receiver<Result<(String, String), String>>>,
    /// Status line for the last vote/proposal submission.
    pub governance_vote_status: String,
    /// In-flight proposal submission.
    pub governance_propose_rx: Option<std::sync::mpsc::Receiver<Result<(), String>>>,
    /// Whether the new-proposal form is open.
    pub governance_show_propose: bool,
    /// New-proposal form fields.
    pub governance_new_title: String,
    pub governance_new_body: String,
    /// The chosen kind's id (one of `governance_kinds`); its scope is the kind's own.
    pub governance_new_kind: String,
    pub governance_new_days: f32,
    /// Selected jurisdiction id ("silverdale", "usa", ...). Empty => default to
    /// the most-local jurisdiction in the data on first draw.
    pub laws_location: String,
    /// Free-text search on the Laws page.
    pub laws_search: String,
    /// Kind filter tab (0=All, 1=HumanityOS base, 2=Real laws).
    pub laws_filter_tab: usize,
    /// Selected category chip on the Laws page ("" = all). Categories come from
    /// `data/laws/laws.json`'s own `categories` list (v0.661 -- loaded since
    /// v0.496 but never surfaced in the UI until now).
    pub laws_category: String,
    /// Active filter tab on the Governance page (0=Open, 1=All).
    pub governance_filter_tab: usize,
}

impl Default for GovernanceArea {
    fn default() -> Self {
        Self {
            civ_stats: None,
            civ_stats_loaded: false,
            civ_stats_rx: None,
            civ_status: String::new(),
            devlog: Default::default(),
            roadmap: Default::default(),
            rules: Default::default(),
            people: Default::default(),
            donate_addresses: Vec::new(),
            donate_addresses_server: Vec::new(),
            donate_funding_goal: None,
            books: Default::default(),
            donate_funding_server: String::new(),
            donate_info_rx: None,
            donate_new_network: String::new(),
            donate_new_type: "address".into(),
            donate_new_value: String::new(),
            donate_new_label: String::new(),
            donate_faq: Vec::new(),
            donate_methods: Vec::new(),
            donate_charities: Vec::new(),
            donate_routes: Vec::new(),
            governance_scope_tab: 0,
            governance_proposals: Vec::new(),
            governance_rx: None,
            governance_kinds: Vec::new(),
            governance_fetched_for: String::new(),
            governance_refresh: false,
            governance_error: String::new(),
            governance_my_votes: std::collections::HashMap::new(),
            governance_vote_rx: None,
            governance_vote_status: String::new(),
            governance_propose_rx: None,
            governance_show_propose: false,
            governance_new_title: String::new(),
            governance_new_body: String::new(),
            governance_new_kind: String::new(),
            governance_new_days: 7.0,
            laws_location: String::new(),
            laws_search: String::new(),
            laws_filter_tab: 0,
            laws_category: String::new(),
            governance_filter_tab: 0,
        }
    }
}
