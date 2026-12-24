//! ONE PERSON'S MOVEMENT AS THE SERVER PASSES IT ON (2026-12-23, docs/design/flood-defense.md
//! section 14). The relay writes these rows and the game reads them, both here, so they agree.
//!
//! WHY ITS OWN SHORT FORM. A game sends its own movement as a plain object (`game_position_update`,
//! docs/ai/onboarding.md). Until 2026-12-23 the relay passed each one on as another object, a
//! message to every person nearby, 15 times a second for each: 311 bytes a time measured, so 100
//! people in the town square needed 376 Mbit/s, and at 200 the relay fell 23 seconds behind. Now a
//! person is sent one `game_moves` message per beat with a row for each mover (relay:
//! handlers/game_moves.rs), and a row is an array of numbers, about 60 bytes:
//!
//! ```text
//! [player, x, y, z, qx, qy, qz, qw, vx, vy, vz, seconds]            standing, looking level
//! [player, ..., seconds, {"stance": 1, "pitch": -30, "act": [...]}]  anything else about them
//! ```
//!
//! Position to a millimetre, rotation to a thousandth, velocity to a centimetre a second, and the
//! sender's own clock to a tenth of a millisecond (net/sync.rs draws by it: a millisecond would
//! show as a 1.5% wobble in a walk). A number that is whole is written without a point.

use std::fmt::Write;

use serde_json::Value;

use crate::stance::{AnchorIds, Doing, Posture};

/// Where one player was, how they moved and what they were doing, at one moment of their clock.
#[derive(Debug, Clone, PartialEq)]
pub struct MoveRow {
    pub player_id: u64,
    pub position: [f32; 3],
    pub rotation: [f32; 4],
    pub velocity: [f32; 3],
    /// Seconds on the sender's own steady clock.
    pub timestamp: f64,
    pub stance: Posture,
    pub doing: Doing,
}

/// Write `v` rounded to one part in `parts` (1000: a millimetre of a metre), held within `most` either
/// way: whatever a sender puts in a field (infinity, a number 300 digits long), the row stays a row
/// and stays short.
fn number(out: &mut String, v: f64, parts: f64, most: f64) {
    let v = if v.is_finite() { (v.clamp(-most, most) * parts).round() / parts } else { 0.0 };
    // (Adding 0 turns a minus nought into nought.)
    let _ = write!(out, ",{}", v + 0.0);
}

impl MoveRow {
    /// The row as it is sent.
    pub fn to_json(&self) -> String {
        let mut out = format!("[{}", self.player_id);
        self.position.iter().for_each(|v| number(&mut out, *v as f64, 1000.0, 1e9));
        self.rotation.iter().for_each(|v| number(&mut out, *v as f64, 1000.0, 1.0));
        self.velocity.iter().for_each(|v| number(&mut out, *v as f64, 100.0, 1e4));
        number(&mut out, self.timestamp, 10_000.0, 1e10);
        let mut more = Value::Object(Default::default());
        if let Some(stance) = self.stance.to_json() {
            more["stance"] = stance;
        }
        self.doing.write_json(&mut more);
        if more.as_object().is_some_and(|o| !o.is_empty()) {
            let _ = write!(out, ",{more}");
        }
        out.push(']');
        out
    }

    /// Read a row; None when it is not one. What a person is doing goes through the same clamping
    /// readers as everywhere (stance.rs).
    pub fn from_json(v: &Value) -> Option<Self> {
        let a = v.as_array()?;
        let n = |i: usize| a.get(i).and_then(Value::as_f64);
        let f = |i: usize| n(i).map(|v| v as f32);
        let more = a.get(12).cloned().unwrap_or(Value::Null);
        Some(MoveRow {
            player_id: a.first()?.as_u64()?,
            position: [f(1)?, f(2)?, f(3)?],
            rotation: [f(4)?, f(5)?, f(6)?, f(7)?],
            velocity: [f(8)?, f(9)?, f(10)?],
            timestamp: n(11)?,
            stance: Posture::from_json(more.get("stance")),
            doing: Doing::from_json(&more, AnchorIds::shipped()),
        })
    }

    /// True when nothing about them changed since `before` but the time.
    pub fn as_still_as(&self, before: &MoveRow) -> bool {
        MoveRow { timestamp: before.timestamp, ..self.clone() } == *before
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stance::Stance;
    use serde_json::json;

    fn walking() -> MoveRow {
        MoveRow {
            player_id: 12,
            position: [53.4567, 1.7, -40.0],
            rotation: [0.0, 0.70712, 0.0, 0.70711],
            velocity: [1.234, 0.0, -4.861],
            timestamp: 103.456_78,
            stance: Posture::default(),
            doing: Doing::default(),
        }
    }

    /// Seen red 2026-12-23 with the time rounded to 3 places: "a tenth of a millisecond".
    #[test]
    fn a_row_is_short_and_reads_back_as_it_was_to_what_it_keeps() {
        let sent = walking();
        let text = sent.to_json();
        assert_eq!(text, "[12,53.457,1.7,-40,0,0.707,0,0.707,1.23,0,-4.86,103.4568]");
        let got = MoveRow::from_json(&serde_json::from_str(&text).unwrap()).unwrap();
        for (a, b) in got.position.iter().zip(sent.position) {
            assert!((a - b).abs() <= 0.0006, "to a millimetre: {a} for {b}");
        }
        assert!((got.timestamp - sent.timestamp).abs() <= 0.000_06, "a tenth of a millisecond");
        assert_eq!((got.player_id, got.stance, got.doing), (12, Posture::default(), Doing::default()));

        let crouching = MoveRow { stance: Posture { stance: Stance::Crouch, airborne: true }, ..walking() };
        assert!(crouching.to_json().ends_with(",{\"stance\":129}]"), "{}", crouching.to_json());
        assert_eq!(MoveRow::from_json(&serde_json::from_str(&crouching.to_json()).unwrap()).unwrap().stance, crouching.stance);
    }

    /// Whatever a sender put in the fields the relay does not judge, everyone near them gets a row
    /// that reads. Seen red 2026-12-23 without the finite check: "expected value" (`inf`).
    #[test]
    fn no_number_a_sender_makes_up_breaks_the_row() {
        let odd = MoveRow { rotation: [f32::INFINITY, f32::NAN, -0.0, 9.0], velocity: [f32::MAX, f32::NEG_INFINITY, 0.0], timestamp: 1e300, ..walking() };
        let text = odd.to_json();
        assert!(text.len() < 90, "{text}");
        let got = MoveRow::from_json(&serde_json::from_str(&text).unwrap()).expect("a row that reads");
        assert_eq!(got.rotation, [0.0, 0.0, 0.0, 1.0]);
        for not_one in [json!(null), json!([]), json!([1, 2, 3]), json!({"player_id": 7}), json!([-1, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1]), json!([1, "x", 0, 0, 0, 0, 0, 1, 0, 0, 0, 1])] {
            assert!(MoveRow::from_json(&not_one).is_none(), "{not_one}");
        }
    }

    #[test]
    fn standing_still_is_told_from_moving_by_everything_but_the_time() {
        let a = walking();
        assert!(MoveRow { timestamp: 104.0, ..a.clone() }.as_still_as(&a));
        assert!(!MoveRow { rotation: [0.0, 0.8, 0.0, 0.6], ..a.clone() }.as_still_as(&a), "turning on the spot is not still");
    }
}
