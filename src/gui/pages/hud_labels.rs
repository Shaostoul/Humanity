//! WHICH OF THE MACHINES' CARDS AND NAMES ARE SHOWN, AND WHERE (2026-12-22): none covers another.
//!
//! WHY. Every card stood just right of its machine's dot whatever stood beside it, so two machines side
//! by side (the pod's two printers, 63 cm apart) drew their cards over each other and neither could be
//! read. The machine looked at is placed first, then the nearest: each takes the right of its dot, else
//! the left, else says its name alone, else keeps its dot. What gives way comes back as the person
//! turns to it or walks up to it.

use egui::Rect;

/// What one machine in view would show: its card, at each of the places it may stand, the best first
/// (none for a machine that shows only its name from here), and its name (None: too far for one).
pub(super) struct Ask {
    pub card: Vec<Rect>,
    pub name: Option<Rect>,
}

/// What it shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Shown {
    Card(Rect),
    Name,
    Dot,
}

/// What each of `asks` shows, the first asked first, clear of `taken` (the guide's ring and words, and
/// an attack's card) and of each other.
pub(super) fn place(asks: &[Ask], taken: impl IntoIterator<Item = Rect>) -> Vec<Shown> {
    let mut taken: Vec<Rect> = taken.into_iter().collect();
    asks.iter()
        .map(|a| {
            let clear = |r: &Rect| !taken.iter().any(|t| t.intersects(*r));
            if let Some(card) = a.card.iter().copied().find(clear) {
                taken.push(card);
                return Shown::Card(card);
            }
            match a.name.filter(clear) {
                Some(name) => {
                    taken.push(name);
                    Shown::Name
                }
                None => Shown::Dot,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{pos2, vec2};

    /// A machine whose dot is at (x, y) with a 150 x 80 card and a 60 x 14 name.
    fn at(x: f32, y: f32) -> Ask {
        let right = Rect::from_min_size(pos2(x + 12.0, y - 40.0), vec2(150.0, 80.0));
        let left = Rect::from_min_size(pos2(x - 162.0, y - 40.0), vec2(150.0, 80.0));
        Ask { card: vec![right, left], name: Some(Rect::from_min_size(pos2(x + 8.0, y - 7.0), vec2(60.0, 14.0))) }
    }

    /// NO CARD COVERS ANOTHER: two machines side by side show both cards, one each side; a third
    /// between them, asked last, keeps its dot; a card in the guide's words' way takes the other side.
    #[test]
    fn no_card_covers_another() {
        let shown = place(&[at(500.0, 300.0), at(440.0, 300.0), at(470.0, 300.0)], None);
        let cards: Vec<Rect> = shown.iter().filter_map(|s| if let Shown::Card(r) = s { Some(*r) } else { None }).collect();
        assert_eq!(cards.len(), 2, "{shown:?}");
        assert!(!cards[0].intersects(cards[1]) && cards[1].right() < 440.0 && cards[0].left() > 500.0, "one each side: {cards:?}");
        assert_eq!(shown[2], Shown::Dot, "nothing of the third fits between them");
        let guide = Rect::from_min_size(pos2(520.0, 290.0), vec2(40.0, 20.0));
        assert!(matches!(place(&[at(500.0, 300.0)], Some(guide))[0], Shown::Card(r) if r.right() < 500.0), "the guide's words win");
        let far = Ask { card: Vec::new(), ..at(500.0, 300.0) };
        assert_eq!(place(&[far], None), vec![Shown::Name], "a name where no card is asked");
    }
}
