//! DOES A TRANSLATION FIT? (2026-12-25, with the Spanish.) A line in Spanish is about a quarter longer
//! than in English, and with the text at Settings > Look and language > Font Size 200% that pushes buttons off the
//! side and breaks words over two lines. Each page is drawn as the app draws it, in English and in the
//! other language, in a window of 2560 x 1440 and of 1920 x 1080 at 200% (1280 and 960 points wide), and
//! very tall, so that all of a page that scrolls is looked at. What was painted is read back for five
//! faults, and the page is named when the translation has more of them than the English:
//!
//! - cut: a line runs on past the right side of its place;
//! - gone: words stand wholly past the side of the window, a button nobody can reach;
//! - over: words are written over other words;
//! - broken: a word goes on in the next line, because its place is narrower than the word;
//! - short: shortened with "...", which a page may do on purpose (the whole shows on hover).
//!
//! A page may mark one line as a [`preview`]: the start of a longer text that its row opens to. That line may be
//! shortened in any language; every other fault of it counts, and every other text on the page.

use crate::gui::ui_snapshots::{demo_state, strip_box_tint, wip_strip_frame};
use crate::gui::{GuiPage, GuiState};
use egui::{vec2, Pos2, Rect};

/// A page as the test draws it: its name, and what is set before each frame.
type Page = (String, GuiPage, Box<dyn Fn(&mut GuiState)>);

/// The first start's steps, the title, and every page a person opens. Settings is one page that
/// scrolls through all of its sections, so it is drawn once, in the tall window.
fn pages() -> Vec<Page> {
    let mut all: Vec<Page> = Vec::new();
    for step in 0..=crate::gui::pages::title::language::STEP {
        all.push((format!("first start, step {step}"), GuiPage::Title, Box::new(move |s| {
            s.shell.onboarding_complete = false;
            s.shell.onboarding_step = step;
        })));
    }
    use GuiPage::*;
    for page in [Title, Settings, Theme, Chat, Tasks, Market, Profile, Humanity, Library, Calculator, Music, Notes, Calendar, Wallet, Stuff, Orgs, BugReport, Donate, Studio, Watch, Files, Apps, People, Votes, Laws, Devlog, Roadmap, Rules, Mission, HowTo, Maps, Testing, Websites, Avatar, YourHome, Workshop, Colony, Menu] {
        // What is installed is read before each frame, on this thread. Read on the page's worker, its line "Looking for the programs
        // installed on this computer..." stood there in one language and not in the other, as the worker was quick (2027-01-01).
        let before: Box<dyn Fn(&mut GuiState)> = if page == Apps { Box::new(crate::gui::pages::apps::read_now) } else { Box::new(|_| {}) };
        all.push((format!("{page:?}"), page, before));
    }
    // The map of homes on a server, with every home to pick from and all that is said of one.
    all.push(("Your home with the map of homes".into(), YourHome, Box::new(|s| {
        use crate::gui::pages::home_map::tests::{made_up, Day};
        made_up(&mut s.homes.home_map, 0.5, Day::First);
    })));
    all
}

/// One text as it was painted: its words, all of its rectangle, each of its lines, the part its place
/// shows, and whether it was shortened or a word of it broken.
struct Painted {
    words: String,
    all: Rect,
    lines: Vec<Rect>,
    place: Rect,
    short: bool,
    broken: Option<String>,
}

fn painted(shape: &egui::Shape, clip: Rect, found: &mut Vec<Painted>) {
    match shape {
        egui::Shape::Text(t) if !t.galley.text().trim().is_empty() => {
            let rows: Vec<String> = t.galley.rows.iter().map(|r| r.row.text()).collect();
            let letter = |c: Option<char>| c.is_some_and(char::is_alphabetic);
            let broken = (1..rows.len()).find(|&i| !t.galley.rows[i - 1].ends_with_newline && letter(rows[i - 1].chars().last()) && letter(rows[i].chars().next()));
            found.push(Painted { words: t.galley.text().to_string(), all: t.visual_bounding_rect(), lines: t.galley.rows.iter().map(|r| r.rect_without_leading_space().translate(t.pos.to_vec2())).collect(), place: clip, short: t.galley.elided, broken: broken.map(|i| format!("{}/{}", rows[i - 1], rows[i])) });
        }
        egui::Shape::Vec(v) => v.iter().for_each(|s| painted(s, clip, found)),
        _ => {}
    }
}

/// A page says here that `line` is a preview: the start of a longer text, on a row that opens to all of it. Only
/// for such a row, with a test of its own that the row does open to the whole text in the longer language
/// (`laws.rs`: `every_law_opens_to_its_whole_summary_in_spanish`).
pub(in crate::gui) fn preview(line: &egui::Response) {
    let now = line.ctx.cumulative_pass_nr();
    line.ctx.data_mut(|d| {
        let marked = d.get_temp_mut_or_default::<(u64, Vec<Rect>)>(egui::Id::unique("fit test previews"));
        if marked.0 != now {
            *marked = (now, Vec::new());
        }
        marked.1.push(line.rect);
    });
}

/// Is one text written over another? Line by line: a sentence that begins beside a button and goes on
/// below it is not, though one box around all of the sentence would take the button in.
fn over(a: &Painted, b: &Painted) -> bool {
    a.lines.iter().any(|la| b.lines.iter().any(|lb| {
        let both = la.intersect(a.place).intersect(lb.intersect(b.place));
        both.width() > 3.0 && both.height() > 3.0
    }))
}

/// The faults of a page in the language chosen, in a window of `size` points, with what `also` draws on it.
fn faults(page: &Page, size: egui::Vec2, also: &dyn Fn(&egui::Context)) -> Vec<String> {
    let ctx = crate::gui::headless::context();
    crate::gui::fonts::install_font_fallbacks(&ctx);
    let mut theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    ctx.all_styles_mut(|s| s.animation_time = 0.0);
    let mut state = demo_state();
    state.servers.server_url = "http://127.0.0.1:9".into();
    state.shell.nav.top_bar = Some(crate::gui::pages::menu::prefs::TopBar::Corners);
    let mut out = None;
    for i in 0..4 {
        let mut input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)), time: Some(i as f64 / 60.0), ..Default::default() };
        input.viewports.entry(egui::ViewportId::ROOT).or_default().native_pixels_per_point = Some(2.0);
        (page.2)(&mut state);
        out = Some(ctx.run_pass(input, |c| {
            if page.1 == GuiPage::Title {
                state.shell.active_page = page.1;
                strip_box_tint(c, &mut theme, &mut state);
                crate::gui::pages::title::draw(c, &mut theme, &mut state);
            } else {
                wip_strip_frame(c, &mut theme, &mut state, page.1);
            }
            also(c);
        }));
    }
    let mut texts = Vec::new();
    out.expect("a frame").shapes.iter().for_each(|c| painted(&c.shape, c.clip_rect, &mut texts));
    let previews = ctx.data(|d| d.get_temp::<(u64, Vec<Rect>)>(egui::Id::unique("fit test previews"))).unwrap_or_default().1;
    let say = |w: &str| w.chars().take(70).collect::<String>().replace('\n', " ");
    let mut wrong = Vec::new();
    let mut seen: Vec<&Painted> = Vec::new();
    for t in &texts {
        let shown = t.all.intersect(t.place);
        if !shown.is_positive() {
            // Above or below its place it is scrolled away; level with it and past the window's side nobody reaches it.
            if t.all.center().y > t.place.top() && t.all.center().y < t.place.bottom() && (t.all.left() >= size.x || t.all.right() <= 0.0) {
                wrong.push(format!("gone: {:?}", say(&t.words)));
            }
            continue;
        }
        if t.short && previews.iter().any(|p| p.expand(2.0).contains_rect(t.all)) {
            // Its row opens to all of it.
        } else if t.short {
            wrong.push(format!("short: {:?}", say(&t.words)));
        } else if t.all.right() - shown.right() > 2.0 || t.all.right() - size.x > 2.0 {
            wrong.push(format!("cut: {:?}, {:.0} of {:.0}", say(&t.words), shown.width(), t.all.width()));
        }
        if let Some(at) = &t.broken {
            wrong.push(format!("broken: {:?} in {:?}", at, say(&t.words)));
        }
        seen.push(t);
    }
    for (i, &a) in seen.iter().enumerate() {
        for &b in &seen[i + 1..] {
            if a.words != b.words && a.all.intersects(b.all) && over(a, b) {
                wrong.push(format!("over: {:?} over {:?}", say(&b.words), say(&a.words)));
            }
        }
    }
    wrong
}

/// Every page holds in Spanish as it does in English.
#[test]
fn a_page_holds_in_spanish_as_in_english() {
    let mut report = Vec::new();
    for page in pages() {
        // All of a page that scrolls, however long (Settings is the longest).
        let tall = if page.1 == GuiPage::Settings { 40_000.0 } else { 8_000.0 };
        for size in [vec2(1280.0, 720.0), vec2(1280.0, tall), vec2(960.0, tall)] {
            humanity_core::i18n::set_language("en");
            let english = faults(&page, size, &|_| {});
            assert!(humanity_core::i18n::set_language("es"));
            let spanish = faults(&page, size, &|_| {});
            humanity_core::i18n::set_language("en");
            let kinds = |list: &[String]| ["gone", "cut", "over", "broken", "short"].map(|k| list.iter().filter(|l| l.starts_with(k)).count());
            let (en, es) = (kinds(&english), kinds(&spanish));
            if es.iter().zip(en).any(|(s, e)| *s > e) {
                // Each once: words over a drawing are drawn five times, for their dark edge.
                let more: std::collections::BTreeSet<&String> = spanish.iter().filter(|l| !english.contains(l)).collect();
                report.push(format!("\n{} at {}x{}: gone, cut, over, broken, short {en:?} in English, {es:?} in Spanish\n  {}", page.0, size.x, size.y, more.iter().map(|l| l.as_str()).collect::<Vec<_>>().join("\n  ")));
            }
        }
    }
    assert!(report.is_empty(), "{} places:{}", report.len(), report.join(""));
}

/// ONLY A MARKED LINE MAY BE SHORTENED (2026-12-28): the same line on the Laws page, short enough in English and
/// too long in Spanish, is a fault, though the page's own previews are not; marked, it is none.
#[test]
fn a_shortened_line_on_the_laws_page_is_a_fault_unless_it_is_marked() {
    let page: Page = ("Laws".into(), GuiPage::Laws, Box::new(|_| {}));
    let short = |code: &str, marked: bool| {
        assert!(humanity_core::i18n::set_language(code));
        let words = if code == "es" { "Una ley que no cabe en un sitio tan estrecho" } else { "A law" };
        let found = faults(&page, vec2(1280.0, 720.0), &|c| {
            egui::Area::new(egui::Id::unique("a line")).order(egui::Order::Foreground).fixed_pos(egui::pos2(500.0, 300.0)).show(c, |ui| {
                ui.set_max_width(120.0);
                let line = ui.add(egui::Label::new(words).truncate());
                if marked {
                    preview(&line);
                }
            });
        });
        humanity_core::i18n::set_language("en");
        found.into_iter().filter(|f| f.starts_with("short")).collect::<Vec<_>>()
    };
    let (english, spanish, marked) = (short("en", false), short("es", false), short("es", true));
    assert_eq!(spanish.len(), english.len() + 1, "in English {english:?}, in Spanish {spanish:?}");
    assert!(spanish.iter().any(|f| f.contains("Una ley que no cabe")), "{spanish:?}");
    assert_eq!(marked.len(), english.len(), "marked: {marked:?}");
}
