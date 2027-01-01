//! Theme system loaded from data/gui/theme.ron.
//! Provides typed access to all styling variables and applies them to egui.

use egui::{Color32, Context, Stroke, Vec2, Visuals};
use serde::{Deserialize, Serialize};

pub mod parts;
pub mod file;
/// How the icons are drawn.
pub mod icon_look;
/// How the words, and the lines round and between things, are drawn.
pub mod text_look;
pub mod line_look;
/// How the 3D game's screen is drawn, and what lies behind the pages.
pub mod game_look;
pub mod ground_look;
/// Colours that stay apart to color-blind eyes.
pub mod eyes;
/// The drawing of both.
pub mod drawing;
/// The drawing of what lies behind the pages.
pub mod ground;
/// The colour of each person's name and picture.
pub mod people;
/// What a control does under the pointer.
pub mod pointed;
/// The ready-made looks.
pub mod ready;
/// A whole look as a theme: ready-made, a person's own, or one sent to them.
pub mod share;
pub use file::load_theme;
mod realm_shades;
pub use realm_shades::RealmShades;

type C = (f32, f32, f32, f32);

/// How thick a line round something is drawn, in points. Every one is made thicker, dashed or faded in one
/// place, by the look a person chose (line_look.rs).
pub const LINE: f32 = 1.0;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Theme {
    pub bg_primary: C,
    pub bg_secondary: C,
    pub bg_tertiary: C,
    pub bg_card: C,
    /// Odd-row stripe background for tables/lists (operator 2026-06-08: a subtle
    /// #020202 against the #000000 panel). Drives egui's faint_bg_color.
    #[serde(default = "default_row_stripe")]
    pub row_stripe: C,
    pub bg_modal: C,
    pub accent: C,
    pub accent_hover: C,
    pub text_primary: C,
    pub text_secondary: C,
    pub text_muted: C,
    pub text_on_accent: C,
    /// Emphasised text: every uncoloured `.strong()` label (egui takes the
    /// strong colour from `widgets.active.fg_stroke`, see `apply_to_egui`)
    /// and the stroke of a control while it is pressed. One step brighter
    /// than `text_primary`, because the app's font has no bold face, so
    /// brighter ink IS the emphasis (the chat row paints bold spans white for
    /// the same reason). It used to borrow `text_on_accent`, the near-black
    /// ink for orange buttons, which made every plain strong label almost
    /// invisible on the black panels (the Watch page's "Live now").
    #[serde(default = "default_text_strong")]
    pub text_strong: C,
    pub success: C,
    pub warning: C,
    /// The ground under a standing caution (2026-10-30): the unfinished-software strip at the
    /// bottom of every app page (gui/bottom_strip.rs), a dark amber that `warning` text, the
    /// body text, the muted text and the accent all read on (scripts/tests/contrast.test.js).
    #[serde(default = "default_warning_bg")]
    pub warning_bg: C,
    pub danger: C,
    /// The ground under something that went past a limit or failed (2026-10-24, operator: "the
    /// character spots that go beyond the character limit have their background highlight dark
    /// red and the text change from white to red"): a dark red that `danger` text reads on.
    #[serde(default = "default_danger_bg")]
    pub danger_bg: C,
    pub info: C,
    /// Solar-system orbit ring color in the FPS sky (v0.786, operator sky
    /// settings). Default = the near-black #020305 the rings always used.
    #[serde(default = "default_orbit_line")]
    pub orbit_line: C,
    /// Constellation figure line color in the FPS sky + Cosmos night-sky
    /// (v0.786). Default = the operator-chosen teal #224444.
    #[serde(default = "default_constellation_line")]
    pub constellation_line: C,
    // ── The Maps page's symbols (Maps increment 2, docs/design/maps-zoom-to-anything.md):
    // the space behind the Solar System view, its orbit lines by kind of body, its names and
    // the dark edge that keeps a name readable over a bright globe, the belts' dust (rock and
    // ice) and the reference rings and Lagrange markers. Body colours are DATA, not theme
    // (sol.json `map_color`): Mars is red whatever the theme.
    #[serde(default = "default_map_space")]
    pub map_space: C,
    #[serde(default = "default_map_orbit_planet")]
    pub map_orbit_planet: C,
    #[serde(default = "default_map_orbit_moon")]
    pub map_orbit_moon: C,
    #[serde(default = "default_map_orbit_minor")]
    pub map_orbit_minor: C,
    #[serde(default = "default_map_label")]
    pub map_label: C,
    #[serde(default = "default_map_label_minor")]
    pub map_label_minor: C,
    #[serde(default = "default_map_label_halo")]
    pub map_label_halo: C,
    #[serde(default = "default_map_belt")]
    pub map_belt: C,
    #[serde(default = "default_map_belt_outer")]
    pub map_belt_outer: C,
    #[serde(default = "default_map_reference")]
    pub map_reference: C,
    // The map of the ship's homes (Your home, pages/home_map.rs), 2026-12-23.
    /// A free home.
    #[serde(default = "default_map_home_free")]
    pub map_home_free: C,
    /// A home somebody lives in.
    #[serde(default = "default_map_home_taken")]
    pub map_home_taken: C,
    /// Your own home.
    #[serde(default = "default_map_home_yours")]
    pub map_home_yours: C,
    /// Parks, gardens and trees.
    #[serde(default = "default_map_home_park")]
    pub map_home_park: C,
    /// The shared places.
    #[serde(default = "default_map_home_shared")]
    pub map_home_shared: C,
    /// Main Street, the main paths and the streets' names.
    #[serde(default = "default_map_home_street")]
    pub map_home_street: C,
    /// The clouds behind the homes.
    #[serde(default = "default_map_home_cloud")]
    pub map_home_cloud: C,
    /// The clouds' second colour.
    #[serde(default = "default_map_home_cloud_2")]
    pub map_home_cloud_2: C,
    /// The Roadmap's path. Finished: a living world, and its stretch of the path.
    #[serde(default = "default_map_road_done")]
    pub map_road_done: C,
    /// The Roadmap's path. Being built: half a world.
    #[serde(default = "default_map_road_now")]
    pub map_road_now: C,
    /// The Roadmap's path. Next: a world of lines.
    #[serde(default = "default_map_road_next")]
    pub map_road_next: C,
    /// The Roadmap's path. Later: a world of lines further on.
    #[serde(default = "default_map_road_later")]
    pub map_road_later: C,
    /// A planet's orbit line width on the Maps page, points (moons draw at 80%,
    /// minor bodies at 65%).
    #[serde(default = "default_map_orbit_width")]
    pub map_orbit_width: f32,
    /// The size of a planet's name on the Maps page, points (moons and minor
    /// bodies draw at 85%).
    #[serde(default = "default_map_label_size")]
    pub map_label_size: f32,
    /// Maps increment 3, the level shown inside the ship: a room's fill when its room type has
    /// no colour of its own (rooms.ron `default_color`), the line round each room and the
    /// level's walls, and how opaque a fill is (0 to 1) over the floor it names.
    #[serde(default = "default_map_room_fill")]
    pub map_room_fill: C,
    #[serde(default = "default_map_room_edge")]
    pub map_room_edge: C,
    #[serde(default = "default_map_room_fill_alpha")]
    pub map_room_fill_alpha: f32,
    /// The eight colours a chart takes its lines, bars and slices from, in this order: next to each other they
    /// stay apart to every kind of eye (eyes.rs has sets that do so throughout). A colour with a meaning, as
    /// `warning`, is never one of a chart's.
    #[serde(default = "default_chart_1")]
    pub chart_1: C,
    #[serde(default = "default_chart_2")]
    pub chart_2: C,
    #[serde(default = "default_chart_3")]
    pub chart_3: C,
    #[serde(default = "default_chart_4")]
    pub chart_4: C,
    #[serde(default = "default_chart_5")]
    pub chart_5: C,
    #[serde(default = "default_chart_6")]
    pub chart_6: C,
    #[serde(default = "default_chart_7")]
    pub chart_7: C,
    #[serde(default = "default_chart_8")]
    pub chart_8: C,
    /// The faint light outline round each emoji picture, so OpenMoji's black lines still show on a
    /// dark ground (operator, 2026-11-20: "a faint light halo behind each emoji on dark themes, as a
    /// theme setting so it can be adjusted or turned off"; docs/design/emoji.md "The outline"): its
    /// colour, whose opacity is how faint it is, and its width in points (0 turns it off). Drawn
    /// into each picture (`widgets/emoji/outline.rs`); the website's `--emoji-outline` and
    /// `--emoji-outline-width`.
    #[serde(default = "default_emoji_outline")]
    pub emoji_outline: C,
    #[serde(default = "default_emoji_outline_width")]
    pub emoji_outline_width: f32,
    // Each person's own colour, on their picture and their name (theme/people.rs): how strong it is, of 1,
    // and how light, from black at 0 to white at 1.
    #[serde(default = "default_person_strength")]
    pub person_strength: f32,
    #[serde(default = "default_person_light")]
    pub person_light: f32,
    /// How every icon is drawn, and the look of its own any icon was given, by its name (icon_look.rs).
    #[serde(default)]
    pub icons: icon_look::IconLook,
    #[serde(default)]
    pub icons_own: std::collections::BTreeMap<String, icon_look::IconLook>,
    /// How the words are drawn (text_look.rs), and the lines round and between things (line_look.rs).
    #[serde(default)]
    pub text: text_look::TextLook,
    #[serde(default)]
    pub lines: line_look::LineLook,
    /// The game's screen (game_look.rs), and the pattern or picture behind the pages (ground_look.rs).
    #[serde(default)]
    pub game: game_look::GameLook,
    #[serde(default)]
    pub ground: ground_look::GroundLook,
    /// The model inspector (docs/design/model-inspector.md): the three axes it draws at the
    /// origin and on every empty, the box round the visible model, the catalog box it is fitted
    /// to, and the collision shapes.
    #[serde(default = "default_axis_x")]
    pub axis_x: C,
    #[serde(default = "default_axis_y")]
    pub axis_y: C,
    #[serde(default = "default_axis_z")]
    pub axis_z: C,
    #[serde(default = "default_inspect_bounds")]
    pub inspect_bounds: C,
    #[serde(default = "default_inspect_box")]
    pub inspect_box: C,
    #[serde(default = "default_inspect_collision")]
    pub inspect_collision: C,
    pub border: C,
    pub border_focus: C,
    /// The look of whatever is under the pointer, every control in the app (2026-12-17, the
    /// operator: "the way the buttons highlight as I mouse over them is almost imperceptible. We
    /// need to make it more drastic so people with poor vision see it clearly."). Hover used to be
    /// `bg_tertiary`, a background that a dark theme makes as dark as the rest (#010101 over a
    /// #040404 button: darker under the pointer), and the universal button set its own fill, which
    /// egui keeps whatever the pointer does. Now tokens of its own: `hover_fill` laid over the
    /// control's own colour (`hover_over`; a see-through white on a dark theme, a see-through
    /// black on a light one) and an outline `hover_outline_width` wide in `hover_outline` round it.
    /// The fill is mixed in linear light (`translucent`), so 8% white over black is #4f4f4f, not
    /// #141414: strong enough to see (2.6 to 1 from the ground, the outline 21 to 1 round it) and weak
    /// enough that the words on it still read on the lighter grounds of the defaults too
    /// (`text_primary` 4.6 to 1 on their #1a1a22 card); at 22% the words fell to 3.1 to 1.
    #[serde(default = "default_hover_fill")]
    pub hover_fill: C,
    /// The outline round whatever is under the pointer (`hover_fill`).
    #[serde(default = "default_hover_outline")]
    pub hover_outline: C,
    /// The light round whatever is under the pointer, `hover_glow` wide (theme/pointed.rs).
    #[serde(default = "default_hover_glow_color")]
    pub hover_glow_color: C,
    /// The see-through colour laid over a control while it is held down (theme/pointed.rs): it is what says
    /// the press has landed, before anything happens.
    #[serde(default = "default_pressed_fill")]
    pub pressed_fill: C,
    pub badge_owner: C,
    pub badge_admin: C,
    pub badge_mod: C,
    pub badge_verified: C,
    pub badge_donor: C,
    pub badge_live: C,
    pub font_size_small: f32,
    pub font_size_body: f32,
    pub font_size_heading: f32,
    pub font_size_title: f32,
    pub spacing_xs: f32,
    pub spacing_sm: f32,
    pub spacing_md: f32,
    pub spacing_lg: f32,
    pub spacing_xl: f32,
    pub border_radius: f32,
    pub border_radius_lg: f32,
    pub button_height: f32,
    pub button_padding_h: f32,
    /// Vertical padding inside buttons. With button_padding_h, gives buttons even
    /// slim padding; the font then drives the height (operator 2026-06-08: slim,
    /// even-padded buttons). Themeable.
    #[serde(default = "default_button_pad_y")]
    pub button_pad_y: f32,
    /// The smallest height of a control on a phone, in points (Android rung A1, 2026-11-14): a
    /// finger needs about 44 points where a mouse needs 18 (Apple asks 44 pt, Android 48 dp). Read
    /// only when `platform::device::phone()`; a desktop keeps its slim controls. Themeable.
    #[serde(default = "default_touch_target")]
    pub touch_target: f32,
    pub input_height: f32,
    pub sidebar_width: f32,
    pub card_padding: f32,
    pub modal_width: f32,
    /// The widest a single-column page's column stands (Mission, Rules, Laws, Donate...: a longer line
    /// is hard to read), in the middle of the page (widgets/single_column.rs).
    #[serde(default = "default_column_width")]
    pub column_width: f32,

    // Widget variables -- shared across all widgets for consistent UI
    // Spacing
    #[serde(default = "default_row_gap")]
    pub row_gap: f32,
    #[serde(default = "default_section_gap")]
    pub section_gap: f32,
    #[serde(default = "default_item_padding")]
    pub item_padding: f32,
    #[serde(default = "default_panel_margin")]
    pub panel_margin: f32,

    // Sizing
    #[serde(default = "default_icon_size")]
    pub icon_size: f32,
    #[serde(default = "default_icon_small")]
    pub icon_small: f32,
    // Chat message-row avatar: the gutter square + its gap to the content.
    // Shared with the web view via gen-theme-css.js (--avatar-size/--avatar-gap)
    // so both platforms read ONE source. See widgets/row.rs.
    #[serde(default = "default_avatar_size")]
    pub avatar_size: f32,
    #[serde(default = "default_avatar_gap")]
    pub avatar_gap: f32,
    // Chat timestamp-pill corner radius. Shared with web (--pill-radius).
    #[serde(default = "default_pill_radius")]
    pub pill_radius: f32,
    #[serde(default = "default_row_height")]
    pub row_height: f32,
    /// The bar at a sidebar row's left edge that marks the open room or conversation (the chat's
    /// room, DM and scratchpad rows; 2026-11-03, BUG-242).
    #[serde(default = "default_row_accent_width")]
    pub row_accent_width: f32,
    #[serde(default = "default_header_height")]
    pub header_height: f32,
    #[serde(default = "default_status_dot_size")]
    pub status_dot_size: f32,

    // Fonts
    #[serde(default = "default_name_size")]
    pub name_size: f32,
    #[serde(default = "default_body_size")]
    pub body_size: f32,
    #[serde(default = "default_small_size")]
    pub small_size: f32,
    #[serde(default = "default_heading_size")]
    pub heading_size: f32,
    #[serde(default = "default_title_size")]
    pub title_size: f32,

    // Borders
    #[serde(default = "default_border_radius_widget")]
    pub border_radius_widget: f32,

    // Settings layout
    #[serde(default = "default_settings_label_width")]
    pub settings_label_width: f32,

    // Slider styling
    #[serde(default = "default_slider_track_color")]
    pub slider_track: C,
    #[serde(default = "default_slider_track_height")]
    pub slider_track_height: f32,
    #[serde(default = "default_slider_thumb_radius")]
    pub slider_thumb_radius: f32,

    // Checkbox styling
    #[serde(default = "default_checkbox_size")]
    pub checkbox_size: f32,

    // Stat / status row layout (the vitals + any "name | value | bar" table). All
    // themeable so the inventory's aligned columns and the capped status bars are
    // not hardcoded (operator 2026-06-08: universal styling variables, editable).
    #[serde(default = "default_stat_name_width")]
    pub stat_name_width: f32,
    #[serde(default = "default_stat_value_width")]
    pub stat_value_width: f32,
    #[serde(default = "default_status_bar_width")]
    pub status_bar_width: f32,
    /// Height of status / progress bars (vitals + the garden growth bars). Thin
    /// (operator 2026-06-08: ~5px) so rows stay tight; themeable.
    #[serde(default = "default_status_bar_height")]
    pub status_bar_height: f32,
    /// Height of the compact inline action buttons (a table row's
    /// Harvest/Water/Fertilize cluster) — short so several sit cleanly side by side.
    #[serde(default = "default_compact_button_height")]
    pub compact_button_height: f32,
    // Expandable-row column widths (the garden/mining spreadsheet rows + the
    // inventory tree's item column). Three sizes cover the row_cell layouts:
    // narrow (slot numbers), short (status/availability), name (the label column).
    #[serde(default = "default_cell_narrow_width")]
    pub cell_narrow_width: f32,
    #[serde(default = "default_cell_short_width")]
    pub cell_short_width: f32,
    #[serde(default = "default_cell_name_width")]
    pub cell_name_width: f32,

    // Panel backgrounds (used across all pages, avoids hardcoded Color32::from_rgb)
    #[serde(default = "default_bg_panel")]
    pub bg_panel: C,
    #[serde(default = "default_bg_sidebar")]
    pub bg_sidebar: C,
    #[serde(default = "default_bg_sidebar_dark")]
    pub bg_sidebar_dark: C,

    // Badge styling
    #[serde(default = "default_badge_padding")]
    pub badge_padding_h: f32,
    #[serde(default = "default_badge_padding_v")]
    pub badge_padding_v: f32,
    #[serde(default = "default_badge_radius")]
    pub badge_radius: f32,

    // Chat section tint colors (DMs = red, Groups = green, Servers = blue)
    #[serde(default = "default_dm_bg")]
    pub dm_bg: C,
    #[serde(default = "default_dm_row_bg")]
    pub dm_row_bg: C,
    #[serde(default = "default_dm_row_hover")]
    pub dm_row_hover: C,
    #[serde(default = "default_group_bg")]
    pub group_bg: C,
    #[serde(default = "default_group_row_bg")]
    pub group_row_bg: C,
    #[serde(default = "default_group_row_hover")]
    pub group_row_hover: C,
    #[serde(default = "default_server_bg")]
    pub server_bg: C,
    #[serde(default = "default_server_row_bg")]
    pub server_row_bg: C,
    #[serde(default = "default_server_row_hover")]
    pub server_row_hover: C,
    /// The two grounds the rows of a list take in turn, so each stands out (widgets/contents_list.rs, 2026-12-25).
    #[serde(default = "default_list_row_bg")]
    pub list_row_bg: C,
    #[serde(default = "default_list_row_alt_bg")]
    pub list_row_alt_bg: C,

    // ── Chat lane identity accents (v0.851) ──
    // The dm_* / group_* tokens above are deliberately DARK lane tints (they
    // are row backgrounds). Each lane also needs a BRIGHT companion for the
    // marks that must read on top of those tints: the active-row indicator
    // bar and the lane's header text. Migrated from hardcoded Color32
    // literals in pages/chat.rs.
    /// Readable identity accent for the DM lane (active-row bar + "DM: name" header).
    #[serde(default = "default_dm_accent")]
    pub dm_accent: C,
    /// Readable identity accent for the Groups lane (group header text).
    #[serde(default = "default_group_accent")]
    pub group_accent: C,
    /// Identity accent for the local Scratchpad channel row: its active-row
    /// indicator bar, and (alpha-tinted) its active-row background.
    #[serde(default = "default_scratchpad_accent")]
    pub scratchpad_accent: C,

    // ── Studio source-type palette (v0.670) ──
    // Broadcasting Studio canvas colors: each source kind (camera, screen
    // share, mic, chat overlay, image, text, timer) gets a semantic fill so
    // the Program/Preview canvases stay readable at a glance. The source's
    // own opacity slider is applied at draw time on top of these RGB tokens
    // (see studio.rs `with_alpha`), so only the base colors live here.
    // Migrated from hardcoded Color32 literals in pages/studio.rs.
    #[serde(default = "default_studio_source_camera")]
    pub studio_source_camera: C,
    #[serde(default = "default_studio_source_screen")]
    pub studio_source_screen: C,
    #[serde(default = "default_studio_source_microphone")]
    pub studio_source_microphone: C,
    #[serde(default = "default_studio_source_chat")]
    pub studio_source_chat: C,
    #[serde(default = "default_studio_source_image")]
    pub studio_source_image: C,
    #[serde(default = "default_studio_source_text")]
    pub studio_source_text: C,
    #[serde(default = "default_studio_source_timer")]
    pub studio_source_timer: C,
    /// Outline stroke around each source rectangle on the studio canvases.
    #[serde(default = "default_studio_source_border")]
    pub studio_source_border: C,
    /// Source-name label text painted at the center of each source rectangle.
    #[serde(default = "default_studio_source_label")]
    pub studio_source_label: C,
    /// The Music page's part colours (docs/design/music-page.md section 9): each role's notes in the
    /// piano roll and its column in the visualizer, one a role.
    #[serde(default = "default_music_role_pad")]
    pub music_role_pad: C,
    #[serde(default = "default_music_role_bass")]
    pub music_role_bass: C,
    #[serde(default = "default_music_role_drone")]
    pub music_role_drone: C,
    #[serde(default = "default_music_role_choir")]
    pub music_role_choir: C,
    #[serde(default = "default_music_role_bells")]
    pub music_role_bells: C,
    #[serde(default = "default_music_role_melody")]
    pub music_role_melody: C,
    #[serde(default = "default_music_role_percussion")]
    pub music_role_percussion: C,
    #[serde(default = "default_music_role_texture")]
    pub music_role_texture: C,
    /// The "Away: h:mm:ss" AFK timer text in the studio controls bar.
    #[serde(default = "default_studio_afk")]
    pub studio_afk: C,
    /// Background trough of the studio audio-level meter (the fill on top
    /// uses success/warning/danger by level).
    #[serde(default = "default_studio_meter_bg")]
    pub studio_meter_bg: C,

    // Chat buffer size
    #[serde(default = "default_max_messages")]
    pub max_messages: usize,

    // ── Nav category colors (v0.175.0) ──
    // Two-tier nav top categories. These define the canonical colors for
    // Reality (red), Sim (purple), Tools (blue), Settings (gray) in both
    // the active button border and the inactive tinted background. Editable
    // in-app via Settings; previously hardcoded in escape_menu.rs as const.
    #[serde(default = "default_nav_reality")]
    pub nav_reality: C,
    #[serde(default = "default_nav_sim")]
    pub nav_sim: C,
    #[serde(default = "default_nav_tools")]
    pub nav_tools: C,
    #[serde(default = "default_nav_settings")]
    pub nav_settings: C,
    /// Dev top-tier category color (amber). Visibility gated by
    /// `nav_dev_visible`; defaults to ON during the development period
    /// and will flip to OFF at v1.0 unless the user opts in.
    #[serde(default = "default_nav_dev")]
    pub nav_dev: C,

    // Legacy single-row nav group colors. Identity / contextual / system
    // groupings on the legacy nav. Same colors as Reality / (sub-set) /
    // Tools so the design language stays consistent if a user toggles
    // between layouts.
    #[serde(default = "default_nav_legacy_red")]
    pub nav_legacy_red: C,
    #[serde(default = "default_nav_legacy_green")]
    pub nav_legacy_green: C,
    #[serde(default = "default_nav_legacy_blue")]
    pub nav_legacy_blue: C,
    // The section colours past red, green and blue (2026-10-19, the operator: "extending the RGB
    // style to CMY for beyond 3 options"): cyan, magenta and yellow, each a dark fill (`_bg`, as
    // dm_bg / group_bg / server_bg are for red, green, blue) and a bright edge (as nav_legacy_*).
    // The Apps page's Help, Services and Added by you (widgets/tint_section.rs).
    #[serde(default = "default_section_cyan_bg")]
    pub section_cyan_bg: C,
    #[serde(default = "default_section_cyan")]
    pub section_cyan: C,
    #[serde(default = "default_section_magenta_bg")]
    pub section_magenta_bg: C,
    #[serde(default = "default_section_magenta")]
    pub section_magenta: C,
    #[serde(default = "default_section_yellow_bg")]
    pub section_yellow_bg: C,
    #[serde(default = "default_section_yellow")]
    pub section_yellow: C,
    // ── The top menu's category colours (navigation rung 2, 2026-11-03) ──
    // One per category of data/gui/navigation.json, named for its id (docs/design/navigation.md,
    // sections 3 and 13): the primary button's tint and edge, the bar that runs down from it, and
    // the secondary row's tint while it shows that category. Never alone: every button carries
    // its words. The defaults are the design's: Humanity red, Play purple, Chat cyan, the own-life
    // category green, Apps blue, Library magenta, Dev amber, Cheats lime (2026-12-11), Settings grey.
    #[serde(default = "default_nav_cat_humanity")]
    pub nav_cat_humanity: C,
    #[serde(default = "default_nav_cat_play")]
    pub nav_cat_play: C,
    #[serde(default = "default_nav_cat_chat")]
    pub nav_cat_chat: C,
    #[serde(default = "default_nav_cat_own_life")]
    pub nav_cat_own_life: C,
    #[serde(default = "default_nav_cat_stuff")]
    pub nav_cat_stuff: C,
    #[serde(default = "default_nav_cat_apps")]
    pub nav_cat_apps: C,
    #[serde(default = "default_nav_cat_library")]
    pub nav_cat_library: C,
    #[serde(default = "default_nav_cat_dev")]
    pub nav_cat_dev: C,
    #[serde(default = "default_nav_cat_cheats")]
    pub nav_cat_cheats: C,
    #[serde(default = "default_nav_cat_settings")]
    pub nav_cat_settings: C,
    // ── The four corners (docs/design/navigation-redesign.md 13.8, rung 1, 2026-12-14) ──
    // One colour per realm of data/gui/navigation.json's `realms` (the file names these tokens):
    // the slanted piece beside its corner, the border of its corner's part of the bars, the tint
    // round the page while you are in it, and its headings on the Menu page. Beside each stand its
    // brighter shade, its corner's triangle, and its deeper one, the ground of the corner's
    // word (13.26, 2026-12-22, the operator's "That way it's not just black?"; realm_shades.rs keeps
    // the three in order). The defaults are the
    // operator's choice of 2026-12-14 (13.11): "The play button should be green and the chat should
    // be blue. Settings is gray.", in shades that hold white words ("Let's do white text on all text
    // by default", 13.12): Tol's high-contrast red, a mid grey, Tol's bright green and blue, each at
    // least 4.5 to 1 under white. Never alone: every corner carries its icon and its word.
    #[serde(default = "default_realm_life_bright")]
    pub realm_life_bright: C,
    #[serde(default = "default_realm_life")]
    pub realm_life: C,
    #[serde(default = "default_realm_life_deep")]
    pub realm_life_deep: C,
    #[serde(default = "default_realm_system_bright")]
    pub realm_system_bright: C,
    #[serde(default = "default_realm_system")]
    pub realm_system: C,
    #[serde(default = "default_realm_system_deep")]
    pub realm_system_deep: C,
    #[serde(default = "default_realm_play_bright")]
    pub realm_play_bright: C,
    #[serde(default = "default_realm_play")]
    pub realm_play: C,
    #[serde(default = "default_realm_play_deep")]
    pub realm_play_deep: C,
    #[serde(default = "default_realm_society_bright")]
    pub realm_society_bright: C,
    #[serde(default = "default_realm_society")]
    pub realm_society: C,
    #[serde(default = "default_realm_society_deep")]
    pub realm_society_deep: C,
    // The ink on the four corners, their icons and slanted words (13.12, the operator: "Let's do
    // white text on all text by default so they're all consistent looking"): white, in a light theme
    // too, since it stands on the realm colours, never on the page (2026-12-17, the corners at 100%).
    // On a shade it cannot be read on (the bright triangles) black takes its place (13.26).
    #[serde(default = "default_realm_ink")]
    pub realm_ink: C,
    // The tint round the page in the colour of the realm you are in (13.12, the operator: "add a
    // vignette to the interior window area of the color of the page"): its strength at the edges (0 is
    // none, 1 the full colour) and how far in it fades, as a share of the page's shorter side.
    #[serde(default = "default_realm_area_alpha")]
    pub realm_area_alpha: f32,
    #[serde(default = "default_realm_area_depth")]
    pub realm_area_depth: f32,
    // The triangle's side in points when the corners' words are at 45 degrees (the file's
    // `label_style: "diagonal"`); the level style's triangle is the top bar's height.
    #[serde(default = "default_realm_corner_size")]
    pub realm_corner_size: f32,

    // Nav sizing knobs. Pulled out of the hardcoded constants so the
    // operator can tune nav presence without recompiling.
    #[serde(default = "default_nav_separator_height")]
    pub nav_separator_height: f32,
    #[serde(default = "default_nav_active_border_width")]
    pub nav_active_border_width: f32,
    #[serde(default = "default_nav_hover_border_width")]
    pub nav_hover_border_width: f32,
    /// How wide the outline round whatever is under the pointer is, in points (`hover_outline`).
    #[serde(default = "default_hover_outline_width")]
    pub hover_outline_width: f32,
    /// How wide the light round whatever is under the pointer is, in points. 0: none.
    #[serde(default)]
    pub hover_glow: f32,
    /// How solid a control that is off is drawn: 1 as one that is on. Its range (data/gui/looks/ranges.json)
    /// ends before that, so no theme makes the two alike.
    #[serde(default = "default_off_solid")]
    pub off_solid: f32,
    /// How solid the ground of a plain button is: 0 leaves its outline and its words ([`Self::button_face`]).
    #[serde(default = "default_button_fill")]
    pub button_fill: f32,
    // The two rows' sizes, in points (navigation rung 2; docs/design/navigation.md section 7,
    // measured for the operator's 65-inch screen at 4 ft): the primary row and its buttons, their
    // icons (the words are `font_size_body`), the secondary row, its buttons and its words. In
    // points, so the size of everything (the app's zoom, gui/font_size.rs) grows them with everything else.
    #[serde(default = "default_nav_primary_height")]
    pub nav_primary_height: f32,
    #[serde(default = "default_nav_primary_button_height")]
    pub nav_primary_button_height: f32,
    #[serde(default = "default_nav_icon_size")]
    pub nav_icon_size: f32,
    #[serde(default = "default_nav_secondary_height")]
    pub nav_secondary_height: f32,
    #[serde(default = "default_nav_secondary_button_height")]
    pub nav_secondary_button_height: f32,
    #[serde(default = "default_nav_secondary_font_size")]
    pub nav_secondary_font_size: f32,

    // ── Animations (v0.177.0) ──
    // Master switch + per-element style/speed tokens. Lets users turn
    // off RGB cycling (motion-sensitivity / focus mode), pick a static
    // color instead, or change the in-menu attack indicator from red
    // pulse to yellow / flash / etc.
    //
    // animations_enabled = master switch. When false, all animations
    // freeze at their first frame (or are skipped entirely for separators).
    // Style enums use u8 codes so they round-trip cleanly through RON;
    // editor uses radio buttons. See `AnimationStyle` / `AttackStyle`.
    #[serde(default = "default_animations_enabled")]
    pub animations_enabled: bool,
    #[serde(default = "default_nav_separator_anim")]
    pub nav_separator_animation: u8,
    #[serde(default = "default_anim_speed")]
    pub nav_separator_animation_speed: f32,
    #[serde(default = "default_active_border_anim")]
    pub nav_active_border_animation: u8,
    #[serde(default = "default_attack_anim")]
    pub attack_indicator_style: u8,
    #[serde(default = "default_anim_speed")]
    pub attack_indicator_speed: f32,
    /// The attack alert's glow at the screen's edges (BUG-569, 2026-12-20; gui/attack_alert.rs):
    /// how strong its colour is at the very edge, 0 to 1, and how far in it reaches, as a share of
    /// the window's shorter side. Theme > Movement, under the attack indicator's style.
    #[serde(default = "default_attack_glow_alpha")]
    pub attack_glow_alpha: f32,
    #[serde(default = "default_attack_glow_depth")]
    pub attack_glow_depth: f32,
    /// The attack alert's line colour while it is up on a page, set before each frame's pass by
    /// engine/frame_ui_run.rs (gui/attack_alert.rs): [`Theme::border`] answers it, so every line,
    /// edge and border our widgets draw takes the alert's colour. Never saved or read from a file:
    /// egui's colour has no serde in this build, so the skip is what lets the theme compile at all.
    #[serde(skip)]
    pub alert_edges: Option<Color32>,

    /// Show the Dev top-tier category in the nav (Testing / Bugs /
    /// Agents / AI Usage / Files). Default true during the dev period;
    /// at v1.0 this flips to false and only shows when explicitly
    /// toggled in Settings → Account → Developer mode.
    #[serde(default = "default_nav_dev_visible")]
    pub nav_dev_visible: bool,
    /// The cheats switch: every cheat on the Cheats page (pages/cheats.rs, 2026-12-11) at once.
    /// ON during development so every loop is testable in one click; turn OFF for a clean demo or
    /// a public server where players shouldn't be able to conjure resources. Its one control is
    /// on the Cheats page (until 2026-12-11 it was Settings > Animations > Developer cheats).
    /// Since the play-mode system (task #50) every dev tool ALSO requires
    /// PlayMode::Dev (Settings > Gameplay), see `GuiState::cheats_active`;
    /// this flag remains the extra kill-switch on top of the mode.
    #[serde(default = "default_cheats_enabled")]
    pub cheats_enabled: bool,

    // ── The layer scale (navigation rung 3, 2026-11-04; docs/design/navigation.md section 6) ──
    // The website's z-index for each of the operator's layers: gen-theme-css.js writes them as
    // theme.css's --z-* custom properties (a larger z-index is nearer). The desktop holds the same
    // order in egui's orders (gui/layers.rs, `Layer::web_token` names these), and a test there holds
    // the two to one order. Not in the Settings editor: they are the order itself, not a look, and
    // one changed alone could put the menu over a popup (tests/theme_editor_coverage.rs).
    /// 41+: the page (its own parts raised over their neighbours use calc(var(--z-page) + N)).
    #[serde(default = "default_z_page")]
    pub z_page: i32,
    /// 40: the page's drop-downs, context menus and windows that are not full-screen popups.
    #[serde(default = "default_z_page_float")]
    pub z_page_float: i32,
    /// 30: the footer chat.
    #[serde(default = "default_z_footer")]
    pub z_footer: i32,
    /// 21: the unfinished-software warning.
    #[serde(default = "default_z_warning")]
    pub z_warning: i32,
    /// 20: the secondary menu.
    #[serde(default = "default_z_menu_2")]
    pub z_menu_2: i32,
    /// 19: the secondary row's More.
    #[serde(default = "default_z_menu_2_drop")]
    pub z_menu_2_drop: i32,
    /// 10: the primary menu.
    #[serde(default = "default_z_menu_1")]
    pub z_menu_1: i32,
    /// 9: the primary row's drop-downs (help, notices, the phone's All pages).
    #[serde(default = "default_z_menu_1_drop")]
    pub z_menu_1_drop: i32,
    /// 5: a full-screen popup's shade, over both menus and the warning.
    #[serde(default = "default_z_shade")]
    pub z_shade: i32,
    /// 4: the popup's window when it is its own element.
    #[serde(default = "default_z_popup")]
    pub z_popup: i32,
    /// 3: a popup's own drop-downs and confirms.
    #[serde(default = "default_z_popup_controls")]
    pub z_popup_controls: i32,
    /// 2: urgent, an incoming call or an emergency alert.
    #[serde(default = "default_z_urgent")]
    pub z_urgent: i32,
    /// 1: tooltips, hints and toasts.
    #[serde(default = "default_z_tooltip")]
    pub z_tooltip: i32,
}

/// Animation style enum encoded as u8 in theme.ron for serde stability.
/// Used by both the nav separator and the active-button border.
pub mod anim {
    pub const OFF:       u8 = 0; // no animation, paint nothing or static border
    pub const SOLID:     u8 = 1; // single solid color (uses contextual color)
    pub const RGB_CYCLE: u8 = 2; // hue spectrum cycle (current default)
    pub const PULSE:     u8 = 3; // single-color brightness breathing
}

/// Attack indicator style encoded as u8.
pub mod attack {
    pub const NONE:        u8 = 0; // no override (channeling stays cyclic)
    pub const PULSE_RED:   u8 = 1; // current default — bright<->dark red 2 Hz
    pub const PULSE_YELLOW:u8 = 2; // softer warning vibe
    pub const FLASH_WHITE: u8 = 3; // rapid bright white blink
    pub const BORDER_ONLY: u8 = 4; // hold border at solid danger color, no pulse
}

impl Theme {
    /// The ink for words painted ON a filled colour (a danger or success button, a
    /// badge): white or black, whichever reads better on that fill by the WCAG contrast
    /// formula (the accessibility audit, docs/design/wcag-audit-2026-10-23.md). White on
    /// the dark theme's success green was 2.4:1 and on its danger red 4.1:1, under the
    /// 4.5:1 that words need. `scripts/tests/contrast.test.js` holds every filled control
    /// to this rule and every pair it makes to 4.5:1.
    pub fn ink_on(fill: Color32) -> Color32 {
        let l = Self::luminance(fill);
        let on_white = 1.05 / (l + 0.05);
        let on_black = (l + 0.05) / 0.05;
        if on_white >= on_black { Color32::WHITE } else { Color32::BLACK }
    }

    /// A token as an egui colour; a see-through token (the modal backdrop, the map's lines) is
    /// mixed by [`translucent`]. To the nearest of the 255 steps, as the website and the colour picker have
    /// it: cut short instead, the accent was drawn #ec8b23 and named #ed8c24 (2026-12-23).
    pub fn c32(c: &C) -> Color32 {
        let step = |part: f32| (part * 255.0).round() as u8;
        translucent(Color32::from_rgb(step(c.0), step(c.1), step(c.2)), step(c.3))
    }

    pub fn accent(&self) -> Color32 { Self::c32(&self.accent) }
    pub fn accent_hover(&self) -> Color32 { Self::c32(&self.accent_hover) }
    pub fn bg_primary(&self) -> Color32 { Self::c32(&self.bg_primary) }
    pub fn bg_secondary(&self) -> Color32 { Self::c32(&self.bg_secondary) }
    pub fn bg_card(&self) -> Color32 { Self::c32(&self.bg_card) }
    pub fn row_stripe(&self) -> Color32 { Self::c32(&self.row_stripe) }
    /// Raised-surface / hover token (#252530). Already used internally
    /// for `widgets.hovered.bg_fill`; exposed v0.254 so the universal
    /// secondary button can render as a raised surface (was invisible
    /// transparent-fill before).
    pub fn bg_tertiary(&self) -> Color32 { Self::c32(&self.bg_tertiary) }
    pub fn text_primary(&self) -> Color32 { Self::c32(&self.text_primary) }
    pub fn text_secondary(&self) -> Color32 { Self::c32(&self.text_secondary) }
    pub fn text_muted(&self) -> Color32 { Self::c32(&self.text_muted) }
    pub fn text_on_accent(&self) -> Color32 { Self::c32(&self.text_on_accent) }
    pub fn text_strong(&self) -> Color32 { Self::c32(&self.text_strong) }
    pub fn success(&self) -> Color32 { Self::c32(&self.success) }
    pub fn warning(&self) -> Color32 { Self::c32(&self.warning) }
    pub fn warning_bg(&self) -> Color32 { Self::c32(&self.warning_bg) }
    pub fn danger(&self) -> Color32 { Self::c32(&self.danger) }
    pub fn danger_bg(&self) -> Color32 { Self::c32(&self.danger_bg) }
    pub fn info(&self) -> Color32 { Self::c32(&self.info) }
    pub fn orbit_line(&self) -> Color32 { Self::c32(&self.orbit_line) }
    pub fn constellation_line(&self) -> Color32 { Self::c32(&self.constellation_line) }
    /// The charts' eight, in their order. A chart with more goes round again.
    pub fn chart_colors(&self) -> [Color32; 8] {
        [&self.chart_1, &self.chart_2, &self.chart_3, &self.chart_4, &self.chart_5, &self.chart_6, &self.chart_7, &self.chart_8].map(Self::c32)
    }
    pub fn map_space(&self) -> Color32 { Self::c32(&self.map_space) }
    pub fn map_orbit_planet(&self) -> Color32 { Self::c32(&self.map_orbit_planet) }
    pub fn map_orbit_moon(&self) -> Color32 { Self::c32(&self.map_orbit_moon) }
    pub fn map_orbit_minor(&self) -> Color32 { Self::c32(&self.map_orbit_minor) }
    pub fn map_label(&self) -> Color32 { Self::c32(&self.map_label) }
    pub fn map_label_minor(&self) -> Color32 { Self::c32(&self.map_label_minor) }
    pub fn map_label_halo(&self) -> Color32 { Self::c32(&self.map_label_halo) }
    pub fn map_belt(&self) -> Color32 { Self::c32(&self.map_belt) }
    pub fn map_belt_outer(&self) -> Color32 { Self::c32(&self.map_belt_outer) }
    pub fn map_reference(&self) -> Color32 { Self::c32(&self.map_reference) }
    pub fn map_home_free(&self) -> Color32 { Self::c32(&self.map_home_free) }
    pub fn map_home_taken(&self) -> Color32 { Self::c32(&self.map_home_taken) }
    pub fn map_home_yours(&self) -> Color32 { Self::c32(&self.map_home_yours) }
    pub fn map_home_park(&self) -> Color32 { Self::c32(&self.map_home_park) }
    pub fn map_home_shared(&self) -> Color32 { Self::c32(&self.map_home_shared) }
    pub fn map_home_street(&self) -> Color32 { Self::c32(&self.map_home_street) }
    pub fn map_home_cloud(&self) -> Color32 { Self::c32(&self.map_home_cloud) }
    pub fn map_home_cloud_2(&self) -> Color32 { Self::c32(&self.map_home_cloud_2) }
    pub fn map_road_done(&self) -> Color32 { Self::c32(&self.map_road_done) }
    pub fn map_road_now(&self) -> Color32 { Self::c32(&self.map_road_now) }
    pub fn map_road_next(&self) -> Color32 { Self::c32(&self.map_road_next) }
    pub fn map_road_later(&self) -> Color32 { Self::c32(&self.map_road_later) }
    pub fn map_room_fill(&self) -> Color32 { Self::c32(&self.map_room_fill) }
    pub fn map_room_edge(&self) -> Color32 { Self::c32(&self.map_room_edge) }
    pub fn emoji_outline(&self) -> Color32 { Self::c32(&self.emoji_outline) }
    /// The emoji outline as the text that shows emoji reads it (`Theme::apply_to_egui` hands it to
    /// every egui context).
    pub fn emoji_outline_tokens(&self) -> crate::gui::widgets::emoji::outline::Tokens {
        crate::gui::widgets::emoji::outline::Tokens::from_theme(self.emoji_outline, self.emoji_outline_width)
    }
    pub fn axis_x(&self) -> Color32 { Self::c32(&self.axis_x) }
    pub fn axis_y(&self) -> Color32 { Self::c32(&self.axis_y) }
    pub fn axis_z(&self) -> Color32 { Self::c32(&self.axis_z) }
    pub fn inspect_bounds(&self) -> Color32 { Self::c32(&self.inspect_bounds) }
    pub fn inspect_box(&self) -> Color32 { Self::c32(&self.inspect_box) }
    pub fn inspect_collision(&self) -> Color32 { Self::c32(&self.inspect_collision) }
    /// The lines, edges and borders of the UI: the `border` token, or the attack alert's colour
    /// while it is up (`alert_edges`, gui/attack_alert.rs).
    pub fn border(&self) -> Color32 { self.alert_edges.unwrap_or_else(|| Self::c32(&self.border)) }
    pub fn border_focus(&self) -> Color32 { Self::c32(&self.border_focus) }
    /// The see-through colour laid over a control under the pointer (`hover_over`).
    pub fn hover_fill(&self) -> Color32 { Self::c32(&self.hover_fill) }
    /// `base`, a control's own colour, with the hover fill laid over it: its colour under the pointer.
    pub fn hover_over(&self, base: Color32) -> Color32 { base.blend(self.hover_fill()) }
    /// The outline round a control under the pointer.
    pub fn hover_stroke(&self) -> Stroke { Stroke::new(self.hover_outline_width, Self::c32(&self.hover_outline)) }
    /// What a plain button is filled with (the universal Button's Secondary, and the small ones).
    pub fn button_face(&self) -> Color32 { Self::c32(&self.bg_tertiary).gamma_multiply(self.button_fill.clamp(0.0, 1.0)) }
    /// The hover outline on a coloured `ground`: [`Self::hover_stroke`] where its colour stands out
    /// from that ground at 3 to 1 or more (WCAG's minimum for a control's edge), else, at the same
    /// width, black or white, whichever stands out more ([`Self::ink_on`]). 2026-12-17: the white
    /// outline vanished on the four corners' light bands (the clock's pink, the WIP badge's yellow).
    pub fn hover_stroke_on(&self, ground: Color32) -> Stroke {
        let s = self.hover_stroke();
        if Self::contrast(s.color, ground) >= 3.0 { s } else { Stroke::new(s.width, Self::ink_on(ground)) }
    }
    /// The keyboard's ring on a coloured `ground`: the `border_focus` colour where it stands out there at
    /// 3 to 1 or more, else black or white (2026-12-22: the orange ring was 1.4 to 1 on the four
    /// corners' bright triangles).
    pub fn focus_stroke_on(&self, ground: Color32) -> Stroke {
        let c = self.border_focus();
        Stroke::new(2.0, if Self::contrast(c, ground) >= 3.0 { c } else { Self::ink_on(ground) })
    }
    /// WCAG's contrast ratio between two colours: 1 (the same) to 21 (black on white).
    pub fn contrast(a: Color32, b: Color32) -> f32 {
        let (x, y) = (Self::luminance(a), Self::luminance(b));
        (x.max(y) + 0.05) / (x.min(y) + 0.05)
    }
    /// A colour as the ink of a name (a section's, a group's): itself on a dark page; on a light one half of
    /// it with the words' own ink, so a yellow or an orange name still reads (web/shared/sections.css
    /// --section-ink is the same).
    pub fn as_ink(&self, c: Color32) -> Color32 {
        if self.is_light() { c.lerp_to_gamma(self.text_primary(), 0.5) } else { c }
    }
    /// Give the accent the shade that goes with it under the pointer, as the shipped accents have it: lighter on
    /// a dark page, darker on a light one (web/shared/theme-values.js accentShade is the same). The one the look comes with has its own, so choosing it is no change.
    pub fn shade_accent(&mut self) {
        let shipped = share::start(self.is_light());
        if shipped.accent() == self.accent() {
            (self.accent, self.accent_hover) = (shipped.accent, shipped.accent_hover);
            return;
        }
        let (r, g, b, a) = self.accent;
        let light = self.is_light();
        let shade = |v: f32| if light { v * 0.83 } else { v + (1.0 - v) * 0.2 };
        self.accent_hover = (shade(r), shade(g), shade(b), a);
    }
    /// A colour's relative luminance (WCAG 2.x), from its sRGB.
    pub(crate) fn luminance(c: Color32) -> f32 {
        fn linear(c: u8) -> f32 {
            let c = c as f32 / 255.0;
            if c <= 0.03928 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
        }
        0.2126 * linear(c.r()) + 0.7152 * linear(c.g()) + 0.0722 * linear(c.b())
    }

    // Nav tokens (v0.175.0). All formerly-hardcoded constants in
    // escape_menu.rs migrated to theme.ron so the Settings page color
    // editor can tune them.
    pub fn nav_reality(&self) -> Color32 { Self::c32(&self.nav_reality) }
    pub fn nav_sim(&self) -> Color32 { Self::c32(&self.nav_sim) }
    pub fn nav_tools(&self) -> Color32 { Self::c32(&self.nav_tools) }
    pub fn nav_settings(&self) -> Color32 { Self::c32(&self.nav_settings) }
    pub fn nav_dev(&self) -> Color32 { Self::c32(&self.nav_dev) }
    pub fn nav_legacy_red(&self) -> Color32 { Self::c32(&self.nav_legacy_red) }
    pub fn nav_legacy_green(&self) -> Color32 { Self::c32(&self.nav_legacy_green) }
    pub fn nav_legacy_blue(&self) -> Color32 { Self::c32(&self.nav_legacy_blue) }
    pub fn section_cyan_bg(&self) -> Color32 { Self::c32(&self.section_cyan_bg) }
    pub fn section_cyan(&self) -> Color32 { Self::c32(&self.section_cyan) }
    pub fn section_magenta_bg(&self) -> Color32 { Self::c32(&self.section_magenta_bg) }
    pub fn section_magenta(&self) -> Color32 { Self::c32(&self.section_magenta) }
    pub fn nav_cat_humanity(&self) -> Color32 { Self::c32(&self.nav_cat_humanity) }
    pub fn nav_cat_play(&self) -> Color32 { Self::c32(&self.nav_cat_play) }
    pub fn nav_cat_chat(&self) -> Color32 { Self::c32(&self.nav_cat_chat) }
    pub fn nav_cat_own_life(&self) -> Color32 { Self::c32(&self.nav_cat_own_life) }
    pub fn nav_cat_stuff(&self) -> Color32 { Self::c32(&self.nav_cat_stuff) }
    pub fn nav_cat_apps(&self) -> Color32 { Self::c32(&self.nav_cat_apps) }
    pub fn nav_cat_library(&self) -> Color32 { Self::c32(&self.nav_cat_library) }
    pub fn nav_cat_dev(&self) -> Color32 { Self::c32(&self.nav_cat_dev) }
    pub fn nav_cat_cheats(&self) -> Color32 { Self::c32(&self.nav_cat_cheats) }
    pub fn nav_cat_settings(&self) -> Color32 { Self::c32(&self.nav_cat_settings) }
    pub fn section_yellow_bg(&self) -> Color32 { Self::c32(&self.section_yellow_bg) }
    pub fn section_yellow(&self) -> Color32 { Self::c32(&self.section_yellow) }
    pub fn slider_track(&self) -> Color32 { Self::c32(&self.slider_track) }
    pub fn bg_panel(&self) -> Color32 { Self::c32(&self.bg_panel) }
    pub fn bg_sidebar(&self) -> Color32 { Self::c32(&self.bg_sidebar) }
    pub fn bg_sidebar_dark(&self) -> Color32 { Self::c32(&self.bg_sidebar_dark) }
    pub fn badge_padding(&self) -> Vec2 { Vec2::new(self.badge_padding_h, self.badge_padding_v) }
    pub fn dm_bg(&self) -> Color32 { Self::c32(&self.dm_bg) }
    pub fn dm_row_bg(&self) -> Color32 { Self::c32(&self.dm_row_bg) }
    pub fn dm_row_hover(&self) -> Color32 { Self::c32(&self.dm_row_hover) }
    pub fn group_bg(&self) -> Color32 { Self::c32(&self.group_bg) }
    pub fn group_row_bg(&self) -> Color32 { Self::c32(&self.group_row_bg) }
    pub fn group_row_hover(&self) -> Color32 { Self::c32(&self.group_row_hover) }
    pub fn server_bg(&self) -> Color32 { Self::c32(&self.server_bg) }
    pub fn server_row_bg(&self) -> Color32 { Self::c32(&self.server_row_bg) }
    pub fn server_row_hover(&self) -> Color32 { Self::c32(&self.server_row_hover) }
    pub fn list_row_bg(&self) -> Color32 { Self::c32(&self.list_row_bg) }
    pub fn list_row_alt_bg(&self) -> Color32 { Self::c32(&self.list_row_alt_bg) }

    // Chat lane identity accents (v0.851) — see field docs above.
    pub fn dm_accent(&self) -> Color32 { Self::c32(&self.dm_accent) }
    pub fn group_accent(&self) -> Color32 { Self::c32(&self.group_accent) }
    pub fn scratchpad_accent(&self) -> Color32 { Self::c32(&self.scratchpad_accent) }

    // Badge palette accessors. The badge_* tokens were previously only reachable
    // through `Theme::c32(&theme.badge_x)`; these give call sites the same shape
    // as every other token so a role badge never needs a literal.
    pub fn badge_owner(&self) -> Color32 { Self::c32(&self.badge_owner) }
    pub fn badge_admin(&self) -> Color32 { Self::c32(&self.badge_admin) }
    pub fn badge_mod(&self) -> Color32 { Self::c32(&self.badge_mod) }
    pub fn badge_verified(&self) -> Color32 { Self::c32(&self.badge_verified) }
    pub fn badge_donor(&self) -> Color32 { Self::c32(&self.badge_donor) }
    pub fn badge_live(&self) -> Color32 { Self::c32(&self.badge_live) }

    // Studio source-type palette (v0.670) — see field docs above.
    pub fn studio_source_camera(&self) -> Color32 { Self::c32(&self.studio_source_camera) }
    pub fn studio_source_screen(&self) -> Color32 { Self::c32(&self.studio_source_screen) }
    pub fn studio_source_microphone(&self) -> Color32 { Self::c32(&self.studio_source_microphone) }
    pub fn studio_source_chat(&self) -> Color32 { Self::c32(&self.studio_source_chat) }
    pub fn studio_source_image(&self) -> Color32 { Self::c32(&self.studio_source_image) }
    pub fn studio_source_text(&self) -> Color32 { Self::c32(&self.studio_source_text) }
    pub fn studio_source_timer(&self) -> Color32 { Self::c32(&self.studio_source_timer) }
    pub fn studio_source_border(&self) -> Color32 { Self::c32(&self.studio_source_border) }
    pub fn studio_source_label(&self) -> Color32 { Self::c32(&self.studio_source_label) }
    pub fn music_role_pad(&self) -> Color32 { Self::c32(&self.music_role_pad) }
    pub fn music_role_bass(&self) -> Color32 { Self::c32(&self.music_role_bass) }
    pub fn music_role_drone(&self) -> Color32 { Self::c32(&self.music_role_drone) }
    pub fn music_role_choir(&self) -> Color32 { Self::c32(&self.music_role_choir) }
    pub fn music_role_bells(&self) -> Color32 { Self::c32(&self.music_role_bells) }
    pub fn music_role_melody(&self) -> Color32 { Self::c32(&self.music_role_melody) }
    pub fn music_role_percussion(&self) -> Color32 { Self::c32(&self.music_role_percussion) }
    pub fn music_role_texture(&self) -> Color32 { Self::c32(&self.music_role_texture) }
    pub fn studio_afk(&self) -> Color32 { Self::c32(&self.studio_afk) }
    pub fn studio_meter_bg(&self) -> Color32 { Self::c32(&self.studio_meter_bg) }

    /// A phone's touch sizes (Android rung A1; docs/design/phone-tester-path.md): every control at
    /// least `touch_target` high AND wide (egui's least width for a checkbox, a radio button, a
    /// drag value or a collapsing header), a scroll bar wide enough to hold, and the controls egui
    /// does not raise (a small button, a text box, a one-word button) raised by widgets/touch.rs.
    /// [`Self::apply_to_egui`] sets them on a phone; the phone tests set them on their own context
    /// (gui/phone_path_tests.rs), without the process-wide phone switch.
    pub fn touch_style(&self, ctx: &Context) {
        let t = self.touch_target;
        ctx.global_style_mut(|style| {
            style.spacing.interact_size.y = style.spacing.interact_size.y.max(t);
            style.spacing.interact_size.x = style.spacing.interact_size.x.max(t);
            style.spacing.scroll.bar_width = style.spacing.scroll.bar_width.max(t * 0.25);
        });
        crate::gui::widgets::touch::set(ctx, Some(t));
    }

    /// Apply this theme to an egui Context (sets visuals, spacing).
    /// Colors are matched to the web theme.css for visual consistency.
    pub fn apply_to_egui(&self, ctx: &Context) {
        let mut visuals = if self.is_light() { Visuals::light() } else { Visuals::dark() };

        // Panel and window fills matched to website
        visuals.panel_fill = self.bg_primary();                        // #0a0a0c
        visuals.window_fill = self.bg_secondary();                    // #141418
        visuals.faint_bg_color = self.row_stripe();                   // #020202 (subtle odd-row stripe)
        visuals.extreme_bg_color = Self::c32(&self.bg_tertiary);     // #252530
        visuals.override_text_color = Some(self.text_primary());     // #e8e8ea
        visuals.text_options.spacing = ready::ReadyMade::sane(&self.text).spacing();

        // Noninteractive widgets (labels, separators)
        visuals.widgets.noninteractive.bg_fill = self.bg_secondary();  // #141418
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, self.text_primary()); // #e8e8ea

        // Inactive widgets (buttons at rest)
        visuals.widgets.inactive.bg_fill = self.bg_card();             // #1a1a22
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, self.text_secondary());
        // The OUTLINE egui draws around an unchecked radio circle / checkbox box
        // is bg_stroke, which defaulted to near-invisible on a dark panel
        // (operator: "the outline of the setting is also black or very dark
        // gray, hard to read"). A visible muted stroke makes every native
        // radio and checkbox legible at rest.
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, self.text_muted());

        // Hovered widgets: their resting colours with the hover fill over them and the hover
        // outline's colour round them (the hover tokens, 2026-12-17), never a background of their
        // own. The outline keeps the resting stroke's WIDTH: egui takes a state's stroke width out
        // of a button's margin, so a button that sets its own stroke (the universal Button,
        // compact_button) came out 2 points narrower under a 2-point stroke and a row moved as the
        // pointer crossed it (a screen video's volume bar took a press 2 points off). Our own
        // controls paint the full-width outline after layout (`hover_stroke`), which costs no room.
        visuals.widgets.hovered.bg_fill = self.hover_over(visuals.widgets.inactive.bg_fill);
        visuals.widgets.hovered.weak_bg_fill = self.hover_over(visuals.widgets.inactive.weak_bg_fill);
        visuals.widgets.hovered.bg_stroke = Stroke::new(visuals.widgets.inactive.bg_stroke.width, Self::c32(&self.hover_outline));
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, self.text_primary());

        // Active (pressed) widgets
        visuals.widgets.active.bg_fill = self.accent();                // #ED8C24
        // NOT text_on_accent: egui's `strong_text_color()` IS this stroke's
        // colour, so every uncoloured `.strong()` label in the app takes it.
        // With the near-black on-accent ink those labels vanished on the black
        // panels (2026-09-27 snapshot review: the Watch page's "Live now").
        // The only other thing it paints is a control's stroke while the mouse
        // is held on it (the check mark, the slider knob ring), which reads
        // fine in the strong ink on the accent fill.
        visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, self.text_strong());

        // Selection
        visuals.selection.bg_fill = self.accent();                     // #ED8C24
        visuals.selection.stroke = Stroke::new(1.0_f32, self.text_on_accent());

        // Window border
        visuals.window_stroke = Stroke::new(1.0_f32, self.border());      // #2a2a35

        // A control that is off
        visuals.disabled_alpha = self.off_solid.clamp(0.0, 1.0);

        ctx.set_visuals(visuals);

        let mut style = (*ctx.global_style()).clone();
        style.spacing.item_spacing = Vec2::new(self.spacing_sm, self.spacing_sm);
        style.spacing.button_padding = Vec2::new(self.button_padding_h, self.button_pad_y);
        // A control's least size (a checkbox's row, a slider, a combo box, an egui button): egui 0.31
        // to 0.36's 40 x 18, which every page was laid out and measured at. egui 0.37 made it 40 x 20
        // ("roomier buttons"), which grew the character picker's WHERE column 8 points past its room
        // at the operator's sofa size (showroom_tests.rs). Taking egui's taller rows is a look to
        // choose, not an upgrade's side effect. A phone raises it to a finger's size (touch_style).
        style.spacing.interact_size = Vec2::new(40.0, 18.0);
        // egui defaults `debug.show_unaligned` ON in debug builds, painting an orange
        // "Unaligned" marker over any Ui whose rect isn't pixel-aligned. That bleeds
        // into dev runs and the headless UI snapshots (release builds never show it),
        // so switch it off. The `Style.debug` field only exists under debug_assertions.
        #[cfg(debug_assertions)]
        {
            style.debug.show_unaligned = false;
        }
        ctx.set_global_style(style);
        // The text box of before egui 0.37 (its margin, no least height): widgets/text_box_style.rs.
        crate::gui::widgets::text_box_style::install(ctx);
        // The emoji outline (docs/design/emoji.md "The outline"): every picture this context draws
        // from now on carries it, and a changed outline draws the pictures again.
        crate::gui::widgets::emoji::outline::set_tokens(ctx, self.emoji_outline_tokens());
        // The icons' look the same way (widgets/icons/look.rs).
        crate::gui::widgets::icons::look::set(ctx, &self.icons, &self.icons_own);
        // The words' font, and what is drawn under them and round the boxes (drawing.rs).
        crate::gui::fonts::choose(ctx, &self.text.font, self.text.weight);
        drawing::set(ctx, self);
        // What lies behind the pages (ground.rs), and the edge of the words on the game's screen.
        ground::set(ctx, self);
        self.game.set(ctx);
        // A phone is worked with a finger (Android rung A1): `touch_style`. A desktop keeps its
        // slim controls.
        if humanity_core::platform::device::phone() {
            self.touch_style(ctx);
        }
    }
}

/// `c` (its red, green and blue read as unmultiplied sRGB) at an opacity of `alpha` of 255,
/// premultiplied in linear light. The app's see-through colours are made here (a black one comes
/// out the same either way): a nav category's wash, Settings' section wash, an alert's band, the modal backdrop, the map's faint
/// lines, the HUD's white marks. It is the mix egui's `Color32::from_rgba_unmultiplied` made up to
/// egui 0.31, which every one of those was tuned by eye against. egui 0.32 changed that function to
/// multiply in sRGB, which at the faint opacities the app uses draws a fraction of the colour (a nav
/// category's wash, 12 of 255, came out a fifth as strong, and the category buttons, their row and
/// Settings' section wash went nearly black: the egui 0.38 snapshots, 2026-12-07). Pictures
/// (`ColorImage`) keep egui's own mix, which is how a browser draws the same file. A later look pass
/// that retunes the opacities can move the app onto egui's mix (it is also the web mirror's: a
/// browser mixes `rgba()` in sRGB) and delete this.
pub fn translucent(c: Color32, alpha: u8) -> Color32 {
    match alpha {
        0 => Color32::TRANSPARENT,
        255 => Color32::from_rgb(c.r(), c.g(), c.b()),
        a => {
            let k = f32::from(a) / 255.0;
            let mix = |v: u8| egui::ecolor::gamma_u8_from_linear_f32(egui::ecolor::linear_f32_from_gamma_u8(v) * k);
            Color32::from_rgba_premultiplied(mix(c.r()), mix(c.g()), mix(c.b()), a)
        }
    }
}

/// What [`translucent`] was given, read back from the colour it made: red, green and blue as
/// unmultiplied sRGB, and the opacity. An opaque or clear colour comes back as it is.
pub fn unmultiplied(c: Color32) -> [u8; 4] {
    let a = c.a();
    if a == 0 || a == 255 {
        return c.to_array();
    }
    let k = f32::from(a) / 255.0;
    let unmix = |v: u8| egui::ecolor::gamma_u8_from_linear_f32((egui::ecolor::linear_f32_from_gamma_u8(v) / k).min(1.0));
    [unmix(c.r()), unmix(c.g()), unmix(c.b()), a]
}

// Serde default functions for widget variables (backward-compatible RON loading)
fn default_row_gap() -> f32 { 2.0 }
fn default_section_gap() -> f32 { 4.0 }
fn default_item_padding() -> f32 { 4.0 }
fn default_panel_margin() -> f32 { 8.0 }
fn default_icon_size() -> f32 { 32.0 }
fn default_icon_small() -> f32 { 16.0 }
fn default_avatar_size() -> f32 { 32.0 }
fn default_avatar_gap() -> f32 { 8.0 }
fn default_pill_radius() -> f32 { 9.0 }
fn default_row_height() -> f32 { 18.0 }
fn default_row_accent_width() -> f32 { 3.0 }
fn default_header_height() -> f32 { 36.0 }
fn default_status_dot_size() -> f32 { 8.0 }
fn default_name_size() -> f32 { 14.0 }
fn default_body_size() -> f32 { 14.0 }
fn default_small_size() -> f32 { 11.0 }
fn default_heading_size() -> f32 { 18.0 }
fn default_title_size() -> f32 { 24.0 }
fn default_border_radius_widget() -> f32 { 0.0 }
fn default_settings_label_width() -> f32 { 200.0 }
fn default_column_width() -> f32 { 860.0 }
fn default_slider_track_color() -> C { (0.2, 0.2, 0.25, 1.0) }
fn default_slider_track_height() -> f32 { 4.0 }
fn default_slider_thumb_radius() -> f32 { 7.0 }
fn default_checkbox_size() -> f32 { 18.0 }
fn default_stat_name_width() -> f32 { 86.0 }
fn default_stat_value_width() -> f32 { 82.0 }
fn default_status_bar_width() -> f32 { 200.0 }
fn default_status_bar_height() -> f32 { 5.0 }
fn default_compact_button_height() -> f32 { 18.0 }
fn default_cell_narrow_width() -> f32 { 60.0 }
fn default_cell_short_width() -> f32 { 90.0 }
fn default_cell_name_width() -> f32 { 150.0 }
fn default_button_pad_y() -> f32 { 3.0 }
fn default_touch_target() -> f32 { 44.0 }
fn default_bg_panel() -> C { (0.078, 0.078, 0.098, 1.0) }      // rgb(20, 20, 25)
fn default_row_stripe() -> C { (0.0157, 0.0157, 0.0157, 1.0) } // #040404
fn default_text_strong() -> C { (1.0, 1.0, 1.0, 1.0) } // #ffffff, one step above text_primary
fn default_warning_bg() -> C { (0.20, 0.13, 0.0, 1.0) } // #332100, dark amber under the unfinished-software strip
fn default_danger_bg() -> C { (0.30, 0.04, 0.04, 1.0) } // #4D0A0A, dark red under danger text
fn default_orbit_line() -> C { (0.0078, 0.0118, 0.0196, 1.0) } // #020305 near-black
fn default_constellation_line() -> C { (0.133, 0.267, 0.267, 1.0) } // #224444 teal
fn default_map_space() -> C { (0.012, 0.012, 0.024, 1.0) } // near-black with a little blue
fn default_map_orbit_planet() -> C { (0.42, 0.58, 0.86, 0.85) } // steel blue
fn default_map_orbit_moon() -> C { (0.56, 0.60, 0.70, 0.70) } // grey-blue
fn default_map_orbit_minor() -> C { (0.70, 0.58, 0.42, 0.70) } // muted amber
fn default_map_label() -> C { (0.88, 0.89, 0.93, 1.0) }
fn default_map_label_minor() -> C { (0.64, 0.66, 0.72, 1.0) }
fn default_map_label_halo() -> C { (0.0, 0.0, 0.0, 0.80) }
fn default_map_belt() -> C { (0.82, 0.74, 0.62, 0.7) } // rock dust
fn default_map_belt_outer() -> C { (0.62, 0.74, 0.88, 0.7) } // ice dust
fn default_map_reference() -> C { (0.35, 0.62, 0.95, 0.85) }
fn default_map_home_free() -> C { (0.75, 0.89, 1.0, 1.0) }
fn default_map_home_taken() -> C { (1.0, 0.70, 0.28, 1.0) }
fn default_map_home_yours() -> C { (1.0, 0.42, 0.86, 1.0) }
fn default_map_home_park() -> C { (0.29, 0.80, 0.48, 1.0) }
fn default_map_home_shared() -> C { (1.0, 0.50, 0.38, 1.0) }
fn default_map_home_street() -> C { (0.93, 0.74, 0.40, 1.0) }
fn default_map_home_cloud() -> C { (0.34, 0.30, 0.68, 1.0) }
fn default_map_home_cloud_2() -> C { (0.62, 0.27, 0.62, 1.0) }
fn default_map_road_done() -> C { (0.20, 0.84, 0.48, 1.0) }
fn default_map_road_now() -> C { (1.0, 0.67, 0.27, 1.0) }
fn default_map_road_next() -> C { (0.35, 0.71, 1.0, 1.0) }
fn default_map_road_later() -> C { (0.71, 0.55, 1.0, 1.0) }
fn default_map_orbit_width() -> f32 { 1.2 }
fn default_map_label_size() -> f32 { 12.5 }
fn default_map_room_fill() -> C { (0.55, 0.58, 0.64, 1.0) } // a neutral grey-blue floor
fn default_map_room_edge() -> C { (0.80, 0.84, 0.92, 0.75) } // a pale line round a room
fn default_map_room_fill_alpha() -> f32 { 0.32 }
fn default_chart_1() -> C { (0.2000, 0.5490, 0.9294, 1.0) } // #338ced
fn default_chart_2() -> C { (0.9059, 0.4000, 0.1412, 1.0) } // #e76624
fn default_chart_3() -> C { (0.0000, 0.6588, 0.5333, 1.0) } // #00a888
fn default_chart_4() -> C { (0.8235, 0.5569, 0.0196, 1.0) } // #d28e05
fn default_chart_5() -> C { (0.8863, 0.3020, 0.5451, 1.0) } // #e24d8b
fn default_chart_6() -> C { (0.0392, 0.6745, 0.1373, 1.0) } // #0aac23
fn default_chart_7() -> C { (0.5961, 0.5294, 0.9373, 1.0) } // #9887ef
fn default_chart_8() -> C { (0.9216, 0.3843, 0.3882, 1.0) } // #eb6263
fn default_emoji_outline() -> C { (0.92, 0.92, 0.95, 0.55) } // a faint near-white edge round each emoji
fn default_emoji_outline_width() -> f32 { 1.0 }
fn default_person_strength() -> f32 { 0.35 }
fn default_person_light() -> f32 { 0.72 }
fn default_axis_x() -> C { (0.90, 0.30, 0.26, 1.0) } // an x axis: red
fn default_axis_y() -> C { (0.40, 0.82, 0.32, 1.0) } // a y axis (up): green
fn default_axis_z() -> C { (0.32, 0.56, 0.96, 1.0) } // a z axis (front): blue
fn default_inspect_bounds() -> C { (0.86, 0.86, 0.92, 0.8) } // the box round a model's visible parts
fn default_inspect_box() -> C { (0.96, 0.74, 0.12, 1.0) } // the catalog box a model is fitted to
fn default_inspect_collision() -> C { (0.22, 0.86, 0.86, 0.85) } // collision shapes drawn as lines
fn default_bg_sidebar() -> C { (0.086, 0.086, 0.110, 1.0) }    // rgb(22, 22, 28)
fn default_bg_sidebar_dark() -> C { (0.118, 0.118, 0.141, 1.0) } // rgb(30, 30, 36)
fn default_badge_padding() -> f32 { 6.0 }
fn default_badge_padding_v() -> f32 { 2.0 }
fn default_badge_radius() -> f32 { 3.0 }
fn default_dm_bg() -> C { (0.176, 0.059, 0.059, 1.0) }
fn default_dm_row_bg() -> C { (0.216, 0.078, 0.078, 1.0) }
fn default_dm_row_hover() -> C { (0.275, 0.098, 0.098, 1.0) }
fn default_group_bg() -> C { (0.059, 0.176, 0.059, 1.0) }
fn default_group_row_bg() -> C { (0.078, 0.216, 0.078, 1.0) }
fn default_group_row_hover() -> C { (0.098, 0.275, 0.098, 1.0) }
fn default_server_bg() -> C { (0.059, 0.059, 0.176, 1.0) }
fn default_server_row_bg() -> C { (0.078, 0.078, 0.216, 1.0) }
fn default_server_row_hover() -> C { (0.098, 0.098, 0.275, 1.0) }
fn default_list_row_bg() -> C { (0.039, 0.125, 0.196, 1.0) } // #0a2032
fn default_list_row_alt_bg() -> C { (0.067, 0.208, 0.322, 1.0) } // #113552
// Chat lane identity accents (v0.851). Same RGB values the pre-migration
// literals in pages/chat.rs used, so existing themes look identical.
fn default_dm_accent() -> C { (0.863, 0.471, 0.471, 1.0) }         // #DC7878 — DM lane red
fn default_group_accent() -> C { (0.471, 0.863, 0.471, 1.0) }      // #78DC78 — Groups lane green
fn default_scratchpad_accent() -> C { (0.627, 0.549, 0.784, 1.0) } // #A08CC8 — scratchpad purple
fn default_max_messages() -> usize { 200 }

// Studio source-type palette defaults (v0.670). Same RGB values as the
// pre-migration hardcoded literals in pages/studio.rs so existing themes
// look identical post-migration.
fn default_studio_source_camera()     -> C { (0.18039216, 0.52549020, 0.75686275, 1.0) } // #2E86C1 — blue
fn default_studio_source_screen()     -> C { (0.55686275, 0.26666667, 0.67843137, 1.0) } // #8E44AD — purple
fn default_studio_source_microphone() -> C { (0.90588235, 0.29803922, 0.23529412, 1.0) } // #E74C3C — red
fn default_studio_source_chat()       -> C { (0.18039216, 0.80000000, 0.44313725, 1.0) } // #2ECC71 — green
fn default_studio_source_image()      -> C { (0.94509804, 0.76862745, 0.05882353, 1.0) } // #F1C40F — yellow
fn default_studio_source_text()       -> C { (0.92549020, 0.94117647, 0.94509804, 1.0) } // #ECF0F1 — near-white
fn default_studio_source_timer()      -> C { (0.90196078, 0.49411765, 0.13333334, 1.0) } // #E67E22 — orange
fn default_studio_source_border()     -> C { (1.0, 1.0, 1.0, 1.0) }                      // white
fn default_studio_source_label()      -> C { (1.0, 1.0, 1.0, 1.0) }                      // white
fn default_music_role_pad()           -> C { (0.45, 0.62, 0.90, 1.0) }                   // soft blue
fn default_music_role_bass()          -> C { (0.58, 0.45, 0.88, 1.0) }                   // violet
fn default_music_role_drone()         -> C { (0.40, 0.68, 0.66, 1.0) }                   // teal
fn default_music_role_choir()         -> C { (0.90, 0.56, 0.72, 1.0) }                   // rose
fn default_music_role_bells()         -> C { (0.95, 0.80, 0.36, 1.0) }                   // gold
fn default_music_role_melody()        -> C { (0.98, 0.58, 0.30, 1.0) }                   // orange
fn default_music_role_percussion()    -> C { (0.70, 0.70, 0.74, 1.0) }                   // grey
fn default_music_role_texture()       -> C { (0.52, 0.72, 0.46, 1.0) }                   // green
fn default_studio_afk()               -> C { (0.60784314, 0.34901961, 0.71372549, 1.0) } // #9B59B6 — purple
fn default_studio_meter_bg()          -> C { (0.11764706, 0.11764706, 0.15686275, 1.0) } // #1E1E28 — dark trough

// Nav category colors (v0.175.0). Matches the original constants from
// escape_menu.rs so existing themes look identical post-migration.
fn default_nav_reality()  -> C { (0.906, 0.298, 0.235, 1.0) } // #E74C3C — red
fn default_nav_sim()      -> C { (0.424, 0.361, 0.906, 1.0) } // #6C5CE7 — purple
fn default_nav_tools()    -> C { (0.204, 0.596, 0.859, 1.0) } // #3498DB — blue
fn default_nav_settings() -> C { (0.498, 0.549, 0.553, 1.0) } // #7F8C8D — gray
fn default_nav_dev()      -> C { (0.953, 0.612, 0.071, 1.0) } // #F39C12 — amber
fn default_nav_legacy_red()   -> C { (0.906, 0.298, 0.235, 1.0) } // #E74C3C
fn default_nav_legacy_green() -> C { (0.180, 0.800, 0.443, 1.0) } // #2ECC71
fn default_nav_legacy_blue()  -> C { (0.204, 0.596, 0.859, 1.0) } // #3498DB
fn default_section_cyan_bg()    -> C { (0.047, 0.165, 0.176, 1.0) }
fn default_section_cyan()       -> C { (0.102, 0.761, 0.831, 1.0) } // #1AC2D4
fn default_section_magenta_bg() -> C { (0.176, 0.059, 0.165, 1.0) }
fn default_section_magenta()    -> C { (0.839, 0.255, 0.776, 1.0) } // #D641C6
fn default_section_yellow_bg()  -> C { (0.176, 0.157, 0.039, 1.0) }
fn default_section_yellow()     -> C { (0.945, 0.769, 0.059, 1.0) } // #F1C40F
// The top menu's categories (navigation rung 2): the design's colours, section 3.
fn default_nav_cat_humanity() -> C { default_nav_reality() }
fn default_nav_cat_play()     -> C { default_nav_sim() }
fn default_nav_cat_chat()     -> C { default_section_cyan() }
fn default_nav_cat_own_life() -> C { default_nav_legacy_green() }
// Stuff (2026-12-10, docs/design/stuff.md): cardboard, a box of your things, unlike every other category.
fn default_nav_cat_stuff()    -> C { (0.784, 0.584, 0.369, 1.0) } // #C8955E
fn default_nav_cat_apps()     -> C { default_nav_tools() }
fn default_nav_cat_library()  -> C { default_section_magenta() }
fn default_nav_cat_dev()      -> C { default_nav_dev() }
// Cheats (2026-12-11, docs/design/cheats.md): lime, the rules bent, unlike Dev's amber beside it.
fn default_nav_cat_cheats()   -> C { (0.639, 0.902, 0.208, 1.0) } // #A3E635
fn default_nav_cat_settings() -> C { default_nav_settings() }
// The four corners (13.8, 13.11, 13.12): red, grey, green, blue, the operator's choice of
// 2026-12-14, each holding white words at 4.5 to 1 or more; Tol's schemes at
// https://sronpersonalpages.nl/~pault/ (the red from his high-contrast one, the rest his bright).
fn default_realm_life()    -> C { (0.733, 0.333, 0.400, 1.0) } // #BB5566
fn default_realm_system()  -> C { (0.463, 0.463, 0.463, 1.0) } // #767676
fn default_realm_play()    -> C { (0.133, 0.533, 0.200, 1.0) } // #228833
fn default_realm_society() -> C { (0.267, 0.467, 0.667, 1.0) } // #4477AA
// Each one's brighter shade (Tol's lighter partner of it; a light grey for System) and its deeper one,
// half as bright (13.26).
fn default_realm_life_bright()    -> C { (1.000, 0.667, 0.733, 1.0) } // #FFAABB, Tol's light pink
fn default_realm_system_bright()  -> C { (0.733, 0.733, 0.733, 1.0) } // #BBBBBB
fn default_realm_play_bright()    -> C { (0.733, 0.800, 0.200, 1.0) } // #BBCC33, Tol's light pear
fn default_realm_society_bright() -> C { (0.400, 0.800, 0.933, 1.0) } // #66CCEE, Tol's bright cyan
fn default_realm_life_deep()      -> C { (0.367, 0.167, 0.200, 1.0) } // #5E2B33
fn default_realm_system_deep()    -> C { (0.231, 0.231, 0.231, 1.0) } // #3B3B3B
fn default_realm_play_deep()      -> C { (0.067, 0.267, 0.100, 1.0) } // #11441A
fn default_realm_society_deep()   -> C { (0.133, 0.233, 0.333, 1.0) } // #223B55
fn default_realm_ink()     -> C { (1.000, 1.000, 1.000, 1.0) } // white, on every realm colour
fn default_hover_fill()    -> C { (1.000, 1.000, 1.000, 0.08) } // a see-through white over the control
fn default_hover_outline() -> C { (1.000, 1.000, 1.000, 1.0) } // white, round it
fn default_hover_outline_width() -> f32 { 2.0 }
fn default_hover_glow_color() -> C { (0.929, 0.549, 0.141, 1.0) } // the accent, none until it has a width
fn default_pressed_fill()  -> C { (0.000, 0.000, 0.000, 0.5) } // a see-through black over the control
fn default_off_solid() -> f32 { 0.5 }
fn default_button_fill() -> f32 { 1.0 }
fn default_realm_area_alpha() -> f32 { 0.18 }
fn default_realm_area_depth() -> f32 { 0.12 }
fn default_realm_corner_size() -> f32 { 96.0 }
fn default_nav_separator_height() -> f32 { 3.0 }
fn default_nav_active_border_width() -> f32 { 2.0 }
fn default_nav_hover_border_width() -> f32 { 2.0 }
// The two rows' sizes (navigation rung 2, section 7 of docs/design/navigation.md).
fn default_nav_primary_height() -> f32 { 48.0 }
fn default_nav_primary_button_height() -> f32 { 36.0 }
fn default_nav_icon_size() -> f32 { 18.0 }
fn default_nav_secondary_height() -> f32 { 40.0 }
fn default_nav_secondary_button_height() -> f32 { 30.0 }
fn default_nav_secondary_font_size() -> f32 { 14.5 }
// Animation defaults (v0.177.0).
fn default_animations_enabled() -> bool { true }
fn default_nav_separator_anim() -> u8 { 2 }   // RGB_CYCLE
fn default_active_border_anim() -> u8 { 2 }   // RGB_CYCLE
fn default_attack_anim() -> u8 { 1 }          // PULSE_RED
fn default_anim_speed() -> f32 { 1.0 }
fn default_attack_glow_alpha() -> f32 { 0.55 }
fn default_attack_glow_depth() -> f32 { 0.14 }
fn default_nav_dev_visible() -> bool { true } // ON during dev period; flip at v1.0
fn default_cheats_enabled() -> bool { true } // ON during dev; turn off for demos / servers
// The layer scale (navigation rung 3): his number, then what it is.
fn default_z_page() -> i32 { 0 }
fn default_z_page_float() -> i32 { 100 }
fn default_z_footer() -> i32 { 200 }
fn default_z_warning() -> i32 { 210 }
fn default_z_menu_2() -> i32 { 300 }
fn default_z_menu_2_drop() -> i32 { 310 }
fn default_z_menu_1() -> i32 { 400 }
fn default_z_menu_1_drop() -> i32 { 410 }
fn default_z_shade() -> i32 { 1000 }
fn default_z_popup() -> i32 { 1010 }
fn default_z_popup_controls() -> i32 { 1020 }
fn default_z_urgent() -> i32 { 2000 }
fn default_z_tooltip() -> i32 { 3000 }

/// The theme as shipped in code: every token's default (a test compares against it).
pub(crate) fn default_theme() -> Theme {
    Theme {
        bg_primary: (0.039, 0.039, 0.047, 1.0),       // #0a0a0c
        bg_secondary: (0.078, 0.078, 0.094, 1.0),     // #141418
        bg_tertiary: (0.145, 0.145, 0.188, 1.0),      // #252530
        bg_card: (0.102, 0.102, 0.133, 1.0),           // #1a1a22
        row_stripe: (0.0157, 0.0157, 0.0157, 1.0),     // #040404
        bg_modal: (0.0, 0.0, 0.0, 0.7),
        accent: (0.929, 0.549, 0.141, 1.0),            // #ED8C24
        accent_hover: (1.0, 0.65, 0.24, 1.0),
        text_primary: (0.910, 0.910, 0.918, 1.0),     // #e8e8ea
        // v0.195.0: brighter secondary + muted for accessibility (see
        // matching values in `apply_dark_defaults`).
        text_secondary: (0.706, 0.706, 0.745, 1.0),   // #b4b4be
        text_muted: (0.580, 0.580, 0.624, 1.0),       // #94949f
        text_on_accent: (0.05, 0.05, 0.05, 1.0),
        text_strong: default_text_strong(),
        success: (0.2, 0.75, 0.3, 1.0),
        warning: (0.95, 0.75, 0.1, 1.0),
        warning_bg: default_warning_bg(),
        danger: (0.9, 0.25, 0.2, 1.0),
        danger_bg: default_danger_bg(),
        info: (0.2, 0.5, 0.9, 1.0),
        orbit_line: default_orbit_line(),
        constellation_line: default_constellation_line(),
        map_space: default_map_space(),
        map_orbit_planet: default_map_orbit_planet(),
        map_orbit_moon: default_map_orbit_moon(),
        map_orbit_minor: default_map_orbit_minor(),
        map_label: default_map_label(),
        map_label_minor: default_map_label_minor(),
        map_label_halo: default_map_label_halo(),
        map_belt: default_map_belt(),
        map_belt_outer: default_map_belt_outer(),
        map_reference: default_map_reference(),
        map_home_free: default_map_home_free(),
        map_home_taken: default_map_home_taken(),
        map_home_yours: default_map_home_yours(),
        map_home_park: default_map_home_park(),
        map_home_shared: default_map_home_shared(),
        map_home_street: default_map_home_street(),
        map_home_cloud: default_map_home_cloud(),
        map_home_cloud_2: default_map_home_cloud_2(),
        map_road_done: default_map_road_done(),
        map_road_now: default_map_road_now(),
        map_road_next: default_map_road_next(),
        map_road_later: default_map_road_later(),
        map_orbit_width: default_map_orbit_width(),
        map_label_size: default_map_label_size(),
        map_room_fill: default_map_room_fill(),
        map_room_edge: default_map_room_edge(),
        map_room_fill_alpha: default_map_room_fill_alpha(),
        chart_1: default_chart_1(),
        chart_2: default_chart_2(),
        chart_3: default_chart_3(),
        chart_4: default_chart_4(),
        chart_5: default_chart_5(),
        chart_6: default_chart_6(),
        chart_7: default_chart_7(),
        chart_8: default_chart_8(),
        emoji_outline: default_emoji_outline(),
        emoji_outline_width: default_emoji_outline_width(),
        person_strength: default_person_strength(),
        person_light: default_person_light(),
        icons: Default::default(),
        icons_own: Default::default(),
        text: Default::default(),
        lines: Default::default(),
        game: Default::default(),
        ground: Default::default(),
        axis_x: default_axis_x(),
        axis_y: default_axis_y(),
        axis_z: default_axis_z(),
        inspect_bounds: default_inspect_bounds(),
        inspect_box: default_inspect_box(),
        inspect_collision: default_inspect_collision(),
        border: (0.165, 0.165, 0.208, 1.0),            // #2a2a35
        border_focus: (0.929, 0.549, 0.141, 1.0),      // #ED8C24
        hover_fill: default_hover_fill(),
        hover_outline: default_hover_outline(),
        hover_glow_color: default_hover_glow_color(),
        pressed_fill: default_pressed_fill(),
        badge_owner: (0.43, 0.353, 0.9, 1.0),
        badge_admin: (0.9, 0.5, 0.13, 1.0),
        badge_mod: (0.15, 0.68, 0.38, 1.0),
        badge_verified: (0.2, 0.58, 0.85, 1.0),
        badge_donor: (0.61, 0.35, 0.71, 1.0),
        badge_live: (0.9, 0.3, 0.24, 1.0),
        font_size_small: 12.0,
        font_size_body: 14.0,
        font_size_heading: 20.0,
        font_size_title: 28.0,
        spacing_xs: 4.0,
        spacing_sm: 8.0,
        spacing_md: 16.0,
        spacing_lg: 24.0,
        spacing_xl: 32.0,
        border_radius: 6.0,
        border_radius_lg: 12.0,
        button_height: 36.0,
        button_padding_h: 8.0,
        button_pad_y: 3.0,
        touch_target: 44.0,
        input_height: 36.0,
        sidebar_width: 280.0,
        card_padding: 16.0,
        modal_width: 480.0,
        column_width: default_column_width(),
        // Widget variables
        row_gap: 2.0,
        section_gap: 4.0,
        item_padding: 4.0,
        panel_margin: 8.0,
        icon_size: 32.0,
        icon_small: 16.0,
        avatar_size: 32.0,
        avatar_gap: 8.0,
        pill_radius: 9.0,
        row_height: 18.0,
        row_accent_width: default_row_accent_width(),
        header_height: 36.0,
        status_dot_size: 8.0,
        name_size: 14.0,
        body_size: 14.0,
        small_size: 11.0,
        heading_size: 18.0,
        title_size: 24.0,
        border_radius_widget: 0.0,
        settings_label_width: 200.0,
        slider_track: (0.2, 0.2, 0.25, 1.0),
        slider_track_height: 4.0,
        slider_thumb_radius: 7.0,
        checkbox_size: 18.0,
        stat_name_width: 86.0,
        stat_value_width: 82.0,
        status_bar_width: 200.0,
        status_bar_height: 5.0,
        compact_button_height: 18.0,
        cell_narrow_width: 60.0,
        cell_short_width: 90.0,
        cell_name_width: 150.0,
        // Panel backgrounds
        bg_panel: default_bg_panel(),
        bg_sidebar: default_bg_sidebar(),
        bg_sidebar_dark: default_bg_sidebar_dark(),
        // Badge styling
        badge_padding_h: default_badge_padding(),
        badge_padding_v: default_badge_padding_v(),
        badge_radius: default_badge_radius(),
        // Chat section tint colors
        dm_bg: default_dm_bg(),
        dm_row_bg: default_dm_row_bg(),
        dm_row_hover: default_dm_row_hover(),
        group_bg: default_group_bg(),
        group_row_bg: default_group_row_bg(),
        group_row_hover: default_group_row_hover(),
        server_bg: default_server_bg(),
        server_row_bg: default_server_row_bg(),
        server_row_hover: default_server_row_hover(),
        list_row_bg: default_list_row_bg(),
        list_row_alt_bg: default_list_row_alt_bg(),
        // Chat lane identity accents (v0.851)
        dm_accent: default_dm_accent(),
        group_accent: default_group_accent(),
        scratchpad_accent: default_scratchpad_accent(),
        // Studio source-type palette (v0.670)
        studio_source_camera: default_studio_source_camera(),
        studio_source_screen: default_studio_source_screen(),
        studio_source_microphone: default_studio_source_microphone(),
        studio_source_chat: default_studio_source_chat(),
        studio_source_image: default_studio_source_image(),
        studio_source_text: default_studio_source_text(),
        studio_source_timer: default_studio_source_timer(),
        studio_source_border: default_studio_source_border(),
        studio_source_label: default_studio_source_label(),
        music_role_pad: default_music_role_pad(),
        music_role_bass: default_music_role_bass(),
        music_role_drone: default_music_role_drone(),
        music_role_choir: default_music_role_choir(),
        music_role_bells: default_music_role_bells(),
        music_role_melody: default_music_role_melody(),
        music_role_percussion: default_music_role_percussion(),
        music_role_texture: default_music_role_texture(),
        studio_afk: default_studio_afk(),
        studio_meter_bg: default_studio_meter_bg(),
        max_messages: default_max_messages(),
        // Nav tokens (v0.175.0) — see default_nav_* helpers above.
        nav_reality: default_nav_reality(),
        nav_sim: default_nav_sim(),
        nav_tools: default_nav_tools(),
        nav_settings: default_nav_settings(),
        nav_dev: default_nav_dev(),
        nav_legacy_red: default_nav_legacy_red(),
        nav_legacy_green: default_nav_legacy_green(),
        nav_legacy_blue: default_nav_legacy_blue(),
        section_cyan_bg: default_section_cyan_bg(),
        section_cyan: default_section_cyan(),
        section_magenta_bg: default_section_magenta_bg(),
        section_magenta: default_section_magenta(),
        section_yellow_bg: default_section_yellow_bg(),
        section_yellow: default_section_yellow(),
        nav_cat_humanity: default_nav_cat_humanity(),
        nav_cat_play: default_nav_cat_play(),
        nav_cat_chat: default_nav_cat_chat(),
        nav_cat_own_life: default_nav_cat_own_life(),
        nav_cat_stuff: default_nav_cat_stuff(),
        nav_cat_apps: default_nav_cat_apps(),
        nav_cat_library: default_nav_cat_library(),
        nav_cat_dev: default_nav_cat_dev(),
        nav_cat_cheats: default_nav_cat_cheats(),
        nav_cat_settings: default_nav_cat_settings(),
        realm_life: default_realm_life(),
        realm_system: default_realm_system(),
        realm_play: default_realm_play(),
        realm_society: default_realm_society(),
        realm_life_bright: default_realm_life_bright(),
        realm_life_deep: default_realm_life_deep(),
        realm_system_bright: default_realm_system_bright(),
        realm_system_deep: default_realm_system_deep(),
        realm_play_bright: default_realm_play_bright(),
        realm_play_deep: default_realm_play_deep(),
        realm_society_bright: default_realm_society_bright(),
        realm_society_deep: default_realm_society_deep(),
        realm_ink: default_realm_ink(),
        realm_area_alpha: default_realm_area_alpha(),
        realm_area_depth: default_realm_area_depth(),
        realm_corner_size: default_realm_corner_size(),
        nav_separator_height: default_nav_separator_height(),
        nav_active_border_width: default_nav_active_border_width(),
        nav_hover_border_width: default_nav_hover_border_width(),
        hover_outline_width: default_hover_outline_width(),
        hover_glow: 0.0,
        off_solid: default_off_solid(),
        button_fill: default_button_fill(),
        nav_primary_height: default_nav_primary_height(),
        nav_primary_button_height: default_nav_primary_button_height(),
        nav_icon_size: default_nav_icon_size(),
        nav_secondary_height: default_nav_secondary_height(),
        nav_secondary_button_height: default_nav_secondary_button_height(),
        nav_secondary_font_size: default_nav_secondary_font_size(),
        animations_enabled: default_animations_enabled(),
        nav_separator_animation: default_nav_separator_anim(),
        nav_separator_animation_speed: default_anim_speed(),
        nav_active_border_animation: default_active_border_anim(),
        attack_indicator_style: default_attack_anim(),
        attack_indicator_speed: default_anim_speed(),
        attack_glow_alpha: default_attack_glow_alpha(),
        attack_glow_depth: default_attack_glow_depth(),
        alert_edges: None,
        nav_dev_visible: default_nav_dev_visible(),
        cheats_enabled: default_cheats_enabled(),
        z_page: default_z_page(),
        z_page_float: default_z_page_float(),
        z_footer: default_z_footer(),
        z_warning: default_z_warning(),
        z_menu_2: default_z_menu_2(),
        z_menu_2_drop: default_z_menu_2_drop(),
        z_menu_1: default_z_menu_1(),
        z_menu_1_drop: default_z_menu_1_drop(),
        z_shade: default_z_shade(),
        z_popup: default_z_popup(),
        z_popup_controls: default_z_popup_controls(),
        z_urgent: default_z_urgent(),
        z_tooltip: default_z_tooltip(),
    }
}

#[cfg(test)]
mod translucent_tests {
    use super::{translucent, unmultiplied};
    use egui::Color32;

    /// The mix every see-through colour was tuned against (egui 0.31's): sRGB 200 at 12 of 255
    /// adds 46, where egui 0.32's sRGB multiply adds 9 (`200 * 12 / 255`), the fade the egui 0.38
    /// snapshots caught on the nav rows.
    #[test]
    fn a_faint_wash_keeps_egui_0_31s_strength() {
        let grey = Color32::from_rgb(200, 200, 200); // theme-exempt: a fixed test colour
        assert_eq!(translucent(grey, 12), Color32::from_rgba_premultiplied(46, 46, 46, 12)); // theme-exempt: the expected mix
        assert_eq!(Color32::from_rgba_unmultiplied(200, 200, 200, 12).r(), 9, "egui's own mix changed again: recheck the doc of `translucent`"); // theme-exempt: egui's mix, for comparison
        assert_eq!(translucent(grey, 0), Color32::TRANSPARENT);
        assert_eq!(translucent(grey, 255), grey);
    }

    /// `unmultiplied` reads back what `translucent` was given, which the map's `faded` relies on:
    /// to a code from 90 of 255 up (the map's tokens are 178 and over); a fainter colour keeps
    /// fewer distinct values (3 codes off at 40, 10 at 12), as egui 0.31's own inverse did.
    #[test]
    fn unmultiplied_reads_back_the_colour() {
        for a in [90u8, 140, 178, 200, 254] {
            for v in [0u8, 17, 99, 158, 209, 255] {
                let c = Color32::from_rgb(v, 255 - v, v / 2); // theme-exempt: fixed test colours
                let back = unmultiplied(translucent(c, a));
                for (got, want) in back[..3].iter().zip([c.r(), c.g(), c.b()]) {
                    assert!(got.abs_diff(want) <= 1, "alpha {a}: {back:?} from {c:?}");
                }
                assert_eq!(back[3], a);
            }
        }
    }
}
