// Child of profile_links.rs (#[path]): the Social links editor, the sites file the desktop ships,
// and someone's links on their profile card (2026-11-29, BUG-436).

use super::*;

/// EVERY SITE THE FILE NAMES HAS A PICTURE ON THE DESKTOP, and the file the exe carries reads: an
/// icon name with no painter would draw the plain link picture for a site the file says it knows.
///
/// Seen red 2026-11-29 with the "music" arm taken out of `widgets::icons::social`: "SoundCloud's
/// icon \"music\" has no picture on the desktop" failed.
#[test]
fn every_site_has_a_picture_and_the_built_in_copy_reads() {
    let file = load(&humanity_core::storage::data_dir());
    let sites = &file.sites;
    assert!(sites.len() >= 20, "the shipped file reads: {} sites", sites.len());
    for s in sites {
        assert!(widgets::icons::social(&s.icon).is_some(), "{}'s icon {:?} has no picture on the desktop", s.name, s.icon);
    }
    assert!(widgets::icons::social("link").is_some(), "the plain link picture");
    let built_in = profile_links::parse_sites(humanity_core::embedded_data::SOCIAL_SITES_JSON).expect("the exe's own copy reads");
    assert_eq!(built_in, file, "the exe's copy is the file");
}

/// The shipped sites file and the logos' folder in the repo.
fn shipped() -> (SitesFile, std::path::PathBuf) {
    let root = std::path::Path::new(env!("HUMANITY_REPO_ROOT"));
    let text = std::fs::read_to_string(root.join("data").join(FILE)).expect("the sites file is there");
    (profile_links::parse_sites(&text).expect("it reads"), root.join("assets").join(widgets::logo_tile::BRANDS_DIR))
}

/// The box the drawn pixels of a picture fill (alpha above half), as (width, height) in pixels.
fn drawn_box(image: &egui::ColorImage) -> (usize, usize) {
    let [w, h] = image.resolution();
    let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
    for y in 0..h {
        for x in 0..w {
            if image.pixels()[y * w + x].a() >= 128 {
                (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1));
            }
        }
    }
    (x1.saturating_sub(x0), y1.saturating_sub(y0))
}

/// EVERY LOGO IS DRAWN THE SAME SIZE, IN ITS BRAND'S COLOUR, AND NO SMALLER THAN ITS BRAND ALLOWS
/// (2026-11-29, the operator: "Let's make sure they're all the same size pixel wise."). Each logo the
/// sites file names is drawn from its file at the tile's mark size, as the desktop draws it on a
/// screen of one pixel a point: the picture is that size square, the logo itself reaches the box's
/// edge on its longer side (none drawn smaller inside its box than another), its drawn width and
/// height reach the brand's own minimum (Instagram 29 by 29, YouTube 20 high, Spotify 21, Facebook
/// 16 wide), and its solid pixels are the colour the file names. A logo whose brand asks for more
/// than the tile draws (SoundCloud, 48) is never drawn: its link gets the neutral icon. And every
/// file in the folder is a logo some site names, every logo has its file.
///
/// Seen red 2026-11-30 with `filled` also widening each logo's viewBox to "-6 -6 36 36" (so one
/// logo is drawn smaller inside its box than another): "Twitch's logo fills its box on its longer
/// side: 18 by 19 in 30" failed. Run with --nocapture, it prints each logo's drawn size.
#[test]
fn every_logo_is_drawn_the_same_size_in_its_colour_and_no_smaller_than_its_brand_allows() {
    let (file, dir) = shipped();
    let px = file.logo_tile.glyph_px;
    let mut drawn = 0;
    for s in &file.sites {
        let Some(logo) = &s.logo else { continue };
        let url = format!("https://{}{}x", s.hosts[0], logo.paths.first().map_or("/", String::as_str));
        if logo.min_w.max(logo.min_h) > px {
            assert!(matches!(profile_links::mark(&url, Some(s), &file.logo_tile), Mark::Icon { .. }), "{}'s logo is not drawn below its minimum", s.name);
            continue;
        }
        assert!(matches!(profile_links::mark(&url, Some(s), &file.logo_tile), Mark::Logo(_)), "{}'s logo marks {url}", s.name);
        let image = widgets::logo_tile::draw_logo(&dir, &logo.slug, &logo.color, px).unwrap_or_else(|e| panic!("no file for the logo {}: {e}", logo.slug));
        assert_eq!(image.resolution(), [px as usize, px as usize], "{}'s picture is the mark's size", s.name);
        let (w, h) = drawn_box(&image);
        eprintln!("{}: drawn {w} by {h} pixels in its {px}-pixel box (its brand's minimum {} by {})", s.name, logo.min_w, logo.min_h);
        assert!(w.max(h) + 1 >= px as usize, "{}'s logo fills its box on its longer side: {w} by {h} in {px}", s.name);
        assert!(w >= logo.min_w as usize && h >= logo.min_h as usize, "{}'s logo is {w} by {h} pixels, under its {} by {}", s.name, logo.min_w, logo.min_h);
        let solid = image.pixels().iter().find(|p| p.a() == 255).unwrap_or_else(|| panic!("{} has solid pixels", s.name));
        let want = profile_links::rgb(&logo.color);
        assert_eq!([solid.r(), solid.g(), solid.b()], want, "{} is drawn {:?}, not {}", s.name, [solid.r(), solid.g(), solid.b()], logo.color);
        drawn += 1;
    }
    assert!(drawn >= 15, "the logos were drawn: {drawn}");
    let named: std::collections::BTreeSet<String> = file.sites.iter().filter_map(|s| s.logo.as_ref().map(|l| l.slug.clone())).collect();
    let files: std::collections::BTreeSet<String> = std::fs::read_dir(&dir)
        .expect("the logos' folder is there")
        .filter_map(|e| e.ok()?.file_name().into_string().ok()?.strip_suffix(".svg").map(str::to_string))
        .collect();
    assert_eq!(named, files, "every file is a logo a site names, and every logo has its file");
}

/// EVERY MARK ON A ROW, LOGO OR NEUTRAL ICON, TAKES THE SAME TILE: drawn by `widgets::logo_tile::show`
/// in a frame, each site's tile is `tile_px` points square with its mark `glyph_px` square in the
/// middle, the same padding on every side, whether it is a logo or a neutral icon.
///
/// Seen red 2026-11-30 with `show` allocating the mark's size instead of the tile's: "Twitch's tile
/// is 30 by 30, not 36" failed.
#[test]
fn every_mark_takes_the_same_tile() {
    let (file, _) = shipped();
    let ctx = crate::gui::headless::context();
    let theme = crate::gui::theme::load_theme();
    let mut sizes = Vec::new();
    let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 4000.0))), ..Default::default() };
    let _ = ctx.run_pass(input, |ctx| {
        ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| {
            for s in &file.sites {
                let url = format!("https://{}/ann", s.hosts[0]);
                let m = marked(&url, &file);
                let r = widgets::logo_tile::show(ui, &theme, &file.logo_tile, &m.mark, &s.name, egui::Sense::hover());
                sizes.push((s.name.clone(), r.rect, widgets::logo_tile::glyph_rect(r.rect, &file.logo_tile)));
            }
        }));
    });
    let (tile, glyph) = (file.logo_tile.tile_px as f32, file.logo_tile.glyph_px as f32);
    assert_eq!(sizes.len(), file.sites.len());
    for (name, rect, g) in sizes {
        assert_eq!((rect.width(), rect.height()), (tile, tile), "{name}'s tile is {} by {}, not {tile}", rect.width(), rect.height());
        assert_eq!((g.width(), g.height()), (glyph, glyph), "{name}'s mark is {glyph} square");
        let pad = file.logo_tile.padding() as f32;
        assert_eq!([g.left() - rect.left(), rect.right() - g.right(), g.top() - rect.top(), rect.bottom() - g.bottom()], [pad; 4], "{name}'s mark has the same padding on every side");
    }
}

/// EVERY REASON A LINK HAS NO LOGO IS IN WORDS: each `logo_withheld` and `paths_why` key the sites
/// file names, and the too-small words, are in data/i18n/en.json, and the desktop says them in
/// words (never the key) on the link's row; SoundCloud's names its own minimum.
///
/// Seen red 2026-11-30 with `marked` handing back the key instead of its words: "TikTok's reason in
/// words" failed (left Some("profile_links.logo_withheld_tiktok")).
#[test]
fn every_reason_for_no_logo_is_in_words() {
    let (file, _) = shipped();
    let mut keys: Vec<&str> = file.sites.iter().filter_map(|s| s.logo_withheld.as_deref()).collect();
    keys.extend(file.sites.iter().filter_map(|s| s.logo.as_ref()?.paths_why.as_deref()));
    keys.push(profile_links::LOGO_TOO_SMALL);
    assert!(keys.len() >= 5, "the reasons: {keys:?}");
    for k in keys {
        assert!(humanity_core::i18n::has(k), "en.json has the words for {k}");
    }
    let m = marked("https://soundcloud.com/ann", &file);
    let why = m.why.expect("SoundCloud says why it has no logo");
    assert!(why.contains("SoundCloud") && why.contains("48") && !why.contains("{{"), "SoundCloud's reason names it and its minimum: {why}");
    let m = marked("https://www.tiktok.com/@ann", &file);
    assert_eq!(m.why.as_deref(), Some(t("profile_links.logo_withheld_tiktok")), "TikTok's reason in words");
}

/// THE ADD ROW: a name on its own with a site makes that site's link, a new link starts friends
/// only and not marked I stream here (the person ticks it, as on the website), the same link twice
/// is refused, and a refusal is said in words (never a code).
///
/// Seen red 2026-11-29 with new links added public (`friends_only: false` in `add`): "a new link
/// starts friends only" failed.
#[test]
fn the_add_row_makes_links_and_says_why_not() {
    let sites = load(&humanity_core::storage::data_dir()).sites;
    let mut e = LinksEditor { add_site: "twitch".into(), add_text: "@ann".into(), ..Default::default() };
    assert!(e.add(&sites));
    assert_eq!(e.links, vec![EditLink { url: "https://www.twitch.tv/ann".into(), friends_only: true, stream: false }], "a new link starts friends only");
    assert!(e.add_text.is_empty(), "the box empties");

    e.add_site = String::new();
    e.add_text = "https://WWW.twitch.tv/ann".into();
    assert!(!e.add(&sites), "the same link twice");
    assert_eq!(e.add_problem.as_deref(), Some(t("profile_links.already")));

    e.add_text = "ann".into();
    assert!(!e.add(&sites));
    assert_eq!(e.add_problem.as_deref(), Some(t("profile_links.why_link_needs_whole")), "no site, no whole link");

    e.add_text = "example.org/me".into();
    assert!(e.add(&sites));
    assert_eq!((e.links[1].url.as_str(), e.links[1].stream), ("https://example.org/me", false), "a plain link, not a stream");
}

/// ONE MORE LINK THAN A SET HOLDS IS NOT ADDED, AND SAYS WHY (2026-11-29, the critic's review): the
/// list never holds what no save can carry. Seven links of 249 bytes fit the 2,048 bytes a set
/// holds; the eighth is refused in words, and what was typed stays in the box.
///
/// Seen red 2026-11-29 with the size check taken out of `add`: the eighth add answered true
/// (`assert!(!e.add(&[]))` failed).
#[test]
fn a_link_past_what_a_set_holds_is_not_added() {
    let mut e = LinksEditor::default();
    let long = |i: usize| format!("https://e{i}.example/{}", "x".repeat(230));
    for i in 0..7 {
        e.add_text = long(i);
        assert!(e.add(&[]), "link {i} fits");
    }
    e.add_text = long(7);
    assert!(!e.add(&[]));
    assert_eq!(e.links.len(), 7, "the eighth long link is not added");
    assert_eq!(e.add_problem.as_deref(), Some(refusal_words("links_too_long").as_str()));
    assert_eq!(e.add_text, long(7), "what was typed stays in the box");
}

/// "I'M LIVE" GOES WITH THE STREAM: in the public set beside a public stream link, in the friends
/// set when every stream link is kept for friends, and nowhere without a stream link; `take` gives
/// the list and the time back.
#[test]
fn i_am_live_goes_with_the_stream_link() {
    let mut e = LinksEditor::default();
    e.links = vec![
        EditLink { url: "https://www.twitch.tv/ann".into(), friends_only: true, stream: true },
        EditLink { url: "https://example.org".into(), friends_only: false, stream: false },
    ];
    e.live = Some(1_764_400_000_000);
    let (public, friends) = e.texts();
    assert_eq!(public, r#"{"links":[{"url":"https://example.org"}]}"#);
    assert_eq!(friends, r#"{"links":[{"url":"https://www.twitch.tv/ann","stream":true}],"live":1764400000000}"#, "with the friends-only stream");
    let mut back = LinksEditor::default();
    back.take(&public, &friends);
    assert_eq!(back.live, e.live);
    assert_eq!(back.links.len(), 2);
    e.links[0].stream = false;
    assert!(!e.texts().0.contains("live") && !e.texts().1.contains("live"), "no stream link: nothing to be live on");
}

/// SOMEONE'S CARD TAKES THE ANSWER FOR THEIR NAME ONLY, and the public copy of a later save (sent
/// to everyone, with no friends' links) keeps the friends' links this app was given; an answer
/// addressed to this app replaces them.
///
/// Seen red 2026-11-29 with `take_viewed` reading a missing `socials_for_friends` as none: "the
/// public copy of her save keeps what friends see" failed (left 0 links, right 1).
#[test]
fn the_card_takes_their_links_and_keeps_the_friends_set_on_a_public_copy() {
    let mut gs = GuiState::default();
    gs.chat.chat_user_modal_open = true;
    gs.chat.chat_user_modal_key = "ann_key".into();
    gs.chat.chat_user_modal_name = "Ann".into();
    let answer = serde_json::json!({
        "type": "profile_data", "name": "ann", "target": "me",
        "socials": r#"{"links":[{"url":"https://www.twitch.tv/ann","stream":true}],"live":1764400000000}"#,
        "socials_for_friends": r#"{"links":[{"url":"https://www.facebook.com/ann"}]}"#,
    });
    take_viewed(&mut gs, &serde_json::json!({ "type": "profile_data", "name": "Bob", "socials": "{}" }));
    assert!(gs.profile.viewed_profile_links.is_none(), "someone else's profile");
    take_viewed(&mut gs, &answer);
    let v = gs.profile.viewed_profile_links.clone().expect("hers");
    assert_eq!((v.public.links.len(), v.friends.links.len()), (1, 1));
    assert!(live_now(&gs, "ann_key", 1_764_400_000_000 + 60_000), "live a minute later, from her card");
    assert!(!live_now(&gs, "ann_key", 1_764_400_000_000 + profile_links::LIVE_SHOWN_FOR_MS), "not after 12 hours");

    let public_copy = serde_json::json!({ "type": "profile_data", "name": "Ann", "socials": r#"{"links":[{"url":"https://kick.com/ann","stream":true}]}"# });
    take_viewed(&mut gs, &public_copy);
    let v = gs.profile.viewed_profile_links.clone().unwrap();
    assert_eq!(v.public.links[0].url, "https://kick.com/ann", "her new public links");
    assert_eq!(v.friends.links.len(), 1, "the public copy of her save keeps what friends see");

    let answer_without = serde_json::json!({ "type": "profile_data", "name": "Ann", "target": "me", "socials": "{}" });
    take_viewed(&mut gs, &answer_without);
    assert!(gs.profile.viewed_profile_links.unwrap().friends.links.is_empty(), "an answer to this app without them: none for this app");

    let mut listed = GuiState::default();
    listed.chat.chat_live.insert("ann_key".into(), 1_764_400_000_000);
    assert!(live_now(&listed, "ann_key", 1_764_400_000_000), "the member list's time alone");
    assert!(!live_now(&listed, "bob_key", 1_764_400_000_000));
}
