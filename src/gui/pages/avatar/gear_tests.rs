//! What gear.rs shows and asks for: with the game's own items and gear, drawn in a plain panel.

use super::*;
use humanity_systems::equipment::EquipmentRegistry;
use humanity_systems::inventory::ItemRegistry;

/// Somebody in a combat helmet with a pistol in hand, and in the backpack a sword, a round shield, arrows in two stacks and food.
pub(super) fn armed(state: &mut GuiState) {
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let read = |f: &str| std::fs::read(data.join(f)).unwrap();
    state.prefs.item_registry = ItemRegistry::from_csv(&read("items.csv")).unwrap();
    state.prefs.equipment = EquipmentRegistry::from_csv(&read("equipment.csv")).unwrap();
    state.player.outfit.put_on("head", "helmet_combat_0".into(), 0, 0);
    state.player.outfit.put_on("grip_r", "pistol_0".into(), 0, 0);
    let mut add = |id: &str, quantity: u32| {
        let name = state.prefs.item_registry.items[id].name.clone();
        state.world.inventory_items.push(Some(crate::gui::GuiItemSlot { item_id: id.into(), name, quantity, ..Default::default() }));
    };
    [("sword_0", 1), ("shield_round_0", 1), ("arrow_0", 50), ("arrow_0", 12), ("axe_0", 1)].into_iter().for_each(|(id, n)| add(id, n));
}

struct Page {
    ctx: egui::Context,
    theme: Theme,
    state: GuiState,
}

impl Page {
    fn new() -> Self {
        let (ctx, theme) = crate::gui::pages::avatar::tests::ctx();
        Self { ctx, theme, state: GuiState::default() }
    }

    fn frame(&mut self, events: Vec<egui::Event>) -> egui::FullOutput {
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(700.0, 900.0))), events, ..Default::default() };
        let (theme, state) = (&self.theme, &mut self.state);
        self.ctx.run_pass(input, |ctx| {
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| draw(ui, theme, state)));
        })
    }

    fn words(&mut self) -> Vec<String> {
        self.frame(Vec::new());
        let out = self.frame(Vec::new());
        crate::gui::pages::avatar::tests::texts(&out).into_iter().map(|(w, _)| w).collect()
    }

    /// Press the nth thing that says `words`.
    fn press(&mut self, words: &str, nth: usize) {
        self.frame(Vec::new());
        let out = self.frame(Vec::new());
        let at = crate::gui::pages::avatar::tests::texts(&out).into_iter().filter(|(w, _)| w == words).nth(nth).unwrap_or_else(|| panic!("{words} is drawn")).1.center();
        let button = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        self.frame(vec![egui::Event::PointerMoved(at)]);
        self.frame(vec![button(true)]);
        self.frame(vec![button(false)]);
    }

    fn type_name(&mut self, name: &str) {
        self.ctx.data_mut(|m| m.insert_temp(egui::Id::unique("avatar_gear_set_name"), name.to_string()));
    }
}

/// With nothing worn and nothing carried only the saved sets are there, saying how the first is made.
#[test]
fn a_part_with_nothing_to_show_is_not_there() {
    let mut page = Page::new();
    let words = page.words();
    assert!(words.iter().any(|w| w == t("avatar.gear.sets_none")), "{words:?}");
    for gone in [t("avatar.gear.protects"), t("avatar.gear.weapons"), t("avatar.gear.ammo")] {
        assert!(!words.iter().any(|w| w == gone), "{gone}");
    }
}

#[test]
fn armor_weapons_and_ammunition_are_named_with_their_numbers() {
    let mut page = Page::new();
    armed(&mut page.state);
    let words = page.words();
    let blows = labelled(t("things.field.armor_kinetic"), "45%");
    let arrows = labelled("Arrow", "62");
    let hit = tf("avatar.gear.weapon", &[("damage", &16), ("reach", &2.2)]);
    for there in [blows.as_str(), "Sword", "Round Shield", arrows.as_str(), hit.as_str()] {
        assert!(words.iter().any(|w| w == there), "{there} in {words:?}");
    }
    // An axe is a tool in items.csv, and the pistol is in the hand already.
    assert!(!words.iter().any(|w| w == "Pistol" || w == "Axe"), "{words:?}");
    // By name: the round shield stands first.
    page.press(t("avatar.gear.hold"), 1);
    assert_eq!(page.state.acting.pending_equip.as_deref(), Some("sword_0"));
}

#[test]
fn a_set_is_saved_put_on_and_forgotten() {
    let mut page = Page::new();
    armed(&mut page.state);
    page.press(t("common.save"), 0);
    assert!(page.state.player.saved_sets.is_empty(), "no name, no set");
    page.type_name("Guard");
    page.press(t("common.save"), 0);
    let sets = page.state.player.saved_sets.clone();
    assert_eq!(sets.iter().map(|s| (s.name.as_str(), s.wears.len())).collect::<Vec<_>>(), [("Guard", 2)]);
    assert!(std::mem::take(&mut page.state.prefs.settings_dirty), "config.json is written");
    let words = page.words();
    assert!(words.iter().any(|w| w == t("avatar.gear.on")), "it is on: {words:?}");
    assert!(!words.iter().any(|w| w == t("avatar.gear.wear")), "and cannot be put on again: {words:?}");

    page.state.player.outfit.take_off("head");
    page.press(t("avatar.gear.wear"), 0);
    assert_eq!(page.state.acting.pending_wear_set, Some(sets[0].clone()));
    page.press(t("avatar.gear.forget"), 0);
    assert!(page.state.player.saved_sets.is_empty() && page.state.prefs.settings_dirty);
}

#[test]
fn what_stayed_off_is_named_with_why() {
    let mut page = Page::new();
    armed(&mut page.state);
    let say = |off: &[(&str, Option<NotOn>)]| went_on(&page.state, "Guard", &off.iter().map(|(id, why)| (id.to_string(), *why)).collect::<Vec<_>>());
    assert_eq!(say(&[]), tf("avatar.gear.all_on", &[("set", &"Guard")]));
    let both = list_and(&["Sword", "gone_from_the_game"]);
    assert_eq!(say(&[("sword_0", Some(NotOn::NotThere)), ("gone_from_the_game", None)]), tf("avatar.gear.some_on", &[("set", &"Guard"), ("things", &both)]));
    assert_eq!(say(&[("sword_0", Some(NotOn::NoRoom))]), tf("avatar.gear.no_room", &[("set", &"Guard"), ("things", &"Sword")]));
}

/// The part as it stands in Avatar's first column on a 2560-wide screen, with two sets saved.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_avatar_gear() {
    crate::gui::ui_snapshots::render_page_png("avatar_gear", 860, 1000, |ctx, theme, state| {
        state.world.inventory_items.clear();
        armed(state);
        state.player.outfit.put_on("chest", "jacket_heavy_0".into(), 0, 0);
        let set = |name: &str, wears: &[(&str, &str)]| SavedSet { name: name.into(), wears: wears.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() };
        state.player.saved_sets = vec![
            set("Night watch", &[("head", "helmet_combat_0"), ("chest", "jacket_heavy_0"), ("grip_r", "pistol_0")]),
            set("Sword and shield", &[("head", "helmet_combat_0"), ("grip_r", "sword_0"), ("grip_l", "shield_round_0")]),
        ];
        ctx.root_ui(|root| {
            egui::CentralPanel::default().frame(egui::Frame::NONE.fill(theme.bg_panel()).inner_margin(theme.card_padding)).show(root, |ui| {
                crate::gui::pages::inventory::section(ui, theme, state, "equipment", crate::gui::pages::inventory::Trees { force: Some(true), default_open: true }, &mut Default::default());
            });
        });
    });
}
