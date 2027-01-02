//! Multiplayer message protocol for ECS state synchronization.

use serde::{Deserialize, Serialize};

/// All multiplayer message types exchanged between client and server.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum NetMessage {
    // ── Connection ──
    /// Client requests to join the game world.
    Join {
        player_name: String,
        public_key: String,
    },
    /// Server welcomes client with their ID and a world snapshot.
    Welcome {
        player_id: u32,
        world_snapshot: Vec<EntitySnapshot>,
    },
    /// Another player is in view, or may be known by another name than before.
    PlayerJoined {
        player_id: u32,
        /// Who they are, as far as we may know that (2026-12-25): the server's code for them, and their name and identity
        /// key only if they let us.
        #[serde(skip)]
        person: humanity_core::person::Person,
        position: [f32; 3],
        /// How they look (2026-09-29); None from a client that never sent it.
        #[serde(skip)]
        look: Option<humanity_core::player_look::PlayerLook>,
        /// Their short id, when they let us know who they are (engine/whose_key.rs).
        #[serde(skip)]
        is: Option<humanity_protocol::did::WhoIs>,
        /// They woke here after a death (2026-12-25): a burst of light stands on them, once.
        #[serde(skip)]
        woke: bool,
    },
    /// A player left the world.
    PlayerLeft {
        player_id: u32,
    },
    /// So many others are nearer that the server sends us nothing more of this player for now: not drawn until their next row, and
    /// kept in mind, since who they are is not said again then.
    CrowdedOut {
        player_id: u32,
    },
    /// A player's look changed (2026-11-09, character animation's "the look": `game_player_look`,
    /// sent by the relay to the players who see them, at most once every ten seconds).
    PlayerLook {
        player_id: u32,
        #[serde(skip)]
        look: Option<humanity_core::player_look::PlayerLook>,
    },
    /// Somebody we see is a visitor from now on, or is one no more (`game_visitor`, the relay's visitors.rs).
    PlayerVisitor {
        player_id: u32,
        visitor: bool,
    },

    // ── State sync ──
    /// Position/rotation update for a player (sent frequently).
    PositionUpdate {
        player_id: u32,
        position: [f32; 3],
        rotation: [f32; 4],
        velocity: [f32; 3],
        timestamp: f64,
        /// How they stand (character animation rung 2a, 2026-11-09: crouching, off the ground),
        /// read and clamped by `humanity_core::stance`; standing on the ground when the message
        /// carries none (an older app's).
        #[serde(skip)]
        stance: humanity_core::stance::Posture,
        /// Where they look and what they are using (character animation rung 2b, 2026-11-10: the
        /// look's pitch and the act), read and clamped by `humanity_core::stance::Doing`.
        #[serde(skip)]
        doing: humanity_core::stance::Doing,
        /// The longest until the next one while they move, seconds; 0: as often as they send. The server sends
        /// somebody far off less often (humanity_core::move_row), and they are drawn that much later.
        #[serde(skip)]
        next_in_s: f32,
    },
    /// Server spawns a new entity in the world.
    EntitySpawn {
        entity_id: u64,
        entity_type: String,
        position: [f32; 3],
        data: serde_json::Value,
    },
    /// Server removes an entity from the world.
    EntityDespawn {
        entity_id: u64,
    },
    /// A component on an entity changed.
    EntityUpdate {
        entity_id: u64,
        component: String,
        data: serde_json::Value,
    },
    /// A crew NPC moved or changed chores (relay `game_npc_update`, v0.663).
    /// `activity` is the human-readable chore label ("Taking reactor
    /// readings"); `working` is true while the NPC dwells at the chore site.
    NpcUpdate {
        entity_id: u64,
        name: String,
        position: [f32; 3],
        activity: String,
        working: bool,
        /// Where they walk from there, in a straight line, and how fast, metres a second: nothing more is sent
        /// until they are there (2026-12-23, flood-defense.md section 16). None: they stand.
        walks: Option<([f32; 3], f32)>,
    },
    /// A crew NPC's identity + dialogue, captured client-side from the relay's
    /// `game_welcome` world_snapshot (v0.797). The relay authors `dialog[]` and
    /// `greetings[]` on each crew entity's components; this carries them to the
    /// RemoteNpc so the walk-up talk card has lines to show. The client only
    /// DISPLAYS these -- it never authors dialogue (data-driven rule). Emitted
    /// once per NPC at welcome, not on the 2 Hz chore stream, so the movement
    /// broadcast stays lean.
    NpcProfile {
        entity_id: u64,
        name: String,
        /// Crew role id from the relay ("botanist", "chief_engineer", ...).
        role: String,
        position: [f32; 3],
        /// The NPC's activity/description line at snapshot time.
        activity: String,
        /// Rotating conversation lines ("More" / repeat E cycles these).
        dialog: Vec<String>,
        /// Opening lines; one is picked at random when the card opens.
        greetings: Vec<String>,
    },

    // ── Actions ──
    /// Player interacts with an entity.
    InteractWith {
        entity_id: u64,
        action: String,
    },
    /// In-game chat message.
    ChatMessage {
        sender: String,
        content: String,
        channel: String,
    },

    // ── World streaming ──
    /// Client requests a terrain chunk.
    ChunkRequest {
        x: i32,
        y: i32,
        z: i32,
    },
    /// Server sends terrain chunk data.
    ChunkData {
        x: i32,
        y: i32,
        z: i32,
        data: Vec<u8>,
    },
    /// Server synchronizes game clock.
    TimeSync {
        game_time: f64,
        server_time: f64,
    },

    // ── Heartbeat ──
    Ping { timestamp: f64 },
    Pong { timestamp: f64 },
}

/// Snapshot of a single entity for initial world state transfer.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntitySnapshot {
    pub entity_id: u64,
    pub entity_type: String,
    pub position: [f32; 3],
    pub rotation: [f32; 4],
    pub components: serde_json::Value,
}
