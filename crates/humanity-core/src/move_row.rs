//! ONE PERSON'S MOVEMENT AS THE SERVER PASSES IT ON (2026-12-23, docs/design/flood-defense.md sections 14 and 16).
//! The relay writes these messages (src/relay/crowd/beat.rs) and the game reads them (engine/net_route.rs), both with
//! this file, so they agree. scripts/lib/move-row.js is the same reader for the scripted players, held to this one by
//! tests/fixtures/move_rows.json.
//!
//! WHY BYTES. A game sends its own movement as a plain object (`game_position_update`, docs/ai/onboarding.md). Passed on
//! as text, a person's row was 67 bytes and more, and somebody in a crowd of 200 is sent over a thousand rows a second:
//! 74 KB a second each, which empties a server's 3,000 GB month in 56 hours. In here a row is about 14 bytes.
//!
//! THE MESSAGE is the byte [`KIND`] (an attack's pictures are 1), how far it is right round the ship's ring in metres (an
//! f32, low byte first; 0 on a ship that is no ring), then for each pace, near to far:
//!
//! ```text
//! u8   the longest until the next row about these people while they move, in fiftieths of a second; 0: every move
//! u16  how many bytes of rows follow
//! rows
//! ```
//!
//! With 255 for the first byte ([`CROWDED_OUT_S`]) no rows follow, but the numbers (varints) of players who are near, and no longer among the
//! nearest whom this reader is sent: they are not drawn until the next row about them, and who they are is not said again then.
//!
//! A ROW, numbers low byte first:
//!
//! ```text
//! u16     their own clock, in fifths of a millisecond: comes round every 13 s
//! varint  their number * 8, + 1 when they move over the ground, + 2 up or down, + 4 when more follows
//! 56 bits x and z in 512ths of a metre, 19 bits each, then y in 256ths, 18 bits: all come round every 1,024 m (z on a ring: below)
//! u16     the way they face (9 bits, 0.7 of a degree) and how far up they look (7 bits, 1.5 degrees)
//! u8 u8   (+1) how fast over the ground, in tenths of a metre a second, and which way, 256 to the circle
//! i8      (+2) how fast up, in tenths of a metre a second
//! u8 text (+4) how many bytes, and as JSON how they stand and what they use, when there is something to say
//! ```
//!
//! NUMBERS THAT COME ROUND. Nobody is sent a row about somebody farther away than [`MOST_AWAY_M`], so of all the places
//! a row can mean, the one nearest to the reader is the right one. Of a clock only the differences matter
//! (net/sync.rs), and somebody silent for a second starts afresh there anyway.
//!
//! ON A RING (round_the_ring.rs) z runs half way round each way, where its numbers start again, and somebody a step past that
//! line is a step away. So z comes round a whole number of times on the way right round: its steps are a little
//! longer or shorter than a 512th of a metre, so that the two numbers of one place are one number here ([`along`]).
//!
//! A person's facing is all of their turn that is sent: a figure stands upright, whatever a sender claims.

use std::collections::HashMap;

use glam::Quat;
use serde_json::Value;

use crate::stance::{AnchorIds, Doing, Posture};

/// The first byte of every message.
pub const KIND: u8 = 2;
/// The farthest somebody may be from whoever is sent a row about them (half of what comes round, and room for a reader
/// who is not quite where the server has them): `out_of_view_m` in data/ship/shared_world.ron is held to it.
pub const MOST_AWAY_M: f32 = 400.0;

/// Steps a metre over the ground and how many bits of them, and the same up.
const ACROSS: (f64, u32) = (512.0, 19);
/// What those bits hold, metres: a place comes round no sooner than this.
const COMES_ROUND_M: f64 = 1_024.0;
const UP: (f64, u32) = (256.0, 18);
/// Steps a second of a clock.
const TICKS: f64 = 5_000.0;
/// Steps a second of how long until the next row.
const PACE_STEPS: f32 = 50.0;
/// What stands for a pace before the numbers of those who were crowded out. (No pace is as slow: `others_every_s` is 4 at most.)
pub const CROWDED_OUT_S: f32 = 255.0 / PACE_STEPS;
/// Steps of a full turn in a facing.
const FACING: f32 = 512.0;
/// Degrees a step of how far up somebody looks, and the step that is level.
const PITCH_STEP: f32 = 1.5;
const LEVEL: f32 = 64.0;
/// A clock starts here in the reader, never at 0, which means "no clock" (net/sync.rs `has_clock`).
const CLOCK_START_S: f64 = 100.0;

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

/// The steps of z on a ring that is `round_m` right round (the module's note); [`ACROSS`] on a ship that is none.
fn along(round_m: Option<f32>) -> (f64, u32) {
    // (No ring anybody walks on is smaller, and a number from elsewhere must not make a step of nothing.)
    let Some(round) = round_m.map(f64::from).filter(|r| (100.0..1e7).contains(r)) else { return ACROSS };
    let times = (round / COMES_ROUND_M).floor().max(1.0);
    ((1u64 << ACROSS.1) as f64 * times / round, ACROSS.1)
}

/// A number a sender made up (infinity, not a number) counts as nothing.
fn sound(v: f32) -> f32 {
    if v.is_finite() { v } else { 0.0 }
}

/// `v` in steps, the low bits of it.
fn steps(v: f32, (a_metre, bits): (f64, u32)) -> u64 {
    (f64::from(sound(v)) * a_metre).round() as i64 as u64 & ((1 << bits) - 1)
}

/// `raw`, the low bits of a number of steps, as the metres nearest to `near`.
fn nearest(raw: u64, (a_metre, bits): (f64, u32), near: f32) -> f32 {
    let round = 1i64 << bits;
    let here = (f64::from(sound(near)) * a_metre).round() as i64;
    let off = (raw as i64 - here).rem_euclid(round);
    let off = if off >= round / 2 { off - round } else { off };
    ((here + off) as f64 / a_metre) as f32
}

/// A turn, radians, in `steps` of a full circle.
fn turn(radians: f32, steps: f32) -> i32 {
    (radians / std::f32::consts::TAU * steps).round() as i32
}

impl MoveRow {
    /// The row as it is sent, on a ship that is `round_m` right round (None: no ring).
    pub fn pack(&self, round_m: Option<f32>) -> Vec<u8> {
        let [vx, vy, vz] = self.velocity.map(sound);
        let speed = (crate::det_math::hypot(vx, vz) * 10.0).round().min(255.0) as u8;
        let climb = (vy * 10.0).round().clamp(-127.0, 127.0) as i8;
        // How they stand and what they use, but the pitch, which has its bits below. Never cut: nothing the readers of
        // it (stance.rs) let through is as long as 255 bytes, and what is would be left out.
        let mut more = Value::Object(Default::default());
        if let Some(stance) = self.stance.to_json() {
            more["stance"] = stance;
        }
        Doing { pitch: 0.0, ..self.doing.clone() }.write_json(&mut more);
        let more = if more.as_object().is_some_and(|o| !o.is_empty()) { more.to_string() } else { String::new() };
        let more = if more.len() > 255 { "" } else { &more };

        let mut out = Vec::with_capacity(18);
        let at = if self.timestamp.is_finite() { (self.timestamp * TICKS).round() as i64 as u16 } else { 0 };
        out.extend(at.to_le_bytes());
        put_varint(&mut out, self.player_id << 3 | u64::from(speed > 0) | u64::from(climb != 0) << 1 | u64::from(!more.is_empty()) << 2);
        let [x, y, z] = self.position;
        let place = steps(x, ACROSS) | steps(z, along(round_m)) << ACROSS.1 | steps(y, UP) << (2 * ACROSS.1);
        out.extend(&place.to_le_bytes()[..7]);
        let [_, qy, _, qw] = self.rotation.map(sound);
        let facing = turn(2.0 * crate::det_math::atan2(qy, qw), FACING) as u16 & 0x1FF;
        let pitch = (sound(self.doing.pitch).to_degrees() / PITCH_STEP + LEVEL).round().clamp(0.0, 127.0) as u16;
        out.extend((facing | pitch << 9).to_le_bytes());
        if speed > 0 {
            out.extend([speed, turn(crate::det_math::atan2(vx, vz), 256.0) as u8]);
        }
        if climb != 0 {
            out.push(climb as u8);
        }
        if !more.is_empty() {
            out.push(more.len() as u8);
            out.extend(more.as_bytes());
        }
        out
    }
}

/// Seven bits a byte, low ones first, the last with its top bit clear.
pub fn put_varint(out: &mut Vec<u8>, mut v: u64) {
    while v >= 0x80 {
        out.push(v as u8 | 0x80);
        v >>= 7;
    }
    out.push(v as u8);
}

/// Who a message says was crowded out.
pub fn crowded_out(message: &[u8]) -> Vec<u64> {
    let mut rest = Bytes(message);
    if rest.u8() != Some(KIND) || rest.take(4).is_none() {
        return Vec::new();
    }
    let mut out = Vec::new();
    while let Some((every, ids)) = rest.section() {
        let mut ids = Bytes(if every == u8::MAX { ids } else { &[] });
        out.extend(std::iter::from_fn(|| ids.varint()));
    }
    out
}

/// True when two packed rows of one person say the same but for the time.
pub fn same_but_time(a: &[u8], b: &[u8]) -> bool {
    a.get(2..) == b.get(2..)
}

/// One message: the rows of each pace, packed for a ship that is `round_m` right round, with the longest until the next
/// row about the same people, seconds. None when there is nothing to tell.
pub fn message(round_m: Option<f32>, paces: &[(f32, Vec<u8>)]) -> Option<Vec<u8>> {
    let mut out = vec![KIND];
    out.extend(round_m.unwrap_or(0.0).to_le_bytes());
    let empty = out.len();
    for (every_s, rows) in paces.iter().filter(|(_, rows)| !rows.is_empty()) {
        let Ok(len) = u16::try_from(rows.len()) else { continue }; // over 4,000 people: more than a world holds
        out.push((every_s * PACE_STEPS).round().clamp(0.0, 255.0) as u8);
        out.extend(len.to_le_bytes());
        out.extend(rows);
    }
    (out.len() > empty).then_some(out)
}

/// The reading side. It remembers everybody's clock, which comes round.
#[derive(Debug, Default)]
pub struct Reader {
    /// By number: the clock as it came last, and what it stands for, seconds.
    clocks: HashMap<u64, (u16, f64)>,
}

impl Reader {
    /// The rows of a message to somebody at `me`, each with the longest until the next one, seconds, and each place
    /// counted the way round a ring that is nearest to them. A message that is cut short or made wrong gives the rows before the fault.
    pub fn read(&mut self, message: &[u8], me: [f32; 3]) -> Vec<(MoveRow, f32)> {
        let mut out = Vec::new();
        let mut rest = Bytes(message);
        if rest.u8() != Some(KIND) {
            return out;
        }
        let Some(round_m) = rest.take(4).and_then(|b| b.try_into().ok()).map(f32::from_le_bytes) else { return out };
        while let Some((every, rows)) = rest.section() {
            let mut rows = Bytes(if every == u8::MAX { &[] } else { rows });
            while !rows.0.is_empty() {
                let Some(row) = self.row(&mut rows, me, along(Some(round_m))) else { return out };
                out.push((row, f32::from(every) / PACE_STEPS));
            }
        }
        out
    }

    fn row(&mut self, b: &mut Bytes, me: [f32; 3], along: (f64, u32)) -> Option<MoveRow> {
        let at = b.u16()?;
        let head = b.varint()?;
        let player_id = head >> 3;
        let mut place = [0u8; 8];
        place[..7].copy_from_slice(b.take(7)?);
        let place = u64::from_le_bytes(place);
        let ground = |from: u32| place >> from & ((1 << ACROSS.1) - 1);
        let look = b.u16()?;
        let (mut vx, mut vz) = (0.0, 0.0);
        if head & 1 != 0 {
            let (speed, way) = (f32::from(b.u8()?) / 10.0, f32::from(b.u8()?) / 256.0 * std::f32::consts::TAU);
            (vx, vz) = (speed * crate::det_math::sin(way), speed * crate::det_math::cos(way));
        }
        let vy = if head & 2 != 0 { f32::from(b.u8()? as i8) / 10.0 } else { 0.0 };
        let more: Value = if head & 4 != 0 {
            let len = b.u8()?;
            serde_json::from_slice(b.take(usize::from(len))?).ok()?
        } else {
            Value::Null
        };
        let clock = self.clocks.entry(player_id).or_insert((at, CLOCK_START_S));
        *clock = (at, clock.1 + f64::from(at.wrapping_sub(clock.0) as i16) / TICKS);
        Some(MoveRow {
            player_id,
            position: [nearest(ground(0), ACROSS, me[0]), nearest(place >> (2 * ACROSS.1), UP, me[1]), nearest(ground(ACROSS.1), along, me[2])],
            rotation: Quat::from_rotation_y(f32::from(look & 0x1FF) / FACING * std::f32::consts::TAU).to_array(),
            velocity: [vx, vy, vz],
            timestamp: clock.1,
            // Through the same clamping readers as everywhere (stance.rs).
            stance: Posture::from_json(more.get("stance")),
            doing: Doing { pitch: ((f32::from(look >> 9) - LEVEL) * PITCH_STEP).to_radians(), ..Doing::from_json(&more, AnchorIds::shipped()) },
        })
    }
}

/// Bytes being read.
struct Bytes<'a>(&'a [u8]);

impl<'a> Bytes<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let (now, rest) = self.0.split_at_checked(n)?;
        self.0 = rest;
        Some(now)
    }
    fn u8(&mut self) -> Option<u8> {
        self.take(1).map(|b| b[0])
    }
    fn u16(&mut self) -> Option<u16> {
        self.take(2).map(|b| u16::from_le_bytes([b[0], b[1]]))
    }
    /// The next pace and the bytes of its rows.
    fn section(&mut self) -> Option<(u8, &'a [u8])> {
        let (every, len) = self.u8().zip(self.u16())?;
        Some((every, self.take(usize::from(len))?))
    }
    /// As [`put_varint`] writes it.
    fn varint(&mut self) -> Option<u64> {
        let mut v = 0u64;
        for i in 0..9 {
            let b = self.u8()?;
            v |= u64::from(b & 0x7F) << (7 * i);
            if b < 0x80 {
                return Some(v);
            }
        }
        None
    }
}

#[cfg(test)]
#[path = "move_row_tests.rs"]
mod tests;
