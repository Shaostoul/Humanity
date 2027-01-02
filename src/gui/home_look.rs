//! Looking round a copy of a home, as the person sees it (the home showcase, docs/design/home-showcase.md): the card on the
//! Home page that opens one or posts it, Walk through on a home somebody posted ([`walk_through`]), and what the game
//! keeps of it (`GuiState.homes.look`). What a button asks for is done by engine/home_look.rs.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::mpsc::Receiver;

use egui::RichText;
use glam::Vec3;
use humanity_core::i18n::{t, tf};
use humanity_core::input::bindings::GameAction;
use humanity_core::platform::device::{has, Capability};
use humanity_protocol::chat_access as access;
use humanity_ship::house_move::room_of;
use humanity_ship::ship_structure::HomeDesign;
use humanity_systems::home_copy::{closed_rooms, rooms_to_shut, HomeCopy, Refused, ENDING, MOST_BYTES};
use humanity_systems::persistence::{SaveSlot, WorldSave};

use crate::gui::pages::chat::access::rank_of;
use crate::gui::pages::files::api::{Item, ItemFile};
use crate::gui::pages::files::{self, item_view};

use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Hint as _};
use crate::gui::GuiState;

/// What a button or the key asks of engine/home_look.rs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ask {
    /// Look round a copy of your own home, made now.
    Mine,
    /// Look round the example home.
    Example,
    /// Look round a home of the Home plans page, by its house (data/homes/plans.json).
    Plan(String),
    /// Go back to where you were.
    Back,
    /// Put the copy looked round on the Files page's form, with a picture of it taken from where you stand.
    Post,
}

/// The copy looked round, and what was asked.
#[derive(Default)]
pub struct HomeLook {
    pub ask: Option<Ask>,
    /// The copy looked round now.
    pub now: Option<Looking>,
    /// Your own world on its way back, until it stands again.
    pub returning: Option<Back>,
    /// A home somebody posted, on its way here.
    pub coming: Option<Coming>,
    /// The copy looked round, on its way to the Files page's form.
    pub post: Option<Post>,
}

/// A home somebody posted: its file is fetched and read on a thread of its own, and it waits for the world to stand.
pub struct Coming {
    pub from: Receiver<Result<HomeCopy, String>>,
    pub here: Option<Result<HomeCopy, String>>,
}

/// A copy being posted: its file is written, and its picture is taken once every screen in it has been dark for a moment.
/// The screens of a home show the pages of the person who stands there, and those are nobody else's.
pub struct Post {
    pub home: PathBuf,
    pub picture: PathBuf,
    /// Frames of the world still to pass before the picture.
    pub dark: u32,
}

/// A copy being looked round, and the way back.
pub struct Looking {
    pub copy: HomeCopy,
    /// Somebody else's, posted by them: not yours to post.
    pub theirs: bool,
    /// Tells this look from the last one.
    pub n: u64,
    pub back: Back,
}

/// The world left behind, kept in memory.
pub struct Back {
    pub slot: SaveSlot,
    pub save: WorldSave,
    /// Where the player stood, ship metres.
    pub at: Vec3,
    /// The world picked on the Avatar page, and whether it was played alone.
    pub pairing: String,
    pub solo: bool,
}

impl HomeLook {
    /// The slot of the copy looked round now: it goes before the world picked on the Avatar page (engine/save_slot.rs `wanted`).
    pub fn slot(&self) -> Option<SaveSlot> {
        self.now.as_ref().map(|l| SaveSlot::Shown { n: l.n })
    }

    /// Whether a copy stands in the world, or your own is still on its way back: whatever is given to you now would go into
    /// the copy and be gone with it (engine/shared_build.rs).
    pub fn away(&self) -> bool {
        self.now.is_some() || self.returning.is_some()
    }

    /// Whether the pictures on the screens of the home stay out of the scene now ([`Post`]).
    pub fn screens_dark(&self) -> bool {
        self.post.is_some()
    }

    /// The HUD's two lines while a copy is looked round: whose, and the key back.
    pub fn hud_lines(&self, keys: &str) -> Option<(String, String)> {
        self.now.as_ref().map(|l| (tf("home_look.looking", &[("name", &l.copy.name)]), tf("home_look.key_back", &[("key", &keys)])))
    }
}

/// The card on the Home page (pages/your_home.rs, the widget "show"): a copy of your own home to walk through, or the example's.
pub fn draw_card(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let mut ask = None;
    // A home is walked through from inside the world, once it is there.
    let ready = state.world.world_entered && state.build.ship_structure.is_some();
    let can_have_posted = files::signed_in_here(state);
    let mut posted = false;
    widgets::card(ui, theme, |ui| {
        ui.set_min_width(ui.available_width());
        if !widgets::section_disclosure(ui, theme, ("your_home_sec", "show"), t("home_look.title"), None) { // i18n-exempt: a section id, never shown
            return;
        }
        if let Some(l) = &state.homes.look.now {
            ui.label(RichText::new(tf("home_look.looking", &[("name", &l.copy.name)])).size(theme.font_size_body).color(theme.text_primary()));
            widgets::body_hint(ui, theme, t("home_look.nothing_kept"));
            ui.add_space(theme.spacing_sm);
            let may_post = !l.theirs && state.chat.protected.setup.home_copy_allowed();
            ui.horizontal_wrapped(|ui| {
                if widgets::Button::primary(t("home_look.back")).hint("home_look.back_hint").show(ui, theme) {
                    ask = Some(Ask::Back);
                }
                if may_post && widgets::Button::secondary(t("home_look.post")).hint("home_look.post_hint").show(ui, theme) {
                    ask = Some(Ask::Post);
                }
            });
            if may_post {
                widgets::body_hint(ui, theme, t("home_look.post_note"));
                if only_the_address(state) {
                    widgets::glossary_text(ui, theme, "home_look.post_unverified");
                }
            } else if !l.theirs {
                widgets::body_hint(ui, theme, t("home_look.protected"));
            }
            return;
        }
        widgets::body_hint(ui, theme, t("home_look.intro"));
        ui.add_space(theme.spacing_sm);
        ui.horizontal_wrapped(|ui| {
            if widgets::Button::primary(t("home_look.mine")).hint("home_look.mine_hint").disabled(!ready).show(ui, theme) {
                ask = Some(Ask::Mine);
            }
            if widgets::Button::secondary(t("home_look.example")).hint("home_look.example_hint").disabled(!ready).show(ui, theme) {
                ask = Some(Ask::Example);
            }
            if can_have_posted && widgets::Button::secondary(t("home_look.posted")).hint("home_look.posted_hint").show(ui, theme) {
                posted = true;
            }
        });
        if !ready {
            widgets::body_hint(ui, theme, t("home_look.play_first"));
        } else if let Some(home) = state.build.ship_structure.as_ref().and_then(|s| s.home_design()) {
            draw_closed(ui, theme, &home, &state.homes.private_kinds, &mut state.homes.closed_to_visitors);
        }
    });
    ui.add_space(theme.spacing_sm);
    if posted {
        files::open_mine(state, KIND);
    }
    if ask.is_some() {
        state.homes.look.ask = ask;
        state.enter_world();
    }
}

/// Whether a home this person posted would be an address to the others here and no card: links are drawn for posters who are
/// verified (pages/chat/access.rs). Not said while the server has not told who they are.
fn only_the_address(state: &GuiState) -> bool {
    let me = &state.profile.profile_public_key;
    state.chat.chat_users.iter().any(|u| &u.public_key == me) && !access::shows_links(rank_of(state, me))
}

/// The rooms of `home` that can be closed to visitors, each with a tick: one list, whatever a visitor comes to see
/// (`home_copy::closed_rooms`). What is ticked or not by hand goes into `chosen`, which is saved with the home.
pub fn draw_closed(ui: &mut egui::Ui, theme: &Theme, home: &HomeDesign, private: &BTreeSet<String>, chosen: &mut BTreeMap<String, bool>) {
    let rooms = rooms_to_shut(home);
    if rooms.is_empty() {
        return;
    }
    ui.add_space(theme.spacing_sm);
    ui.label(RichText::new(t("home_look.shut")).size(theme.font_size_body).color(theme.text_primary()));
    let closed = closed_rooms(home, private, chosen);
    ui.horizontal_wrapped(|ui| {
        for z in rooms {
            let id = room_of(&z.id);
            let mut ticked = closed.contains(id);
            let name = if z.label.is_empty() { id } else { &z.label };
            if ui.checkbox(&mut ticked, name).hint("home_look.shut_hint").changed() {
                chosen.insert(id.to_string(), ticked);
            }
        }
    });
}

/// Whether `f` is a copy of a home, by its name.
pub fn is_home(f: &ItemFile) -> bool {
    names_a_home(&f.filename)
}

fn names_a_home(file: &str) -> bool {
    file.rsplit_once('.').is_some_and(|(_, ending)| ending.eq_ignore_ascii_case(ENDING))
}

/// Why the file named `file` does not leave this device, in words: it is a copy of a home and the protected setup is on. Every
/// way a person sends a file asks this first: the Files page's form, a file added to an item, an upload carried on, and the
/// chat's Attach. None for any other file.
pub fn stays_here(state: &GuiState, file: &str) -> Option<&'static str> {
    (names_a_home(file) && !state.chat.protected.setup.home_copy_allowed()).then(|| t("home_look.protected"))
}

/// Whether `item` can be walked through here: it holds a home, and this device has the 3D world.
pub fn can_walk(item: &Item) -> bool {
    has(Capability::World3d) && item_view::files_of(item).iter().any(is_home)
}

/// Why a copy did not open, in words.
pub fn refused(why: Refused) -> String {
    t(match why {
        Refused::TooLarge => "home_look.too_large",
        Refused::Broken => "home_look.broken",
    })
    .to_string()
}

/// Walk through the home in `item`: into the world, where it stands as soon as it is here (engine/home_look.rs). It goes by
/// the item's title.
pub fn walk_through(state: &mut GuiState, item: &Item) {
    let Some(f) = item_view::files_of(item).into_iter().find(is_home) else { return };
    let (url, header) = item_view::address(state, item, &f);
    let title = item.display_title();
    let (done, from) = std::sync::mpsc::channel();
    state.shell.pending_notices.push(tf("home_look.coming", &[("name", &title)]));
    let fetch = move || {
        let header = header.as_ref().map(|(n, v)| (*n, v.as_str()));
        let bytes = crate::net::http::fetch_at_most(&url, header, MOST_BYTES, |_| refused(Refused::TooLarge), |why| tf("home_look.not_fetched", &[("why", &why)]));
        let _ = done.send(bytes.and_then(|b| HomeCopy::read(&b).map_err(refused)).map(|copy| copy.called(&title)));
    };
    // A thread that does not start drops its end, and the wait says so.
    let _ = std::thread::Builder::new().name("home_copy_fetch".into()).spawn(fetch);
    state.homes.look.coming = Some(Coming { from, here: None });
    into_the_world(state);
}

/// Walk through a home of the Home plans page, by its house (data/homes/plans.json): it stands as soon as the world does.
pub fn walk_plan(state: &mut GuiState, design: &str) {
    state.homes.look.ask = Some(Ask::Plan(design.to_string()));
    into_the_world(state);
}

/// Into the world, from any page: back into it, or in for the first time.
fn into_the_world(state: &mut GuiState) {
    if state.world.world_entered {
        state.enter_world();
    } else {
        crate::gui::pages::avatar::enter_world(state, false);
    }
}

/// What the card's and the item's window's button says.
pub fn walk_button(small: bool) -> widgets::Button<'static> {
    let b = widgets::Button::primary(t("home_look.walk")).hint("home_look.walk_hint");
    if small { b.size(widgets::ButtonSize::Small) } else { b }
}

/// The copy's file and its picture are ready: the Files page's own form opens with them, posting in #showcase ticked. The
/// person reads it over, names it and sends it, or closes it and nothing has left this computer.
pub fn open_form(state: &mut GuiState, home: PathBuf, picture: Option<PathBuf>) {
    let files: Vec<PathBuf> = std::iter::once(home).chain(picture).collect();
    crate::gui::pages::files::upload_dropped(state, &files, Some(SHOWCASE.into()));
    if let Some(form) = state.tools.files.form.as_mut() {
        // A card with no title says its file's name.
        form.title = t("home_look.item_title").to_string();
        for picture in &mut form.more {
            picture.role = crate::gui::pages::files::api_items::FileRole::Cover;
        }
    }
    state.go(crate::gui::GuiPage::Files, crate::gui::How::From);
}

/// What a copy of a home is on the Files page (data/files/kinds.json).
const KIND: &str = "home";

/// The chat room for what people made (data/server/default_channels.json).
pub(crate) const SHOWCASE: &str = "showcase";

/// The key's words, for the HUD's line.
pub fn keys(state: &GuiState) -> String {
    state.prefs.keybinds.key_words(GameAction::GoBackHome)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::pages::test_clicks::Kit;
    use crate::gui::ChatUser;

    /// THE CARD IS WHERE THE WORDS SAY: on the Home page, under Game, as the shipped layout has it, and on no second page. (It stood on
    /// Life's Home plans until a try in the game on 2026-12-25 looked for it on the Home page and found none.)
    #[test]
    fn the_card_stands_on_your_home_and_nowhere_else() {
        let mut state = GuiState::default();
        let title = t("home_look.title");
        assert!(Kit::new(crate::gui::pages::your_home::draw).shows(&mut state, title));
        assert!(!Kit::new(crate::gui::pages::homes::draw).shows(&mut state, title));
    }

    /// THE CARD OFFERS NO POSTING UNDER THE PROTECTED SETUP: it says why instead; and beside the button it says who can open what
    /// is posted.
    #[test]
    fn a_protected_device_is_told_why_there_is_no_button_to_post() {
        let kit = Kit::new(|ctx, theme, state| {
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| draw_card(ui, theme, state)));
        });
        let home = humanity_systems::persistence::SavedHome { design: HomeDesign::built_in("homestead").unwrap(), machines: Default::default() };
        let copy = HomeCopy::of("A home", "homestead", &home, &[]).unwrap();
        let save = WorldSave::new_offline(String::new(), String::new());
        let back = Back { slot: Default::default(), save, at: Default::default(), pairing: String::new(), solo: true };
        let mut state = GuiState::default();
        state.homes.look.now = Some(Looking { copy, theirs: false, n: 1, back });
        for on in [false, true] {
            state.chat.protected.setup.on = on;
            let shown = |state: &mut GuiState, key: &'static str| kit.shows(state, t(key));
            assert_eq!((shown(&mut state, "home_look.post"), shown(&mut state, "home_look.post_note")), (!on, !on), "the setup {on}");
            assert_eq!(shown(&mut state, "home_look.protected"), on);
        }
    }

    /// Who posts a home before an admin verified them is told what the others would see, and nobody else is.
    #[test]
    fn who_is_not_verified_is_told_their_home_would_be_a_bare_address() {
        let mut state = GuiState::default();
        state.profile.profile_public_key = "me".into();
        assert!(!only_the_address(&state), "the server has not said who they are");
        for (role, told) in [("member", true), ("verified", false), ("admin", false)] {
            state.chat.chat_users = vec![ChatUser { name: "Ada".into(), public_key: "me".into(), role: role.into(), status: "online".into() }];
            assert_eq!(only_the_address(&state), told, "{role}");
        }
    }
}
