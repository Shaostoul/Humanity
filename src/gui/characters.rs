//! What the GUI knows about the characters (bodies and their animation), published by
//! `engine::animation` and read by the character page and the Dev page. Moved out of `GuiState`
//! (2026-11-09, character animation rung 2a) as one cluster, so the GUI state's monolith does not
//! grow with each rung (tests/file_size_ratchet.rs).

/// The wall of faces as the character page has it open (gui/pages/showroom/faces.rs). Never saved: what comes of it is
/// an ordinary look.
#[derive(Debug, Clone)]
pub struct FacesWall {
    /// The order it hangs in this time.
    pub seed: u32,
    /// Who is picked, as places in `Faces::faces`, the longest first.
    pub picked: Vec<usize>,
    /// Which child of those it is (`Faces::mix`).
    pub child: u32,
    /// What is taken over from them.
    pub take: humanity_core::faces::Take,
    /// The look they had before the first pick.
    pub before: Option<humanity_core::ecs::components::Appearance>,
    /// The pass it was last drawn in: not drawn for one, it was closed.
    pub drawn: u64,
}

impl Default for FacesWall {
    fn default() -> Self {
        FacesWall { seed: 1, picked: Vec::new(), child: 0, take: humanity_core::faces::Take::ALL, before: None, drawn: 0 }
    }
}

/// The wall as it ships, for the tests and the snapshots of the page.
#[cfg(test)]
pub(crate) fn shipped_faces() -> humanity_core::faces::Faces {
    #[derive(serde::Deserialize)]
    struct Slider {
        id: String,
        group: String,
    }
    #[derive(serde::Deserialize)]
    struct Details {
        sliders: Vec<Slider>,
    }
    let text = |file: &str| std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/characters").join(file)).unwrap();
    let d: Details = ron::from_str(&text("details.ron")).unwrap();
    humanity_core::faces::Faces::parse(&text("faces.ron"), d.sliders.iter().map(|s| (s.id.as_str(), s.group.as_str()))).unwrap()
}

/// Bodies made from a shipped one by files alone (humanity_animation::own_body), by the id a look names: the one each is like, and whether it has an
/// adult's size and proportions. The shipped ones are in it too, like themselves.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct KnownAs(pub std::collections::BTreeMap<String, (String, bool)>);

impl KnownAs {
    /// Is it one somebody made at home?
    pub fn own(&self, body: &str) -> bool {
        self.0.get(body).is_some_and(|(like, _)| like != body)
    }

    /// Does this look have an adult's body (`player_look::grown_up`)?
    pub fn grown_up(&self, a: &humanity_core::ecs::components::Appearance) -> bool {
        let (body, adult) = self.0.get(&a.body_type).map_or((a.body_type.as_str(), true), |(like, adult)| (like.as_str(), *adult));
        adult && humanity_core::player_look::grown_up(body, &a.skin_age, a.height_scale, &a.detail)
    }

    /// A look as others are told it: a body of one's own stays at home, and they see the one it is like.
    pub fn for_others(&self, a: &humanity_core::ecs::components::Appearance) -> humanity_core::ecs::components::Appearance {
        humanity_core::ecs::components::Appearance { body_type: self.0.get(&a.body_type).map_or_else(|| a.body_type.clone(), |(like, _)| like.clone()), ..a.clone() }
    }
}

/// A pattern swimwear can be made of (data/patterns/), as the page shows it.
#[derive(Debug, Clone)]
pub struct PatternChoice {
    pub name: String,
    /// Its own colors.
    pub colors: Vec<String>,
    /// Does it repeat, so that it can be larger and turned? A kit's pieces have their places.
    pub repeats: bool,
    pub picture: std::sync::Arc<egui::ColorImage>,
    /// What the picture shows, which is what whoever clicks it wears: as they wore it last, or as its file has it.
    pub shown: humanity_core::patterns::Worn,
}

/// `GuiState.player.characters`.
#[derive(Debug, Clone)]
pub struct CharactersGui {
    /// The bodies a character can be drawn with (data/characters/characters.ron's choice ids,
    /// "female" and "male"), published by engine::animation when the character data loads; the
    /// character page's body chooser lists them. Empty until then.
    pub body_choices: Vec<String>,
    /// Each body's shape sliders, by its choice id (2026-11-09; the body files' `shape.sliders`,
    /// published with `body_choices`): the character page draws the chosen body's (build,
    /// proportions, ancestry) and writes their values into `appearance.shape`.
    pub body_sliders: std::collections::BTreeMap<String, Vec<humanity_core::player_look::SliderBlock>>,
    /// How tall the player's own body stands, metres (character animation rung 2a, 2026-11-09):
    /// measured from the chosen body's mesh with the look's height, build and ancestry
    /// (`LoadedBody::standing_height_m` through `shape_for`), published by engine::animation when
    /// the look changes. The character page shows it beside the height slider ("1.62 m"). None
    /// until the character data loads.
    pub my_height_m: Option<f32>,
    /// What a tape measure reads on the player's own body, metres, by the slider whose number it is (2026-12-31,
    /// data/characters/sizes.ron), and the chest's size in letters by each way of counting it, with its slider's id ("34D", "75AA").
    /// Published by engine::animation while the page that asks for them is open (`sizes_shown`, set each frame it is drawn).
    pub my_sizes: std::collections::BTreeMap<String, f32>,
    pub my_cups: (String, Vec<String>),
    pub sizes_shown: bool,
    /// The sliders nobody has who looks younger than an adult (sizes.ron's `grown_ups`), published with `detail_sliders`.
    pub adults_only: Vec<String>,
    /// A size that was typed beside a slider, as it was typed: the engine moves the sliders there.
    pub size_asked: Option<(String, String)>,
    /// The Dev page's Show skeletons (2026-11-09; showcase `skeletons`): every drawn body's joints
    /// and bones on top of everything (engine::animation), so a reshaped skeleton can be seen to
    /// follow its body; with the feet on, where each foot found the ground too. Off by default;
    /// never saved.
    pub show_skeletons: bool,
    /// The Dev page's Feet on the world (2026-11-09, character animation rung 2a; showcase `feet`):
    /// on, every body's feet go onto the ground under them (engine::animation, the animation mode
    /// saying how); off, every body is drawn as its clips make it, as rung 1 did, for a same-boot A/B.
    /// On by default; never saved.
    pub feet_on_world: bool,
    /// Each body's face and body detail sliders by its choice id, in groups (2026-11-09, the look;
    /// data/characters/details.ron, published with `body_choices`): the character page draws the
    /// chosen body's and writes their values into `appearance.detail`.
    pub detail_sliders: std::collections::BTreeMap<String, Vec<humanity_core::player_look::DetailBlock>>,
    /// The muscle sliders move the left and the right each on its own (the page's "Both sides the same"
    /// is off). Never saved: a look with two different sides turns it on by itself.
    pub sides_apart: bool,
    /// The hair styles, brows and lashes a character can wear (garment ids of
    /// data/characters/garments.ron), by kind: "hair", "brows", "lashes", and the ages
    /// of data/characters/skins.ron as "skin". Empty until the look loads.
    pub wearables: std::collections::BTreeMap<String, Vec<String>>,
    /// The outfit slots a player who chose nothing is dressed in (data/characters/characters.ron, `dress`).
    pub dressed_slots: std::collections::BTreeSet<String>,
    /// Colors that living people have, to click beside the free picker: of "skin", "hair" and "eyes" (characters.ron `real_colors`).
    pub real_colors: std::collections::BTreeMap<String, Vec<[f32; 3]>>,
    /// Which shipped body each of them is like, and whether it is an adult's.
    pub known_as: KnownAs,
    /// What swimwear can be made of, for the body one has, once the page asks for it (`patterns_asked`; engine/worn_patterns.rs paints them).
    pub patterns: std::sync::Arc<Vec<PatternChoice>>,
    pub patterns_asked: bool,
    /// How each of them was worn last since the game started, by name: whoever goes back to one has it as it was.
    pub patterns_worn: std::collections::BTreeMap<String, humanity_core::patterns::Worn>,
    /// Those of the hair styles that are grown from the recipe (data/characters/hair.ron): the page shows
    /// their sliders while one of them is worn.
    pub grown_hair: Vec<String>,
    /// The people the page offers to start from (data/characters/faces.ron), None until the look loads.
    pub faces: Option<std::sync::Arc<humanity_core::faces::Faces>>,
    pub wall: FacesWall,
    /// Done was pressed on the character page with a look that may have changed: the engine sends
    /// it to the shared world (`engine::net_route`, at most once every ten seconds, the latest).
    pub look_send: bool,
    /// When the last look went out (seconds of the engine's own clock), for that wait.
    pub look_sent_at: Option<f64>,
}

impl Default for CharactersGui {
    fn default() -> Self {
        CharactersGui {
            body_choices: Vec::new(),
            body_sliders: Default::default(),
            my_height_m: None,
            my_sizes: Default::default(),
            my_cups: Default::default(),
            sizes_shown: false,
            adults_only: Vec::new(),
            size_asked: None,
            show_skeletons: false,
            feet_on_world: true,
            detail_sliders: Default::default(),
            sides_apart: false,
            wearables: Default::default(),
            dressed_slots: Default::default(),
            real_colors: Default::default(),
            known_as: Default::default(),
            patterns: Default::default(),
            patterns_asked: false,
            patterns_worn: Default::default(),
            grown_hair: Vec::new(),
            faces: None,
            wall: Default::default(),
            look_send: false,
            look_sent_at: None,
        }
    }
}
