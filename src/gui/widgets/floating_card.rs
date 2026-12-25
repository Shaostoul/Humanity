//! A CARD FLOATING OVER A PICTURE (the Map page's Find box and level picker, 2026-12-22): it stands where
//! its page puts it, as wide as it is told, and AS TALL AS WHAT IS IN IT.
//!
//! Both used to work their height out before drawing, as so many pixels a row. A line that wrapped or a
//! button taller than the guess was then cut off or ran out of the frame: "Guide me" was all but gone
//! from a way with a lift in it, and the picker's "Whole" hung below its card.
//!
//! What must keep off a card (a map's names) is placed before the card is drawn, so it reads where the
//! card stood a frame ago ([`drawn_rect`]). A card that moved or grew asks for one more frame, so nothing
//! stays under it. The place is written every time the card is drawn and never read once the card has
//! gone, so it is no memory that can go stale.

use egui::{Context, CornerRadius, Id, Layout, Pos2, Rect, Stroke, Ui, UiBuilder};

use crate::gui::theme::Theme;

/// Where the card `id` was drawn this frame or the one before; None when it was not.
pub fn drawn_rect(ctx: &Context, id: &'static str) -> Option<Rect> {
    let pass = ctx.cumulative_pass_nr();
    ctx.data(|d| d.get_temp::<(u64, Rect)>(Id::unique(id))).filter(|(at, _)| at + 1 >= pass).map(|(_, r)| r)
}

/// Draw the card `id`, `width` points wide with its top left corner at `at`, and in it what `add` adds.
pub fn show<R>(ui: &mut Ui, theme: &Theme, id: &'static str, at: Pos2, width: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    let room = Rect::from_min_max(at, Pos2::new(at.x + width, ui.max_rect().bottom().max(at.y)));
    let mut child = ui.new_child(UiBuilder::new().id_salt(id).max_rect(room).layout(Layout::top_down(egui::Align::Min)));
    let card = egui::Frame::NONE
        .fill(theme.bg_panel().gamma_multiply(0.92))
        .corner_radius(CornerRadius::same(theme.border_radius as u8))
        .inner_margin(theme.spacing_sm)
        .stroke(Stroke::new(crate::gui::theme::LINE, theme.border()))
        .show(&mut child, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 2.0;
            add(ui)
        });
    let rect = card.response.rect;
    if drawn_rect(ui.ctx(), id) != Some(rect) {
        ui.ctx().request_repaint();
    }
    let pass = ui.ctx().cumulative_pass_nr();
    ui.ctx().data_mut(|d| d.insert_temp(Id::unique(id), (pass, rect)));
    card.inner
}

/// Every line of words and every box a frame drew, by whether it can be seen whole inside the card `id`:
/// what is cut off or runs out of it, in words. For the tests of the pages with a card.
#[cfg(test)]
pub(crate) fn not_whole(ctx: &Context, out: &egui::FullOutput, id: &'static str) -> Vec<String> {
    fn each(s: &egui::Shape, clip: Rect, f: &mut impl FnMut(&egui::Shape, Rect)) {
        match s {
            egui::Shape::Vec(v) => v.iter().for_each(|x| each(x, clip, f)),
            other => f(other, clip),
        }
    }
    let card = drawn_rect(ctx, id).expect("the card was drawn");
    let mut cut = Vec::new();
    let mut seen = 0;
    for c in &out.shapes {
        each(&c.shape, c.clip_rect, &mut |s, clip| {
            let (what, r) = match s {
                egui::Shape::Text(t) => (format!("{:?}", t.galley.text()), t.galley.rect.translate(t.pos.to_vec2())),
                egui::Shape::Rect(r) => ("a box".to_string(), r.rect),
                _ => return,
            };
            seen += 1;
            if !card.intersect(clip).expand(1.0).contains_rect(r) {
                cut.push(format!("{what} at {r:?}, of the card {:?}", card.intersect(clip)));
            }
        });
    }
    assert!(seen > 2, "the card holds something");
    cut
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A CARD IS READ ONLY WHILE IT IS DRAWN: what must keep off it finds it the frame it is drawn and the
    /// one after, and no longer once it has gone; and it is as tall as what is in it.
    ///
    /// Seen red 2026-12-22 with the card 165 points tall whatever is in it: "six lines [[8.0 8.0] - [208.0
    /// 173.0]], two [[8.0 8.0] - [208.0 173.0]]".
    #[test]
    fn a_card_is_as_tall_as_what_is_in_it_and_forgotten_once_gone() {
        let ctx = crate::gui::headless::context();
        let theme = crate::gui::theme::load_theme();
        let frame = |lines: usize| {
            ctx.run_pass(egui::RawInput::default(), |ctx| {
                ctx.root_ui(|ui| {
                    if lines > 0 {
                        show(ui, &theme, "test_card", Pos2::new(8.0, 8.0), 200.0, |ui| (0..lines).for_each(|i| { ui.label(format!("line {i}")); }));
                    }
                });
            })
        };
        assert_eq!(drawn_rect(&ctx, "test_card"), None, "not drawn yet");
        frame(2);
        let two = drawn_rect(&ctx, "test_card").expect("drawn");
        let out = frame(6);
        let six = drawn_rect(&ctx, "test_card").expect("drawn");
        assert_eq!((two.min, two.width()), (six.min, 200.0), "where it was put, as wide as it was told");
        assert!(six.height() > two.height() * 2.0, "six lines {six:?}, two {two:?}");
        assert_eq!(not_whole(&ctx, &out, "test_card"), Vec::<String>::new());
        frame(0);
        frame(0);
        assert_eq!(drawn_rect(&ctx, "test_card"), None, "gone");
    }
}
