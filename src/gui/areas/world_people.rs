//! People, creatures and talk in the world: one area of `GuiState`, the game's (docs/design/base-service.md, prep B).
//!
//! Carved VERBATIM out of `GuiState` (src/gui/mod.rs) on 2026-12-15: the fields, their doc comments
//! and their default values are exactly as they were there; code reaches them as
//! `state.world_people.<field>`. The area's fields, as the design's sort names them: People, creatures and talk in the world.

#[allow(unused_imports)]
use crate::gui::*;

pub struct WorldPeopleArea {
    /// Shared-world co-presence (v0.774; ship homes 1b and 2, engine/home_plot.rs): `copresence_active` = joined; the
    /// names of the OTHER players here who let us know them, and how many more there are; the refusal's one sentence while it holds (`refuse_shared_world`). Where your home
    /// stands aboard is the save's own since increment 6 (`WorldSave::ship_place`, engine/save_slot.rs).
    pub copresence_active: bool,
    pub copresence_here: (Vec<String>, usize),
    pub copresence_refused_note: Option<String>,
    /// Waiting for a place in the shared world, and "are you still there?" (engine/world_line.rs).
    pub line: crate::gui::world_line::Line,
    /// Crosshair prompt for the farm animal the player faces (v0.751):
    /// "[E] collect Egg (Chicken)" when ready, the regrow countdown otherwise.
    pub livestock_prompt: String,
    /// How the faced farm animal is and what it needs, under the prompt (2026-10-12,
    /// `animal_care::walk_up_lines`): "Hungry (no feed in home storage). Eats about ...".
    pub livestock_care: String,
    /// Every cared-for animal and every herd animal that died, for Home > Animals
    /// (`animal_care::herd_rows`, refreshed each frame by lib.rs).
    pub herd: Vec<humanity_systems::animal_care::HerdRow>,
    /// Transient collect feedback ("+1 Egg from Chicken" / "Your pack is full").
    pub livestock_notice: String,
    /// When livestock_notice was set, in seconds since the app started; engine/frame_settles.rs clears it after 3 s.
    pub livestock_notice_at: f64,
    /// Relay entity_id of the crew NPC the player faces within talk range
    /// (~2.5 m look cone). Recomputed each frame in lib.rs like
    /// targeted_machine; drives the "[E] Talk to X" prompt and the E open.
    pub targeted_npc: Option<u64>,
    /// Crosshair prompt for the faced crew NPC ("[E] Talk to Botanist Yara").
    /// Empty = no NPC in range (or the card is already open).
    pub npc_prompt: String,
    /// Relay entity_id of the crew NPC whose dialogue card is OPEN. Some =
    /// the talk card modal is up: it joins in_world_modal_open so the cursor
    /// frees and gameplay keys stop, exactly like the in-world chat panel.
    /// lib.rs auto-closes it if the NPC wanders beyond 4 m or despawns (the
    /// relay keeps simulating chores; we deliberately do not freeze the NPC).
    pub npc_talk_target: Option<u64>,
    /// Card contents, snapshotted from the RemoteNpc when E opens the card.
    /// The lines were authored RELAY-side (its NPC components); the client
    /// only displays them -- no dialogue is hardcoded here (infinite-of-X).
    pub npc_talk_name: String,
    /// The NPC's live activity line ("Tending the hydroponic racks");
    /// refreshed each frame while the card is open so it tracks their chore.
    pub npc_talk_activity: String,
    /// The dialogue line currently shown on the card.
    pub npc_talk_line: String,
    /// Rotating conversation lines; More / repeat E cycles through these.
    pub npc_talk_dialog: Vec<String>,
    /// Opening lines; one was picked at random for the card's first line.
    pub npc_talk_greetings: Vec<String>,
    /// Index of the last dialog[] line shown; None = still on the greeting.
    pub npc_talk_index: Option<usize>,
    /// The talk card: its choices, "Say anything" box and the way it shows (gui/talk/, 2026-11-12).
    pub talk: crate::gui::talk::TalkCard,
    /// The spawnable species (data/creatures.csv) for the Cheats page's list, sorted by name. Set by
    /// every load and reload of the registries (engine/registry_reload.rs `mirror`, 2026-12-11).
    pub creature_species: Vec<crate::gui::pages::cheats::GuiSpecies>,
    /// Runtime, never saved (off at every start): the Dev page's "Let an AI watch this game", which
    /// starts the dev MCP endpoint in watch mode, look only (engine/mcp/mod.rs, 2026-12-12).
    pub ai_watch: bool,
    /// Runtime: what the watch switch last did, in words for the Dev page, written by the engine
    /// (engine/mcp/mod.rs `watch_tick`); None before it was first turned on.
    pub ai_watch_status: Option<String>,
    /// SOLO play intent (v0.801): true = never game_join, no avatar in the shared world even
    /// while the chat socket is connected. Set by the launcher (RED offline home = solo, server
    /// card = shared) and by the Dev travel step-out; flipping to true while joined sends
    /// game_leave (world-scoped eviction, chat unaffected). Operator: "I tried to join my
    /// offline world from the character select but that didn't work. As an admin this should
    /// be overridden. If I can't teleport then I can't moderate."
    pub copresence_solo: bool,
}

impl Default for WorldPeopleArea {
    fn default() -> Self {
        Self {
            copresence_active: false,
            copresence_here: Default::default(),
            copresence_refused_note: None,
            line: Default::default(),
            livestock_prompt: String::new(),
            livestock_care: String::new(),
            herd: Vec::new(),
            livestock_notice: String::new(),
            livestock_notice_at: 0.0,
            targeted_npc: None,
            npc_prompt: String::new(),
            npc_talk_target: None,
            npc_talk_name: String::new(),
            npc_talk_activity: String::new(),
            npc_talk_line: String::new(),
            npc_talk_dialog: Vec::new(),
            npc_talk_greetings: Vec::new(),
            npc_talk_index: None,
            talk: crate::gui::talk::TalkCard::default(),
            creature_species: Vec::new(),
            ai_watch: false,
            ai_watch_status: None,
            copresence_solo: false,
        }
    }
}

/// `sentence`, a refusal, as it is said now. Another ship is told by what the person can do about it: a newer version is there, or there
/// is none yet and they wait. Only while nobody knows (no check yet, or no internet) does it say where to look. Pure.
pub fn refusal_now<'a>(sentence: &'a str, updater: &crate::updater::UpdateState) -> &'a str {
    use crate::updater::UpdateState as U;
    if sentence != humanity_core::i18n::t("shared_world.other_ship") {
        return sentence;
    }
    match updater {
        U::Available { .. } | U::Downloading { .. } | U::Ready { .. } | U::Failed { .. } => humanity_core::i18n::t("shared_world.other_ship_newer"),
        U::UpToDate => humanity_core::i18n::t("shared_world.other_ship_wait"),
        U::Idle | U::Checking | U::Error(_) => sentence,
    }
}
