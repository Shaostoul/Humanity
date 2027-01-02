//! The Stuff page's look into the list of recalls, drawn without a window. The list comes from a stand-in on this
//! computer, packed as the relay packs it. Seen red in the ways each test names.

use std::io::{Read, Write};

use super::*;
use crate::gui::screen_surface::find_text_in_shapes;
use crate::gui::stuff_store::{Item, Keep};

const SAVED: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/scripts/tests/fixtures/recalls-v1.json"));

fn saved() -> serde_json::Value {
    serde_json::from_str(SAVED).unwrap()
}

/// Answers one question with the list, packed, and tells what it was asked.
fn stand_in() -> (String, std::thread::JoinHandle<String>) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let asked = std::thread::spawn(move || {
        let (mut s, _) = listener.accept().unwrap();
        s.set_read_timeout(Some(Duration::from_secs(20))).unwrap();
        let mut question = Vec::new();
        let mut some = [0u8; 1024];
        while !question.ends_with(b"\r\n\r\n") {
            let n = s.read(&mut some).unwrap();
            assert!(n > 0, "the question ended early");
            question.extend_from_slice(&some[..n]);
        }
        let mut packer = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        packer.write_all(saved()["handed_on"].to_string().as_bytes()).unwrap();
        let packed = packer.finish().unwrap();
        write!(s, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Encoding: gzip\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", packed.len()).unwrap();
        s.write_all(&packed).unwrap();
        String::from_utf8_lossy(&question).to_string()
    });
    (base, asked)
}

/// The page with one thing on the list, open, and nobody to ask.
struct Page {
    ctx: egui::Context,
    theme: Theme,
    state: GuiState,
}

impl Page {
    fn with(model: &str) -> Page {
        let (ctx, theme) = (crate::gui::headless::context(), crate::gui::theme::load_theme());
        crate::gui::install_fonts(&ctx);
        theme.apply_to_egui(&ctx);
        let mut state = GuiState::default();
        state.servers.server_url.clear();
        state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]);
        state.profile.profile_public_key = "ab12cd34".into();
        let mut item = Item::new("Model airplane", 1);
        item.model = model.into();
        crate::gui::pages::stuff::open_for_test(Some(&item.id));
        state.tools.stuff = Keep::in_memory_for("ab12cd34", vec![item]);
        Page { ctx, theme, state }
    }

    fn says(&mut self, words: &str) -> bool {
        let size = egui::vec2(900.0, 1400.0);
        let mut shapes = Vec::new();
        for _ in 0..2 {
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)), ..Default::default() };
            shapes = self.ctx.run_pass(input, |ctx| crate::gui::pages::stuff::draw(ctx, &self.theme, &mut self.state)).shapes;
        }
        find_text_in_shapes(&shapes, words).is_some()
    }

    fn number(&mut self, model: &str) {
        self.state.tools.stuff.items[0].model = model.into();
    }
}

/// Red with the list asked for at once (the stand-in's one answer was spent before there was a number), with the
/// number put into the question, and with the answer read as it came, packed.
#[test]
fn the_list_is_asked_for_once_a_thing_has_a_number_and_says_what_it_finds() {
    let (base, asked) = stand_in();
    let mut page = Page::with("");
    page.state.servers.server_url = base;
    page.says("");
    assert!(matches!(page.state.tools.recalls.list, Asked::Idle), "no number, no question");

    page.number("4161");
    page.says("");
    let until = std::time::Instant::now() + Duration::from_secs(20);
    while page.state.tools.recalls.list.is_asking() {
        assert!(std::time::Instant::now() < until, "no answer");
        std::thread::sleep(Duration::from_millis(20));
        page.says("");
    }
    let asked = asked.join().unwrap();
    assert!(asked.starts_with("GET /api/recalls HTTP"), "nothing about the thing: {asked}");

    let saved = saved();
    let plane = saved["handed_on"]["recalls"].as_array().unwrap().iter().find(|r| r["link"] == saved["asked"][2]["finds"][0]).unwrap();
    for words in [
        tn("stuff.recall.notice", 1, &[]),
        t("stuff.recall.tag").into(),
        t("stuff.recall.compare").into(),
        tf("stuff.recall.title", &[("day", &day_words("2007-03-27")), ("title", &plane["title"].as_str().unwrap())]),
        t("stuff.recall.open").into(),
        t("stuff.recall.credit").into(),
    ] {
        assert!(page.says(&words), "{words}");
    }

    page.number("FD-C-DEF7X-01");
    assert!(page.says(&tf("stuff.recall.none", &[("day", &day_words("2027-01-01"))])));
    assert!(!page.says(t("stuff.recall.tag")));
}

/// Red with a list that never came drawn as one that finds nothing.
#[test]
fn without_a_list_the_page_says_so() {
    let mut page = Page::with("4161");
    assert!(page.says(t("stuff.recall.unread")));
    page.number("41");
    assert!(page.says(t("stuff.recall.short")) && !page.says(t("stuff.recall.unread")));
    page.number("");
    assert!(!page.says(t("stuff.recall.short")) && !page.says(t("stuff.recall.unread")));
}
