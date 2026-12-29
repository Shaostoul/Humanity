//! Room-type registry: the single source of truth for what a room is FOR.
//!
//! Loads `data/rooms.ron` (room id -> name, purpose, equipment, tags, in-room actions)
//! and `data/rooms/room_actions.ron` (action id -> label + which page/action it opens).
//! The live walkable world joins each room's id to this registry at load so a room finally
//! KNOWS its function, instead of the purpose text living only on the Home design page.
//!
//! Pure data (serde) so it compiles under every feature set. New fields are
//! `#[serde(default)]` so the existing rooms.ron entries (which predate them) still parse.
//! NOTE: distinct from `ship::layout::RoomDef` (the ship-layout schema); this parses the
//! homestead room-TYPE catalog.

use crate::fibonacci::RoomInfo;
use serde::Deserialize;
use std::collections::{BTreeSet, HashMap};
use std::path::Path;

/// One room type from `data/rooms.ron`. Only the fields the gameplay layer needs are
/// declared; serde ignores the rest (color/material/power/sound/size), so this stays a
/// thin view over the richer data file.
#[derive(Debug, Clone, Deserialize, Default)]
pub struct RoomTypeDef {
    pub name: String,
    pub purpose: String,
    #[serde(default)]
    pub equipment: Vec<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    /// In-room action ids (resolve to labels/pages via the action catalog). NEW (v0.439):
    /// serde default so the existing entries without it still parse.
    #[serde(default)]
    pub actions: Vec<String>,
    /// "private" | "shared" | "public". Visitors to a home find its private rooms (bathroom, bedroom) closed until the owner
    /// opens them (`RoomTypeRegistry::private_kinds`).
    #[serde(default = "default_access")]
    pub access: String,
    /// The type's colour (RGBA, 0 to 1), which the Maps page fills the room with on its level
    /// (Maps increment 3). Optional: a type without one is filled in the theme's room colour.
    /// Written in rooms.ron as a plain tuple, `default_color: (0.3, 0.4, 0.5, 1.0)`, so it is read
    /// through `present_color` (RON reads an `Option` field only as `Some(...)`; a plain `Option`
    /// here failed the whole file, and every room fell back to its zone's label).
    #[serde(default, deserialize_with = "present_color")]
    pub default_color: Option<(f32, f32, f32, f32)>,
}

fn default_access() -> String {
    "shared".to_string()
}

/// A `default_color` that is written is a colour (`RoomTypeDef::default_color`).
fn present_color<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<(f32, f32, f32, f32)>, D::Error> {
    <(f32, f32, f32, f32) as Deserialize>::deserialize(d).map(Some)
}

/// One in-room action from `data/rooms/room_actions.ron`: a label + the page/action it
/// opens. `page` is unwired in the keystone slice (shown as text); later increments route
/// the walk-up [E] surface to it.
#[derive(Debug, Clone, Deserialize, Default)]
pub struct RoomActionDef {
    pub label: String,
    #[serde(default)]
    pub page: String,
    #[serde(default)]
    pub filter: String,
}

/// An axis-aligned room volume, used by the HUD to tell which room the camera is in
/// (for label occlusion). Populated by load_world from the homestead room info.
///
/// Made here, by `RoomTypeRegistry::room_bounds` below, the one place a detected room becomes
/// one; the HUD, the maps, the footing and the grow rooms' air read them. A `gui` type until the
/// crate split's rung 0, when the ship (which builds them) and the simulation (which reads them)
/// stopped reaching up into the GUI for it.
#[cfg(feature = "native")]
#[derive(Clone)]
pub struct RoomBounds {
    pub id: String,
    /// Its type, a data/rooms.ron key ("garden", "gym"), else the id again (`RoomInfo::type_key`): what
    /// code matches a room by, since `display_name` is in the person's language.
    pub room_type: String,
    pub min: glam::Vec3,
    pub max: glam::Vec3,
    /// Function joined from data/rooms.ron at load (v0.439): display name, purpose text, the
    /// in-room action labels, access class, and (Maps increment 3) the type's colour, `fill`.
    pub display_name: String,
    pub purpose: String,
    /// Human LABELS for the in-room actions ("Change Outfit"), for showing to a person.
    pub actions: Vec<String>,
    /// The PAGE each of those actions opens ("wardrobe", ...), which is what code matches on: a
    /// label can be reworded, the page is the action's identity (`RoomTypeRegistry::action_pages`).
    pub action_pages: Vec<String>,
    pub access: String,
    pub fill: Option<[f32; 4]>,
}

/// The joined registry of room types + actions.
#[derive(Debug, Clone, Default)]
pub struct RoomTypeRegistry {
    pub types: HashMap<String, RoomTypeDef>,
    pub actions: HashMap<String, RoomActionDef>,
}

impl RoomTypeRegistry {
    /// Load from `data/rooms.ron` + `data/rooms/room_actions.ron`, each the copy built into the exe
    /// when the file is absent or this version cannot read it (`embedded_data::load_data_or_embedded`).
    pub fn load(data_dir: &Path) -> Self {
        fn read<T: serde::de::DeserializeOwned>(data_dir: &Path, rel: &str) -> HashMap<String, T> {
            humanity_core::embedded_data::load_data_or_embedded(data_dir, rel, humanity_core::data_parse::parse_ron).unwrap_or_default()
        }
        Self { types: read(data_dir, "rooms.ron"), actions: read(data_dir, "rooms/room_actions.ron") }
    }

    /// Display name for a room id (falls back to the id itself).
    pub fn name(&self, id: &str) -> String {
        self.types.get(id).map(|t| t.name.clone()).unwrap_or_else(|| id.to_string())
    }

    /// Purpose text for a room id (empty if unknown), by key where one exists (`purpose_words`).
    pub fn purpose(&self, id: &str) -> String {
        self.types.get(id).map(|t| purpose_words(id, t)).unwrap_or_default()
    }

    /// The kinds of room that visitors find closed to begin with.
    pub fn private_kinds(&self) -> BTreeSet<String> {
        self.types.iter().filter(|(_, t)| t.access == "private").map(|(kind, _)| kind.clone()).collect()
    }

    /// Access class for a room id ("shared" if unknown).
    pub fn access(&self, id: &str) -> String {
        self.types.get(id).map(|t| t.access.clone()).unwrap_or_else(default_access)
    }

    /// Human labels for a room's in-room actions, resolved through the action catalog
    /// (an unknown action id falls back to the id itself).
    pub fn action_labels(&self, id: &str) -> Vec<String> {
        self.types
            .get(id)
            .map(|t| t.actions.iter().map(|a| self.action_label(a)).collect())
            .unwrap_or_default()
    }

    /// One action id -> its catalog label (the id itself when the catalog has no entry).
    pub fn action_label(&self, action_id: &str) -> String {
        self.actions.get(action_id).map(|d| d.label.clone()).unwrap_or_else(|| action_id.to_string())
    }

    /// The PAGE each of a room's actions opens ("appearance", "wardrobe", "avatar", ...),
    /// in the order the room lists them, skipping actions the catalog gives no page.
    ///
    /// `function_for` returns human LABELS, and a label is written to be read, not matched:
    /// "Change Outfit" can be reworded tomorrow without anyone thinking of the code that
    /// compared against it. The page is the action's semantic identity. Code that asks "is
    /// this the room where you change your look" should ask THIS, which is why it exists.
    ///
    /// Learned the hard way on 2026-09-19: the walk-up that opens the look editor was
    /// rewritten to read a room's actions instead of matching a hardcoded room id, and it
    /// compared the raw action ids against a list that held labels, so it went on doing
    /// nothing. The capture sweep found it, because the character podium ended up in the
    /// greenhouse instead of the dressing room.
    pub fn action_pages(&self, room: &RoomInfo) -> Vec<String> {
        let key = room.type_key();
        let Some(def) = self.types.get(key) else { return Vec::new() };
        def.actions
            .iter()
            .filter_map(|a| self.actions.get(a))
            .filter(|d| !d.page.is_empty())
            .map(|d| d.page.clone())
            .collect()
    }

    /// The engine's rooms, as it keeps them (2026-10-21): every room the ship's flood fill found
    /// (`RoomInfo`, from `ShipStructure::generate_meshes`), boxed from its centre and size, with
    /// its function joined here (`function_for`, `action_pages`). The ONE place a detected room
    /// becomes a `RoomBounds`: world entry (engine::world_load), every structure rebuild
    /// (engine::home_meshes), and the life-support tests that hold the grow rooms' air
    /// (systems::farming::life_support_tests), so the air boxes those tests measure are the ones
    /// the running game publishes. They had drifted: the tests built the boxes from the zones, and
    /// the greenhouse's zone stayed a storey tall while its room rose to the 6 m roof.
    #[cfg(feature = "native")]
    pub fn room_bounds(&self, rooms: &[RoomInfo]) -> Vec<RoomBounds> {
        rooms
            .iter()
            .map(|r| {
                // A zone-named room resolves through its zone's room_type (rooms.ron); a legacy id
                // joins on itself; an anonymous room_N gets its id as its name.
                let f = self.function_for(r);
                RoomBounds {
                    id: r.id.clone(),
                    room_type: r.type_key().to_string(),
                    min: r.center - r.dimensions * 0.5,
                    max: r.center + r.dimensions * 0.5,
                    display_name: f.display_name,
                    purpose: f.purpose,
                    actions: f.actions,
                    action_pages: self.action_pages(r),
                    access: f.access,
                    fill: self.fill_for(r),
                }
            })
            .collect()
    }

    /// A detected room's colour: its type's `default_color` (joined on `RoomInfo::type_key`, as
    /// `function_for` is), None for a room with no type or a type with no colour.
    pub fn fill_for(&self, room: &RoomInfo) -> Option<[f32; 4]> {
        self.types.get(room.type_key()).and_then(|t| t.default_color).map(|(r, g, b, a)| [r, g, b, a])
    }

    /// Look up a room TYPE by its rooms.ron key. None also logs a warning: a `Zone::room_type`
    /// that matches no entry is a typo in the data, and a silent blank would hide it.
    pub fn lookup_type(&self, room_type: &str) -> Option<&RoomTypeDef> {
        let def = self.types.get(room_type);
        if def.is_none() {
            log::warn!(
                "room_types: room_type '{room_type}' is not a data/rooms.ron key; the room gets no purpose or actions"
            );
        }
        def
    }

    /// The FUNCTION of one detected room, ready for the HUD's "you are in ..." surface: display
    /// name, purpose, action labels and access class. Joins on `RoomInfo::type_key` (the covering
    /// zone's `room_type` when set, else the room id, which is how the legacy fibonacci ids join).
    /// A zone-declared room_type that is unknown warns (see `lookup_type`); an anonymous "room_N"
    /// or generated "corridor_N" id is expected to have no entry and stays quiet. Fallbacks: the
    /// zone label as the name (then the id), empty purpose and actions, private access.
    pub fn function_for(&self, room: &RoomInfo) -> RoomFunction {
        let key = room.type_key();
        let def = if room.room_type.is_some() { self.lookup_type(key) } else { self.types.get(key) };
        RoomFunction {
            // A room with its own name (`RoomInfo::label_is_name`) reads it; else its type's name;
            // else the zone label; else the id.
            display_name: room.label_is_name.then(|| room.label.clone()).or_else(|| def.map(|t| t.name.clone())).unwrap_or_else(|| {
                if room.label.is_empty() {
                    room.id.clone()
                } else {
                    room.label.clone()
                }
            }),
            purpose: def.map(|t| purpose_words(key, t)).unwrap_or_default(),
            actions: def.map(|t| t.actions.iter().map(|a| self.action_label(a)).collect()).unwrap_or_default(),
            access: def.map(|t| t.access.clone()).unwrap_or_else(default_access),
        }
    }
}

/// The purpose a person reads for room type `id`: the words of the key `room_types.<id>.purpose`
/// in data/i18n/en.json when it has one (the ELI5 mandate: words by key, so they translate), else
/// the type's own rooms.ron text, which is also what the room editor writes. The respawner was the
/// first with a key (2026-11-21, docs/design/game-setting-and-intro.md rung 1): its file text said
/// "reconstruction", which reads like a copy, and the fleet never copies anyone. The server build
/// (`--features relay --no-default-features`) has no word source and shows no room to anyone, so
/// there it is the file's text.
pub fn purpose_words(id: &str, def: &RoomTypeDef) -> String {
    #[cfg(feature = "native")]
    {
        let key = format!("room_types.{id}.purpose");
        if humanity_core::i18n::has(&key) {
            return humanity_core::i18n::t_dyn(&key).to_string();
        }
    }
    let _ = id;
    def.purpose.clone()
}

/// The name a person reads for the ship's zone `id` (2026-11-21, General Services' hall): the
/// words of the key `ship_zones.<id>` (its hyphens as underscores, the way every key is written:
/// `ship_zones.town_centre`) in data/i18n/en.json when it has one (the ELI5 mandate: words
/// by key, so they translate); a street of the generated ring, as many as its pairs, by the one key
/// `ship_zones.street_n` with its number (`ring_plots::street_number`, 2026-12-18); else the zone's
/// own `label` (data/ship/shared_places.ron, or the ring's), which is also what the build editor
/// writes. The HUD names a shared zone's own floor by it (`ShipStructure::generate_meshes`), and
/// the death screen a respawner's place (`respawners::respawners_in`). The server build has no
/// word source, so there it is the label.
pub fn zone_words(id: &str, label: &str) -> String {
    #[cfg(feature = "native")]
    {
        // Another town centre's: its name in the first, and the avenue it stands past.
        let (place, centre) = crate::ring_plots::centre_of(id);
        if !centre.is_empty() {
            return in_its_centre(id, zone_words(place, label));
        }
        let key = format!("ship_zones.{}", id.replace('-', "_"));
        if humanity_core::i18n::has(&key) {
            return humanity_core::i18n::t_dyn(&key).to_string();
        }
        if let Some(n) = crate::ring_plots::street_number(id) {
            return humanity_core::i18n::tf("ship_zones.street_n", &[("n", &n)]);
        }
        if let Some(n) = crate::ring_plots::avenue_number(id) {
            return humanity_core::i18n::tf("ship_zones.avenue_n", &[("n", &n)]);
        }
        if crate::ring_plots::pod_plot(id).is_some() {
            return humanity_core::i18n::t("ship_zones.home_pod").to_string();
        }
    }
    let _ = id;
    label.to_string()
}

/// `name` of something in the shared zone `zone`, with the avenue it stands past when that is in another town centre than Main
/// Street's: "Mess Hall, Avenue 15". The server build has no words, and there it is `name`.
pub fn in_its_centre(zone: &str, name: String) -> String {
    #[cfg(feature = "native")]
    if let Some(avenue) = crate::ring_plots::centre_of(zone).1.strip_prefix('-') {
        return humanity_core::i18n::tf("ship_zones.at_avenue", &[("place", &name), ("avenue", &zone_words(avenue, ""))]);
    }
    let _ = zone;
    name
}

/// The key of the name of room `room` (an inner zone's id) in the ship's shared zone `zone`:
/// `ship_rooms.<zone>.<room>`, hyphens as underscores (`ship_rooms.town_centre.gs_medbay`).
/// Keyed by both, because an inner zone's id is only unique within its zone. Every home pod is the
/// same room under every plot (`ring_plots::HomePod`), so the pods share one set of words:
/// `ship_rooms.home_pod.<room>` (2026-12-18). A room's further parts ("commons-green-part-2") are the
/// same room, by the same words (2026-12-23); and so is one in another town centre.
pub fn room_key(zone: &str, room: &str) -> String {
    let room = whole_room(room);
    let zone = if crate::ring_plots::pod_plot(zone).is_some() { "home_pod" } else { crate::ring_plots::centre_of(zone).0 };
    format!("ship_rooms.{}.{}", zone.replace('-', "_"), room.replace('-', "_"))
}

/// The room a volume is a part of, by its id: a room that is no plain box is drawn as several
/// ("commons-green", "commons-green-part-2"), each its own volume and all of them one room.
pub fn whole_room(id: &str) -> &str {
    id.find("-part-").map_or(id, |i| &id[..i])
}

/// The name a person reads for a room a shared zone's builder named (2026-11-21, General
/// Services' medbay and barracks): the words of `room_key` in data/i18n/en.json when it has one
/// (the ELI5 mandate), else the room's own `label` from data/blueprints/ship_structure.ron. Such a
/// room reads this over its room type's name (`RoomInfo::label_is_name`): the medbay read its
/// type's "Medical Bay", the name of the district next door, and the barracks "Crew Quarters".
/// The server build has no word source, so there it is the label.
pub fn room_words(zone: &str, room: &str, label: &str) -> String {
    #[cfg(feature = "native")]
    {
        let key = room_key(zone, room);
        if humanity_core::i18n::has(&key) {
            return humanity_core::i18n::t_dyn(&key).to_string();
        }
    }
    let _ = (zone, room);
    label.to_string()
}

/// The name a person reads in a corridor between two zones, `a` and `b` being their names
/// (`zone_words`): "Corridor between First Street and General Services", by the key
/// `hud.corridor_between`. Until 2026-11-21 the HUD named a corridor by its id ("corridor_4").
/// Where it is no tube but a walk over `open` ground (`OpenGround`), as every home's front walk is, it is a
/// path: "Path between your home and Street 17", by `hud.path_between` (2026-12-23).
/// The server build has no word source and shows no room to anyone; there it is a plain sentence.
pub fn corridor_words(a: &str, b: &str, open: bool) -> String {
    #[cfg(feature = "native")]
    {
        let names: [(&str, &dyn std::fmt::Display); 2] = [("a", &a), ("b", &b)];
        if open {
            humanity_core::i18n::tf("hud.path_between", &names)
        } else {
            humanity_core::i18n::tf("hud.corridor_between", &names)
        }
    }
    #[cfg(not(feature = "native"))]
    {
        format!("{} between {a} and {b}", if open { "Path" } else { "Corridor" })
    }
}

/// What a detected room is FOR, as the HUD shows it (see `RoomTypeRegistry::function_for`).
#[derive(Debug, Clone, Default)]
pub struct RoomFunction {
    pub display_name: String,
    pub purpose: String,
    /// Action LABELS (already resolved through the catalog), in rooms.ron order.
    pub actions: Vec<String>,
    pub access: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// THE RESPAWNER'S WORDS FOLLOW THE LORE, BY KEY (docs/design/game-setting-and-intro.md rung 1
    /// and section 5.6): "reconstruction" reads like a copy, and the fleet never copies anyone, so
    /// the purpose a person reads is the key `room_types.respawner.purpose` in data/i18n/en.json (a
    /// pod that grows a new body for a mind that never stopped), on the HUD's room line and the
    /// editor's alike. A room type with no such key keeps its rooms.ron words.
    ///
    /// Seen red 2026-11-21 before the key and `purpose_words` existed: `left: "Molecular
    /// reconstruction pod for player respawn after death"`, `right: "room_types.respawner.purpose"`.
    #[test]
    #[cfg(feature = "native")]
    fn the_respawners_purpose_is_read_by_key_and_never_says_reconstruction() {
        let dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let reg = RoomTypeRegistry::load(&dir);
        let words = humanity_core::i18n::t("room_types.respawner.purpose");
        assert_eq!(reg.purpose("respawner"), words, "the purpose is the key's words");
        assert!(!words.to_lowercase().contains("reconstruct"), "{words}");
        let room = crate::fibonacci::RoomInfo {
            id: "respawner".into(),
            center: glam::Vec3::ZERO,
            dimensions: glam::Vec3::ONE,
            is_hologram_room: false,
            is_spawn_room: false,
            room_type: None,
            label: String::new(),
            label_is_name: false,
            roofed: 0.0,
        };
        assert_eq!(reg.function_for(&room).purpose, words, "the HUD's room line reads the same words");
        // A type with no key keeps its file's words.
        assert!(!humanity_core::i18n::has("room_types.kitchen.purpose"));
        assert_eq!(reg.purpose("kitchen"), reg.types["kitchen"].purpose);
    }

    /// EVERY ROOM OF THE SHIPPED SHIP READS AS A PLACE, NEVER AS AN ID (2026-11-21, General
    /// Services' follow-up): the HUD's "you are in" line and the map name each room the flood fill
    /// finds by `function_for`, and a room that only a zone's own floor covers (General Services'
    /// hall, the Commons' floor, every street) used to keep its anonymous id, so the HUD said
    /// "general-services-1:room_3" in the hall beside the public pod, and a corridor said
    /// "corridor_4". Now the zone's own floor is the zone, by key (`zone_words`), and a corridor
    /// is named by the two zones it joins (`corridor_words`). Every room of General Services is
    /// checked by name: its hall reads the zone's key, its medbay and barracks their own keys
    /// (`room_words`).
    ///
    /// Seen red 2026-11-21 before the floor and corridor names: "rooms that read as an id:
    /// commons:room_1 reads \"commons:room_1\"; ... street-1:home reads \"street-1:home\";
    /// cabins-1:room_1 reads \"cabins-1:room_1\"; ... general-services-1:room_3 reads
    /// \"general-services-1:room_3\"; corridor_0 reads \"corridor_0\"; ... corridor_5 reads
    /// \"corridor_5\"" (27 rooms: the Commons' ten pockets, every street and alley, the hall
    /// and the six corridors).
    #[test]
    #[cfg(feature = "native")]
    fn every_room_of_the_shipped_ship_reads_as_a_place_never_an_id() {
        let dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let reg = RoomTypeRegistry::load(&dir);
        let ship = crate::ship_structure::ShipStructure::load_and_assemble_shipped(&dir, Some("r0-32-0")).expect("the shipped ship");
        let rooms = reg.room_bounds(&ship.generate_meshes().room_info);
        let id_like = |n: &str| n.is_empty() || n.contains(':') || n.starts_with("room_") || n.starts_with("corridor_");
        let bad: Vec<String> = rooms.iter().filter(|r| id_like(&r.display_name)).map(|r| format!("{} reads {:?}", r.id, r.display_name)).collect();
        assert!(bad.is_empty(), "rooms that read as an id: {}", bad.join("; "));
        // Every room a shared zone's builder named reads its own name by key, never its room
        // type's (the cabin block's washroom read "Bathroom", until the cabins went on 2026-12-18), and a new one without a key fails
        // here rather than showing words no translation can reach. Seen red 2026-11-21 before
        // `room_words`, the keys already written: "named rooms not read by key: cabins-1:washroom-1
        // reads \"Bathroom\" (key ship_rooms.cabins_1.washroom_1); general-services-1:gs-medbay
        // reads \"Medical Bay\" (key ...gs_medbay); general-services-1:gs-barracks reads \"Crew
        // Quarters\" (key ...gs_barracks)".
        let named: Vec<String> = ship
            .zones
            .iter()
            .enumerate()
            .filter(|(zi, _)| *zi != ship.home_zone_index())
            .flat_map(|(_, z)| z.body.zones.iter().map(move |inner| (z.id.clone(), inner.id.clone())))
            .filter_map(|(zone, inner)| {
                let id = format!("{zone}:{inner}");
                // (A place's own floor reads as the place: `finds::zone_floor`.)
                let room = rooms.iter().find(|r| r.id == id && !crate::finds::zone_floor(r))?;
                let key = room_key(&zone, &inner);
                let ok = humanity_core::i18n::has(&key) && room.display_name == humanity_core::i18n::t_dyn(&key);
                (!ok).then(|| format!("{id} reads {:?} (key {key})", room.display_name))
            })
            .collect();
        assert!(named.is_empty(), "named rooms not read by key: {}", named.join("; "));
        // THE TOWN CENTRE, room by room (2026-12-22; General Services alone until then): the room at
        // the middle of each one its place names reads that room's own words, by key, the smallest
        // that holds the point, as the HUD's card picks it. Its public hall with the respawner is
        // General Services, its medbay and barracks "Medbay" and "Barracks", not their types'
        // "Medical Bay" and "Crew Quarters" (seen red 2026-11-21 before the keys and `room_words`:
        // `left: "Medical Bay"`, `right: "ship_rooms.general_services_1.gs_medbay"`).
        let place = ship.zones.iter().find(|z| z.id == "town-centre").expect("the town centre");
        let on = |x: f32, y: f32, z: f32| {
            let (x, z) = (place.origin.0 + x, place.origin.2 + z);
            let size = |r: &RoomBounds| (r.max - r.min).element_product();
            rooms
                .iter()
                .filter(|r| r.id.starts_with("town-centre") && x >= r.min.x && x <= r.max.x && z >= r.min.z && z <= r.max.z && (r.min.y - place.origin.1 - y).abs() < 1.0)
                .min_by(|a, b| size(a).total_cmp(&size(b)))
                .unwrap_or_else(|| panic!("a room of the town centre at ({x}, {z}), {y} m up"))
        };
        let at = |x: f32, z: f32| on(x, 0.0, z);
        for r in &place.body.zones {
            let (x, z) = (r.origin.0 + r.size.0 * 0.5, r.origin.2 + r.size.2 * 0.5);
            assert_eq!(on(x, r.origin.1, z).display_name, humanity_core::i18n::t_dyn(&room_key("town-centre", &r.id)), "{}, by key", r.id);
        }
        assert_eq!(at(9.0, 41.0).display_name, "General Services", "the hall with the public respawner");
        assert_eq!(at(9.0, 9.0).display_name, "Medbay");
        assert_eq!(at(9.0, 26.0).display_name, "Barracks");
        assert_eq!(at(51.0, 20.0).display_name, "The square");
        // The passage between its rooms, which no room of it names, reads the place.
        assert_eq!(at(19.2, 22.0).display_name, "The town centre");
        // The ring's streets read their numbers, by one key, and its spine its name.
        let street = rooms.iter().find(|r| r.id.starts_with("street-")).expect("a street of the ring is a room");
        assert!(street.display_name.starts_with("Street "), "a street reads {:?}", street.display_name);
        // The way from its street to it names both, the street by its number, by one key; over open ground,
        // so a path (read "Corridor between" until 2026-12-23).
        let street_of = |to: &str| ship.corridors.iter().find(|c| c.to_zone == to).map(|c| c.from_zone.clone()).expect("a corridor runs to it");
        let its_street = zone_words(&street_of("town-centre"), "");
        assert!(its_street.starts_with("Street ") && !its_street.contains('{'), "the town centre's street reads {its_street:?}");
        let corridor = rooms.iter().find(|r| r.display_name.contains("The town centre") && r.id.starts_with("corridor_")).map(|r| r.display_name.clone());
        assert_eq!(corridor, Some(format!("Path between {its_street} and The town centre")));
        // The home's front walk, over open ground and no corridor, names the home as the person reads it (`ship_zones.home`), not
        // the editor's "Player Home", and its street.
        let i = ship.corridors.iter().position(|c| ship.is_plot_door(c)).expect("the home's door corridor");
        let p1_street = zone_words(&ship.home_plot().expect("the home is on r0-32-0").door.zone, "");
        let door = rooms.iter().find(|r| r.id == format!("corridor_{i}")).map(|r| r.display_name.clone());
        let named = [format!("Path between your home and {p1_street}"), format!("Path between {p1_street} and your home")];
        assert!(door.as_ref().is_some_and(|d| named.contains(d)), "the home's front walk reads {door:?}");
    }

    #[test]
    fn parses_rooms_and_joins_actions() {
        let dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let reg = RoomTypeRegistry::load(&dir);
        // The shipped rooms.ron should parse and contain the homestead rooms.
        assert!(!reg.types.is_empty(), "rooms.ron should parse with entries");
        assert_eq!(reg.name("respawner"), "Respawn Chamber");
        assert!(reg.purpose("kitchen").to_lowercase().contains("food"), "kitchen purpose mentions food");
        assert_eq!(reg.private_kinds().into_iter().collect::<Vec<_>>(), ["bathroom", "bedroom", "dressing", "guest_bedroom", "wetroom"]);
        // Actions declared on a room resolve to labels via the catalog (or fall back to id).
        let labels = reg.action_labels("kitchen");
        // If kitchen declares actions, every label is non-empty.
        for l in &labels {
            assert!(!l.is_empty());
        }
    }

    /// The zone -> room_type -> rooms.ron join (room-identity increment). A zone naming "computer"
    /// yields exactly that entry's action ids; a zone naming a key rooms.ron does not have yields
    /// none (and warns, see `lookup_type`); a zone with no room_type, or an unknown zone id, yields
    /// none quietly.
    #[test]
    fn a_zone_room_type_joins_to_its_rooms_ron_actions_and_an_unknown_one_yields_none() {
        use crate::home_structure::{HomeStructure, Zone};
        let dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let reg = RoomTypeRegistry::load(&dir);
        let mut h: HomeStructure = ron::from_str("(width: 10.0, depth: 10.0, height: 3.0)").expect("parses");
        let zone = |id: &str, room_type: Option<&str>| Zone { finish: Default::default(),
            id: id.to_string(),
            type_id: "room_study".to_string(),
            origin: (0.0, 0.0, 0.0),
            size: (3.0, 3.0, 3.0),
            label: String::new(),
            room_type: room_type.map(str::to_string),
        };
        h.zones.push(zone("z-computer", Some("computer")));
        h.zones.push(zone("z-typo", Some("no_such_room_type")));
        h.zones.push(zone("z-bare", None));

        // The shipped computer entry's own action list, in its order; if the data changes this
        // expectation changes with it (the join must hand back exactly what rooms.ron says).
        let got = h.room_actions_for("z-computer", &reg);
        assert_eq!(got, vec!["use_terminal", "manage_saves", "review_tasks"], "the computer entry's actions");
        for a in &got {
            assert!(reg.actions.contains_key(a), "action id '{a}' exists in room_actions.ron");
        }
        assert!(h.room_actions_for("z-typo", &reg).is_empty(), "an unknown room_type yields no actions");
        assert!(reg.lookup_type("no_such_room_type").is_none(), "and the lookup itself is None (warned)");
        assert!(h.room_actions_for("z-bare", &reg).is_empty(), "a zone without a room_type yields none");
        assert!(h.room_actions_for("no-such-zone", &reg).is_empty(), "an unknown zone id yields none");
    }

    /// `function_for` is the HUD's view of the same join: a room_type resolves name / purpose /
    /// action labels from rooms.ron; a zone-named room with no room_type shows its zone label; an
    /// anonymous room shows its id.
    #[test]
    fn function_for_resolves_the_room_type_and_falls_back_to_label_then_id() {
        let dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let reg = RoomTypeRegistry::load(&dir);
        let room = |id: &str, room_type: Option<&str>, label: &str| RoomInfo {
            id: id.to_string(),
            center: glam::Vec3::ZERO,
            dimensions: glam::Vec3::ONE,
            is_hologram_room: false,
            is_spawn_room: false,
            room_type: room_type.map(str::to_string),
            label: label.to_string(),
            label_is_name: false,
            roofed: 0.0,
        };
        // The homestead's great room: the living room, with the screens den's workstation in it
        // since 2026-11-13 (its name and purpose from rooms.ron, its actions as labels).
        let f = reg.function_for(&room("room-common", Some("livingroom"), "Great room"));
        assert_eq!(f.display_name, "Living Room");
        assert!(f.purpose.to_lowercase().contains("workstation"), "purpose from rooms.ron: {}", f.purpose);
        assert!(f.actions.contains(&"Use Terminal".to_string()), "action LABELS, not ids: {:?}", f.actions);
        let f = reg.function_for(&room("room-entry", None, "Entry"));
        assert_eq!(f.display_name, "Entry", "no room_type -> the zone label");
        assert!(f.actions.is_empty() && f.purpose.is_empty());
        let f = reg.function_for(&room("room_7", None, ""));
        assert_eq!(f.display_name, "room_7", "no zone at all -> the id");
        // A legacy fibonacci id is itself the key (unchanged behaviour).
        let f = reg.function_for(&room("kitchen", None, ""));
        assert_eq!(f.display_name, "Kitchen");
    }

    /// THE CHARACTER STATIONS EXIST AND ARE EXACTLY ONE ROOM EACH (2026-09-19).
    ///
    /// Two things in the engine ask "which room changes your look": the walk-up that opens the
    /// showroom (`src/lib.rs`) and the podium the character avatar stands on
    /// (`src/engine/world_load.rs`). Both resolve it by ASKING THE DATA rather than by matching
    /// a room id, which is what makes any authored home get the stations for free, and which is
    /// exactly why it needs a test: an answer of "no room does that" is silent, and the feature
    /// simply does nothing. It had already been dead once for that reason.
    ///
    /// PROVEN RED: remove `customize_appearance` from the bedroom in data/rooms.ron, or reword
    /// an action's `page` in data/rooms/room_actions.ron, and this fails naming the page.
    #[test]
    fn the_shipped_home_has_one_appearance_room_and_one_wardrobe_room() {
        let root = std::path::Path::new(env!("HUMANITY_REPO_ROOT"));
        let reg = RoomTypeRegistry::load(&root.join("data"));
        let ship = crate::ship_structure::ShipStructure::load_and_assemble_shipped(&root.join("data"), None)
            .expect("the shipped ship assembles");
        let rooms = ship.zones[ship.home_zone_index()].body.detect_rooms();
        let opening = |page: &str| -> Vec<&str> {
            rooms
                .iter()
                .filter(|r| reg.action_pages(r).iter().any(|p| p == page))
                .map(|r| r.id.as_str())
                .collect()
        };
        for page in ["appearance", "wardrobe"] {
            let found = opening(page);
            assert_eq!(
                found.len(),
                1,
                "exactly one room in the home should open the '{page}' station, found {found:?}"
            );
        }
        assert_ne!(
            opening("appearance")[0],
            opening("wardrobe")[0],
            "the mirror and the wardrobe are different rooms, so one walk-up cannot shadow the other"
        );
        // And the pages themselves are real action pages, not typos this test would accept.
        assert!(
            reg.actions.values().any(|a| a.page == "appearance"),
            "data/rooms/room_actions.ron still has an action that opens the appearance editor"
        );
        assert!(
            reg.actions.values().any(|a| a.page == "wardrobe"),
            "data/rooms/room_actions.ron still has an action that opens the wardrobe"
        );
    }
}
