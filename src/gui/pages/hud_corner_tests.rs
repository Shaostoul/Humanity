// Child of hud.rs (#[path]): the HUD's bottom-left corner, where the room card and the in-game
// chat feed live (BUG-236, 2026-11-03).

use super::*;
use crate::gui::screen_surface::find_text_in_shapes;

/// The great room's card as the world builds it (`RoomTypes::room_bounds`): its name, purpose
/// and in-room actions read from data/rooms.ron (the living room, with the screens den's
/// workstation in it since 2026-11-13), around an eye at the origin.
fn great_room() -> humanity_ship::room_types::RoomBounds {
    let types = humanity_ship::room_types::RoomTypeRegistry::load(std::path::Path::new(concat!(env!("HUMANITY_REPO_ROOT"), "/data")));
    humanity_ship::room_types::RoomBounds {
        id: "room-common".into(),
        room_type: "livingroom".into(),
        min: Vec3::splat(-3.0),
        max: Vec3::splat(3.0),
        display_name: types.name("livingroom"),
        purpose: types.purpose("livingroom"),
        actions: types.action_labels("livingroom"),
        action_pages: Vec::new(),
        access: String::new(),
        fill: None,
    }
}

/// A player standing in the great room, the chat feed showing `messages` of #general.
fn in_the_great_room(messages: usize) -> GuiState {
    let mut gs = GuiState::default();
    gs.world.room_bounds = vec![great_room()];
    let channel = gs.chat.chat_active_channel.clone();
    for i in 0..messages {
        gs.chat.chat_messages.push(crate::gui::ChatMessage {
            channel: channel.clone(),
            sender_name: "Ben".into(),
            content: format!("message {i}: are you coming to the garden at noon?"),
            ..Default::default()
        });
    }
    gs
}

/// What one headless frame (no GPU) of the HUD on a screen of `size` points paints in the
/// bottom-left corner: the room card (its three lines, joined) and the chat feed's block (its
/// dark backing), each None when not drawn. The size of everything is the app's zoom (BUG-225,
/// gui/font_size.rs), so 200% on a 2560x1440 screen is this HUD on 1280x720 points.
fn corner(gs: &GuiState, size: Vec2) -> (Option<Rect>, Option<Rect>) {
    let ctx = crate::gui::headless::context();
    crate::gui::fonts::install_font_fallbacks(&ctx);
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    // The settled HUD: egui fades a new Area in over `animation_time`, which would tint the
    // backing's colour on these first frames (the snapshot harness does the same).
    ctx.all_styles_mut(|s| s.animation_time = 0.0);
    let mut out = None;
    for _ in 0..2 {
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)), ..Default::default() };
        out = Some(ctx.run_pass(input, |ctx| draw(ctx, &theme, gs, 0.0, Mat4::IDENTITY, Vec3::ZERO)));
    }
    let shapes = out.expect("a frame").shapes;
    let room = great_room();
    let mut card: Option<Rect> = None;
    for line in [room.display_name.clone(), room.purpose.clone(), room.actions[0].clone()] {
        if let Some(found) = find_text_in_shapes(&shapes, &line) {
            card = Some(card.map_or(found.rect, |c| c.union(found.rect)));
        }
    }
    let mut feed: Option<Rect> = None;
    fn backing(shape: &egui::Shape, fill: egui::Color32, feed: &mut Option<Rect>) {
        match shape {
            egui::Shape::Vec(v) => v.iter().for_each(|s| backing(s, fill, feed)),
            egui::Shape::Rect(r) if r.fill == fill => *feed = Some(r.rect),
            _ => {}
        }
    }
    shapes.iter().for_each(|cs| backing(&cs.shape, look::feed_ground(&theme.game), &mut feed));
    (card, feed)
}

/// THE ROOM CARD STANDS ON THE CHAT FEED (BUG-236, 2026-11-03). Both lived in the bottom-left
/// corner at fixed offsets from the screen's bottom, so the room's name, its purpose and its
/// "Here: ..." line were painted across the feed's status line and messages, at every size of everything
/// (both are measured in points). One bottom-left stack now: the feed is laid out first and
/// reports its block (`chat_feed_rect`), and the card stands on it, a gap above (`room_card_base`).
/// Checked on the operator's screen at 100% and 200% (2560x1440 and 1280x720 points) and in
/// 1920x1080 and 1280x720 windows at 200% (960x540 and 640x360 points), with an empty feed (its
/// one hint line), one, seven and twenty messages (the feed shows seven), the feed switched off
/// (the card goes down to the corner), and the chat panel open (the card is not drawn: the panel
/// covers the corner and the player is typing, not walking).
///
/// Seen red 2026-11-03 against the old layout (the feed's backing found by its colour, which the
/// old code painted the same): "100% (2560x1440), 0 messages: the room card [[14.8 1370.8] -
/// [472.0 1424.8]] crosses the chat feed's block [[8.0 1384.0] - [434.0 1430.0]]".
#[test]
fn the_room_card_and_the_chat_feed_never_overlap() {
    for (what, size) in [
        ("100% (2560x1440)", Vec2::new(2560.0, 1440.0)),
        ("200% (1280x720)", Vec2::new(1280.0, 720.0)),
        ("a 1920x1080 window at 200% (960x540)", Vec2::new(960.0, 540.0)),
        ("a 1280x720 window at 200% (640x360)", Vec2::new(640.0, 360.0)),
    ] {
        let screen = Rect::from_min_size(Pos2::ZERO, size);
        for messages in [0, 1, 7, 20] {
            let gs = in_the_great_room(messages);
            let (card, feed) = corner(&gs, size);
            let card = card.unwrap_or_else(|| panic!("{what}, {messages} messages: the room card is drawn"));
            let feed = feed.unwrap_or_else(|| panic!("{what}, {messages} messages: the chat feed is drawn"));
            assert!(
                !card.intersects(feed),
                "{what}, {messages} messages: the room card {card:?} crosses the chat feed's block {feed:?}"
            );
            assert!(card.max.y <= feed.min.y, "{what}, {messages} messages: the card stands above the feed");
            assert!(screen.contains_rect(card) && screen.contains_rect(feed), "{what}, {messages} messages: both on screen");
        }
        // The feed switched off (the in-world panel's Options tab): the card goes down to the corner.
        let mut off = in_the_great_room(3);
        off.shell.hud_chat_feed_visible = false;
        let (card, feed) = corner(&off, size);
        let card = card.expect("the card without the feed");
        assert!(feed.is_none(), "{what}: no feed is drawn when it is switched off");
        assert!(card.max.y > size.y - 40.0, "{what}: with no feed the card sits in the corner, at {card:?}");
        // The chat panel open (Enter): no feed, and no card behind the panel.
        let mut typing = in_the_great_room(3);
        typing.chat.chat_input_active = true;
        assert_eq!(corner(&typing, size), (None, None), "{what}: the chat panel open draws neither");
    }
}

/// NO WORDS OVER OTHER WORDS IN A SMALL WINDOW (BUG-NEW-18, 2027-01-01). With a quest, the home's power
/// and battery, the chat feed full and nine things on the hotbar: the quest's lines and the needs keep
/// off the lines at the top right, and the chat feed keeps off the hotbar, from a phone's width up to a
/// large screen. The feed and the hotbar crossed in any window under 1,300 points, so at the size
/// "150%" of a full-size screen too.
///
/// Seen red 2027-01-01 on the HUD before: "[412.0 915.0]: the words at the left [[14.8 82.8] - [260.1
/// 98.8]] cross those at the right [[183.3 73.8] - [394.8 88.8]]"; and for the hotbar "[412.0 915.0]: the
/// slot [[-8.0 855.0] - [36.0 899.0]] is inside the window".
#[test]
fn the_worlds_words_keep_off_each_other_in_a_small_window() {
    let (made, used, kwh) = (1234.0_f32, 987.0_f32, 12.3_f32);
    for size in [
        Vec2::new(412.0, 915.0),
        Vec2::new(640.0, 720.0),
        Vec2::new(799.0, 600.0),
        Vec2::new(800.0, 600.0),
        Vec2::new(1280.0, 720.0),
        Vec2::new(2560.0, 1440.0),
    ] {
        let mut gs = in_the_great_room(7);
        gs.world.vitals = crate::gui::GuiVitals {
            satiation: 90.0,
            satiation_max: 100.0,
            hydration: 12.0,
            hydration_max: 100.0,
            energy: 90.0,
            energy_max: 100.0,
            ..Default::default()
        };
        gs.world.power_generation = made;
        gs.world.power_consumption = used;
        gs.world.power_balance = made - used;
        gs.world.power_battery_capacity_wh = 20_000.0;
        gs.world.power_battery_wh = kwh * 1000.0;
        gs.world.power_autonomy_hours = 9.5;
        gs.player.quests = vec![crate::gui::GuiQuest {
            name: "First Steps in the Garden Beside Your Home".into(),
            step_index: 1,
            step_total: 4,
            step_desc: "Plant a seed in the garden and water it before the evening comes".into(),
            ..Default::default()
        }];
        gs.acting.abilities = (0..9)
            .map(|i| crate::gui::GuiAbility { id: format!("a{i}"), name: format!("First Aid {i}"), castable_now: true, ..Default::default() })
            .collect();
        let ctx = crate::gui::headless::context();
        crate::gui::fonts::install_font_fallbacks(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        ctx.all_styles_mut(|s| s.animation_time = 0.0);
        let mut out = None;
        for _ in 0..2 {
            let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)), ..Default::default() };
            out = Some(ctx.run_pass(input, |ctx| draw(ctx, &theme, &gs, 0.0, Mat4::IDENTITY, Vec3::ZERO)));
        }
        let shapes = out.expect("a frame").shapes;
        let words = |start: &str| find_text_in_shapes(&shapes, start).unwrap_or_else(|| panic!("{size:?}: {start:?} is drawn")).rect;
        let left = [words("First Steps in the Garden"), words(t("hud.vital.water"))];
        let right = [words(&format!("Power: gen {made:.0}W")), words(&format!("Battery: {:.0}%", kwh * 1000.0 / 200.0))];
        for l in &left {
            for r in &right {
                assert!(!l.intersects(*r), "{size:?}: the words at the left {l:?} cross those at the right {r:?}");
            }
        }
        // The hotbar's nine slots and the feed's block, by their grounds.
        let mut slots: Vec<Rect> = Vec::new();
        fn rects(shape: &egui::Shape, f: &mut impl FnMut(&egui::epaint::RectShape)) {
            match shape {
                egui::Shape::Vec(v) => v.iter().for_each(|s| rects(s, f)),
                egui::Shape::Rect(r) => f(r),
                _ => {}
            }
        }
        let (slot, feed_fill) = (Theme::c32(&theme.game.bar_ground), look::feed_ground(&theme.game));
        let mut feed = None;
        for cs in &shapes {
            rects(&cs.shape, &mut |r| {
                if r.fill == slot && (r.rect.width() - hotbar_slot(size.x, 9)).abs() < 0.5 {
                    slots.push(r.rect);
                }
                if r.fill == feed_fill {
                    feed = Some(r.rect);
                }
            });
        }
        assert_eq!(slots.len(), 9, "{size:?}: nine slots");
        let feed = feed.expect("the chat feed's block");
        assert!(feed.left() >= 0.0 && feed.right() <= size.x, "{size:?}: the feed {feed:?} is inside the window");
        for s in &slots {
            assert!(s.left() >= 0.0 && s.right() <= size.x, "{size:?}: the slot {s:?} is inside the window");
            assert!(!feed.intersects(*s), "{size:?}: the chat feed {feed:?} crosses a slot {s:?}");
        }
    }
}

/// Every piece of text one settled frame of the HUD paints on a screen of `size` points, the eye turned by
/// `yaw`, each with its whole rect: `find_text_in_shapes` cuts a rect at the window's edge, so words that
/// run out of the window would look as if they ended there.
fn painted_words(gs: &GuiState, size: Vec2, yaw: f32) -> Vec<(String, Rect)> {
    let ctx = crate::gui::headless::context();
    crate::gui::fonts::install_font_fallbacks(&ctx);
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    ctx.all_styles_mut(|s| s.animation_time = 0.0);
    let mut out = None;
    for _ in 0..2 {
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)), ..Default::default() };
        out = Some(ctx.run_pass(input, |ctx| draw(ctx, &theme, gs, yaw, Mat4::IDENTITY, Vec3::ZERO)));
    }
    fn walk(shape: &egui::Shape, all: &mut Vec<(String, Rect)>) {
        match shape {
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, all)),
            egui::Shape::Text(t) => all.push((t.galley.text().to_string(), t.galley.rect.translate(t.pos.to_vec2()))),
            _ => {}
        }
    }
    let mut all = Vec::new();
    out.expect("a frame").shapes.iter().for_each(|cs| walk(&cs.shape, &mut all));
    all
}

/// THE COMPASS KEEPS OFF THE OTHER WORDS AT THE TOP (BUG-NEW-22, 2027-01-01). Aboard the ship, whichever way
/// the eye turns, "STERN" is written clear of the health bar, the clock, the power, the quest and the line
/// on how movement works, from a phone's width up.
///
/// Seen red 2027-01-01 on the HUD before: "[360.0 800.0], -1.5: the compass [[63.2 23.0] - [105.8 36.0]] lies
/// over the health bar".
#[test]
fn the_compass_keeps_off_the_other_words_at_the_top() {
    for size in [Vec2::new(360.0, 800.0), Vec2::new(412.0, 915.0), Vec2::new(699.0, 600.0), Vec2::new(700.0, 600.0), Vec2::new(900.0, 700.0), Vec2::new(2560.0, 1440.0)] {
        for fast in [1.0_f32, 4.0] {
            for off in [-1.5_f32, -0.8, 0.0, 0.8, 1.5] {
                let mut gs = in_the_great_room(3);
                gs.world.compass = humanity_ship::station::Compass::Ship;
                gs.world.player_health = 100.0;
                gs.world.player_health_max = 100.0;
                gs.world.power_generation = 1234.0;
                gs.world.power_battery_capacity_wh = 20_000.0;
                gs.world.power_battery_wh = 9_000.0;
                gs.world_dev.cheat_fly_speed_mult = fast;
                gs.player.quests = vec![crate::gui::GuiQuest {
                    name: "First Steps".into(),
                    step_index: 1,
                    step_total: 4,
                    step_desc: "Check your vitals: press I, see Avatar > Status".into(),
                    ..Default::default()
                }];
                let all = painted_words(&gs, size, std::f32::consts::FRAC_PI_2 - off);
                let stern = t("hud.compass.stern");
                // The letters themselves, without the empty strip a line of text has over and under them.
                let mark = all.iter().filter(|w| w.0 == stern).last().unwrap_or_else(|| panic!("{size:?}, {off}: the compass is drawn")).1.shrink2(Vec2::new(0.0, 3.0));
                let health = Rect::from_min_size(Pos2::new(16.0, 16.0), Vec2::new((size.x * 0.4).min(200.0), 16.0));
                assert!(!mark.intersects(health), "{size:?}, {off}: the compass {mark:?} lies over the health bar");
                assert!(mark.left() >= 0.0 && mark.right() <= size.x, "{size:?}, {off}: the compass {mark:?} is inside the window");
                for (words, rect) in all.iter().filter(|w| w.0 != stern && !w.0.trim().is_empty()) {
                    assert!(!mark.intersects(*rect), "{size:?}, {off}, {fast}x: the compass {mark:?} crosses {words:?} at {rect:?}");
                }
            }
        }
    }
}

/// THE ROOM'S LINES STAY INSIDE A NARROW WINDOW, one under the other, and off the hotbar (BUG-NEW-22,
/// 2027-01-01): with the chat feed, without it, and with nine things on the hotbar.
///
/// Seen red 2027-01-01 on the HUD before: "[360.0 800.0], feed true: the room's line [[16.0 617.0] - [438.8
/// 632.0]] runs out of the window".
#[test]
fn the_room_card_stays_inside_a_narrow_window() {
    let room = great_room();
    for size in [Vec2::new(360.0, 800.0), Vec2::new(412.0, 915.0), Vec2::new(900.0, 700.0), Vec2::new(2560.0, 1440.0)] {
        for feed in [true, false] {
            let mut gs = in_the_great_room(3);
            gs.shell.hud_chat_feed_visible = feed;
            gs.acting.abilities = (0..9)
                .map(|i| crate::gui::GuiAbility { id: format!("a{i}"), name: format!("First Aid {i}"), castable_now: true, ..Default::default() })
                .collect();
            let all = painted_words(&gs, size, 0.0);
            // The last of each: the words themselves, on top of their edge.
            let line = |is: &str| all.iter().filter(|w| w.0 == is).last().unwrap_or_else(|| panic!("{size:?}: {is:?} is drawn")).1;
            let here = humanity_core::i18n::tf("hud.room_here", &[("actions", &room.actions.join("  /  "))]);
            let lines = [line(&room.display_name), line(&room.purpose), line(&here)];
            for l in &lines {
                assert!(l.left() >= 0.0 && l.right() <= size.x, "{size:?}, feed {feed}: the room's line {l:?} runs out of the window");
            }
            assert!(lines[0].bottom() <= lines[1].top() + 2.0 && lines[1].bottom() <= lines[2].top() + 2.0, "{size:?}, feed {feed}: one under the other: {lines:?}");
            let screen = Rect::from_min_size(Pos2::ZERO, size);
            let slots = hotbar_slot(size.x, 9) * 9.0 + HOTBAR_GAP * 8.0;
            let hotbar = Rect::from_min_max(Pos2::new((size.x - slots) / 2.0, hotbar_top(screen)), Pos2::new((size.x + slots) / 2.0, size.y));
            for l in &lines {
                assert!(!l.intersects(hotbar), "{size:?}, feed {feed}: the room's line {l:?} crosses the hotbar {hotbar:?}");
            }
        }
    }
}
