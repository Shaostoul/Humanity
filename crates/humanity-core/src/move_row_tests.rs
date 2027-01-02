//! Movement in few bytes (move_row.rs): what is kept, what is not, and that both languages say the same.

use super::*;
use crate::stance::{Act, Stance};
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

/// `rows` as somebody at `me` reads them, sent as one message.
fn read_back(rows: &[MoveRow], me: [f32; 3]) -> Vec<MoveRow> {
    read_on_a_ring(rows, me, None)
}

fn read_on_a_ring(rows: &[MoveRow], me: [f32; 3], round_m: Option<f32>) -> Vec<MoveRow> {
    let bytes = message(round_m, &[(0.0, rows.iter().flat_map(|r| r.pack(round_m)).collect())]).expect("rows to tell");
    Reader::default().read(&bytes, me).into_iter().map(|(row, _)| row).collect()
}

/// The largest difference of two lists of numbers.
fn off(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max)
}

/// THE SCRIPTS READ AND WRITE THE SAME BYTES: the example both are held to.
#[test]
fn the_scripts_and_the_app_agree_on_every_byte() {
    let shown: Value = serde_json::from_str(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/tests/fixtures/move_rows.json"))).unwrap();
    let nums = |v: &Value| v.as_array().unwrap().iter().map(|n| n.as_f64().unwrap() as f32).collect::<Vec<f32>>();
    let hex = shown["hex"].as_str().unwrap();
    // text-cut-ok: two hex digits at a time, all ASCII
    let bytes: Vec<u8> = (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap()).collect();
    let round_m = shown["round_m"].as_f64().map(|r| r as f32);
    let mut paces = Vec::new();
    let mut said = Vec::new();
    for pace in shown["paces"].as_array().unwrap() {
        let every = pace["every_s"].as_f64().unwrap() as f32;
        let mut rows = Vec::new();
        for r in pace["rows"].as_array().unwrap() {
            let mut doing = Doing::from_json(r, AnchorIds::shipped());
            doing.pitch = (r["pitch"].as_f64().unwrap_or(0.0) as f32).to_radians();
            let row = MoveRow {
                player_id: r["player_id"].as_u64().unwrap(),
                position: nums(&r["position"]).try_into().unwrap(),
                rotation: nums(&r["rotation"]).try_into().unwrap(),
                velocity: nums(&r["velocity"]).try_into().unwrap(),
                timestamp: r["timestamp"].as_f64().unwrap(),
                stance: Posture::from_json(r.get("stance")),
                doing,
            };
            rows.extend(row.pack(round_m));
            said.push((row, every));
        }
        paces.push((every, rows));
    }
    let out: Vec<u64> = shown["crowded_out"].as_array().unwrap().iter().filter_map(Value::as_u64).collect();
    let mut ids = Vec::new();
    out.iter().for_each(|id| put_varint(&mut ids, *id));
    paces.push((CROWDED_OUT_S, ids));
    assert_eq!(message(round_m, &paces).as_ref(), Some(&bytes), "written");
    assert_eq!(crowded_out(&bytes), out);
    let got = Reader::default().read(&bytes, nums(&shown["me"]).try_into().unwrap());
    assert_eq!(got.len(), said.len());
    for ((got, got_every), (row, every)) in got.iter().zip(&said) {
        assert_eq!((got.player_id, got.stance, &got.doing.act, *got_every), (row.player_id, row.stance, &row.doing.act, *every));
        assert!(off(&got.position, &row.position) <= 0.005, "{got:?} for {row:?}");
        assert!((got.doing.pitch - row.doing.pitch).abs() < 0.001, "{got:?} for {row:?}");
    }
}

/// WHAT A ROW KEEPS: a place to 2 mm, a clock to a tenth of a millisecond, a speed to 5 cm a second and its way to
/// 0.8 of a degree, a facing to 0.4 and a pitch to 0.8 of a degree; in 14 bytes for somebody who walks.
#[test]
fn a_row_is_short_and_says_where_somebody_is_and_goes() {
    let sent = walking();
    assert_eq!((sent.pack(None).len(), MoveRow { velocity: [0.0; 3], ..sent.clone() }.pack(None).len()), (14, 12));
    let me = [100.0, 2.0, 0.0];
    let turns = (0..24).map(|n| {
        let (sin, cos) = (n as f32 * 0.55).sin_cos();
        let doing = Doing { pitch: (n as f32 * 7.0 - 80.0).to_radians(), act: None };
        let (x, y, z) = (53.4567 + n as f32 * 14.111, 1.7 + n as f32 * 3.03, -40.0 - n as f32 * 9.77);
        MoveRow { position: [x, y, z], rotation: [0.0, (n as f32 * 0.275).sin(), 0.0, (n as f32 * 0.275).cos()], velocity: [sin * 7.3, 1.26, cos * 7.3], doing, ..walking() }
    });
    for row in turns {
        let got = &read_back(std::slice::from_ref(&row), me)[0];
        assert!(off(&got.position, &row.position) <= 0.0021, "{got:?} for {row:?}");
        let facing = Quat::from_array(got.rotation).angle_between(Quat::from_array(row.rotation).normalize());
        assert!(facing.to_degrees() <= 0.4, "{} degrees: {got:?} for {row:?}", facing.to_degrees());
        assert!(off(&got.velocity, &row.velocity) <= 0.13, "{got:?} for {row:?}");
        assert!((got.doing.pitch - row.doing.pitch).to_degrees().abs() <= 0.76, "{got:?} for {row:?}");
    }
    // And what is more than a place: how they stand and what they use.
    let sitting = MoveRow {
        stance: Posture { stance: Stance::Crouch, airborne: true },
        doing: Doing { pitch: 0.0, act: Some(Act { anchor: "chair_seat".into(), phase: 1 }) },
        ..walking()
    };
    let got = &read_back(std::slice::from_ref(&sitting), me)[0];
    assert_eq!((got.stance, &got.doing), (sitting.stance, &sitting.doing));
}

/// A PLACE COMES ROUND EVERY 1,024 M, and read by anybody a row may be sent to it is the right one of them, with a
/// hundred metres to spare for a reader who is not where the server has them.
#[test]
fn a_place_is_the_one_nearest_to_the_reader() {
    for at in [-1900.0, -512.0, 0.0, 511.9, 3000.25] {
        let row = MoveRow { position: [at, at / 2.0, -at], ..walking() };
        for away in [-MOST_AWAY_M - 100.0, 0.0, MOST_AWAY_M + 100.0] {
            let me = [at + away, at / 2.0 - away, -at + away];
            let got = read_back(std::slice::from_ref(&row), me)[0].position;
            assert!(off(&got, &row.position) <= 0.0021, "{got:?} for {:?}, read at {me:?}", row.position);
        }
    }
}

/// HALF WAY ROUND A RING THE NUMBERS START AGAIN (round_the_ring.rs), and whoever walks near that line sees everybody
/// near them on either side of it where they are, on a ring of any size. The ring of the seed ship is not a whole
/// number of 1,024 m round, so without its own steps somebody 2 m away over the line was drawn hundreds of metres off.
#[test]
fn somebody_over_the_line_half_way_round_is_read_beside_the_reader() {
    use crate::round_the_ring::counted_near;
    for round in [14_363.982_f32, 14_364.0, 1_500.0, 1_024.0, 900.0] {
        let half = round / 2.0;
        for (theirs, mine) in [(1.0 - half, half - 1.0), (half - 0.25, 90.0 - half), (300.0 - half, half - 20.0), (12.0, -30.0)] {
            let row = MoveRow { position: [5.0, 1.7, theirs], ..walking() };
            let me = [0.0, 1.7, mine];
            let got = read_on_a_ring(std::slice::from_ref(&row), me, Some(round))[0].position;
            let want = counted_near(row.position.into(), me.into(), Some(round)).to_array();
            assert!(off(&got, &want) <= 0.003, "{got:?} for {want:?}, {round} m round, read at {me:?}");
        }
    }
    // A number of metres round that no ring has is no ring, and never a place that is no number.
    for odd in [f32::NAN, f32::INFINITY, -5.0, 0.0, 1e-30] {
        assert!(off(&read_on_a_ring(&[walking()], [0.0; 3], Some(odd))[0].position, &walking().position) <= 0.0021, "{odd}");
    }
}

/// A CLOCK COMES ROUND EVERY 13 SECONDS, and the reader counts on: 100 s of steps, each as long as it was. Two people's
/// clocks are their own.
#[test]
fn a_clock_goes_on_past_where_it_comes_round() {
    let mut reader = Reader::default();
    let mut stamps = Vec::new();
    for n in 0..1500 {
        let at = 40.0 + n as f64 / 15.0;
        let rows = [MoveRow { timestamp: at, ..walking() }, MoveRow { player_id: 9, timestamp: 7.0 + at * 1.001, ..walking() }];
        let got = reader.read(&message(None, &[(0.0, rows.iter().flat_map(|r| r.pack(None)).collect())]).unwrap(), [0.0; 3]);
        stamps.push((got[0].0.timestamp, got[1].0.timestamp));
    }
    assert!(stamps[0].0 > 0.0, "0 means no clock at all");
    for (n, w) in stamps.windows(2).enumerate() {
        assert!((w[1].0 - w[0].0 - 1.0 / 15.0).abs() < 0.0003, "step {n}: {w:?}");
    }
    let last = stamps[1499];
    assert!((last.0 - stamps[0].0 - 1499.0 / 15.0).abs() < 0.001 && (last.1 - stamps[0].1 - 1.001 * 1499.0 / 15.0).abs() < 0.001, "{last:?}");
}

/// Whatever a sender put in the fields the relay does not judge, everyone near them gets a row that reads, and a
/// message that is cut short or no message at all gives what came before the fault and never a panic.
#[test]
fn nothing_a_sender_makes_up_breaks_a_message() {
    let odd = MoveRow { rotation: [f32::INFINITY, f32::NAN, -0.0, 9.0], velocity: [f32::MAX, f32::NEG_INFINITY, 0.0], timestamp: 1e300, ..walking() };
    let nan = MoveRow { timestamp: f64::NAN, velocity: [f32::NAN; 3], position: [f32::NAN, f32::INFINITY, 1e30], ..walking() };
    let got = read_back(&[odd, nan, walking()], [50.0, 0.0, 0.0]);
    assert_eq!(got.len(), 3);
    assert_eq!(got[0].rotation, [0.0, 0.0, 0.0, 1.0]);
    assert!(got.iter().all(|r| r.position.iter().chain(&r.velocity).chain(&r.rotation).all(|v| v.is_finite())), "{got:?}");
    assert!(off(&got[2].position, &walking().position) <= 0.0021, "the row after it");

    let whole = message(None, &[(0.0, [walking().pack(None), walking().pack(None)].concat()), (0.5, walking().pack(None))]).unwrap();
    for cut in 0..=whole.len() {
        assert!(Reader::default().read(&whole[..cut], [0.0; 3]).len() <= 3);
    }
    let mut x = 1u32;
    for _ in 0..2000 {
        let made_up: Vec<u8> = (0..40).map(|_| { x = x.wrapping_mul(1_103_515_245).wrapping_add(12_345); (x >> 16) as u8 }).collect();
        Reader::default().read(&[&[KIND], &made_up[..]].concat(), [0.0; 3]);
    }
    assert!(Reader::default().read(&[1, 2, 3], [0.0; 3]).is_empty(), "an attack's pictures are not these");
    assert_eq!(message(None, &[(0.0, Vec::new())]), None, "nothing to tell is no message");
}

#[test]
fn standing_still_is_told_from_moving_by_everything_but_the_time() {
    let a = walking();
    let later = MoveRow { timestamp: 104.0, ..a.clone() };
    assert!(same_but_time(&later.pack(None), &a.pack(None)));
    assert!(!same_but_time(&MoveRow { rotation: [0.0, 0.8, 0.0, 0.6], ..a.clone() }.pack(None), &a.pack(None)), "turning on the spot is not still");
    let crouching = MoveRow { stance: Posture::from_json(Some(&json!(1))), ..a.clone() };
    assert!(!same_but_time(&crouching.pack(None), &a.pack(None)), "nor is crouching down");
}

/// Who was crowded out is said beside the rows, and neither is read for the other; a cut message says those before the cut.
#[test]
fn the_crowded_out_stand_beside_the_rows() {
    let out = [5u64, 300, 70_000];
    let mut ids = Vec::new();
    out.iter().for_each(|id| put_varint(&mut ids, *id));
    let bytes = message(None, &[(0.0, walking().pack(None)), (CROWDED_OUT_S, ids), (0.5, MoveRow { player_id: 9, ..walking() }.pack(None))]).unwrap();
    assert_eq!(crowded_out(&bytes), out);
    let rows: Vec<u64> = Reader::default().read(&bytes, walking().position).iter().map(|(r, _)| r.player_id).collect();
    assert_eq!(rows, [12, 9]);
    assert!(crowded_out(&[1, 2, 3]).is_empty(), "an attack's pictures");
    let alone = message(None, &[(CROWDED_OUT_S, vec![5, 0x80])]).unwrap();
    assert_eq!(crowded_out(&alone), [5]);
    assert!(crowded_out(&alone[..alone.len() - 1]).is_empty());
}
