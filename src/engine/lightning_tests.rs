//! When it flashes, how bright, and that it never flashes too often.

use super::*;
use crate::renderer::flash_guard::{FlashGuard, MOST_IN_A_SECOND};

fn shipped() -> Tuning {
    Tuning::parse(humanity_core::embedded_data::WEATHER_LIGHTNING_RON.as_bytes()).expect("data/weather/lightning.ron")
}

const HERE: Here = Here { up: Vec3::Y, base_m: 1200.0 };

/// THE FILE READS, every storm it names is an event or a weather there is, and a bad one is refused.
#[test]
fn every_storm_it_names_is_one_there_is() {
    let t = shipped();
    use humanity_systems::weather::WeatherCondition as W;
    let own = [W::Clear, W::Cloudy, W::Rain, W::Storm, W::Snow, W::Fog, W::Sandstorm].map(|c| format!("{c:?}").to_lowercase());
    let events = humanity_systems::weather_events::WeatherEventRegistry::from_ron(humanity_core::embedded_data::WEATHER_EVENTS_RON.as_bytes()).expect("events.ron");
    for id in t.storms.keys() {
        assert!(own.contains(id) || events.events.iter().any(|e| e.id == *id), "{id}: no such event or weather");
    }
    let mut w = Weather { condition: W::Storm, ..Default::default() };
    assert_eq!(t.storm(&w), Some(t.storms["storm"]));
    w.event_id = "thunderstorm".into();
    assert_eq!(t.storm(&w), Some(t.storms["thunderstorm"]));
    assert_eq!(t.storm(&Weather { condition: W::Rain, ..Default::default() }), None);
    let text = humanity_core::embedded_data::WEATHER_LIGHTNING_RON;
    for (from, to, why) in [("again_s: (0.45", "again_s: (0.05", "again_s"), ("comes_s: 0.02", "comes_s: 0.0", "above 0"), ("away_m: (500.0", "away_m: (50000.0", "away_m")] {
        assert!(text.contains(from), "{from}");
        assert!(Tuning::parse(text.replace(from, to).as_bytes()).unwrap_err().contains(why), "{to}");
    }
}

/// AS MANY AS THE FILE SAYS, one after the other.
#[test]
fn it_flashes_as_often_as_the_file_says() {
    for a_minute in [4.0_f32, 12.0] {
        let mut dice = Dice(5);
        let waits: Vec<f32> = (0..20_000).map(|_| Lightning::next(a_minute, &mut dice)).collect();
        let mean = waits.iter().sum::<f32>() / waits.len() as f32;
        assert!((mean * a_minute / 60.0 - 1.0).abs() < 0.03, "one every {mean} s for {a_minute} a minute");
        assert!(waits.iter().all(|w| *w >= 1.5));
    }
}

/// A STROKE GIVES THE LIGHT IT HAS, whatever the frames are, and is over.
#[test]
fn a_stroke_gives_all_its_light() {
    let s = Stroke { at_s: 0.3, comes_s: 0.02, goes_s: 0.16, light: 2.0e8, seen: None };
    let step = 1.0 / 4000.0;
    let all: f64 = (0..12_000).map(|i| f64::from(s.lumens(i as f32 * step)) * f64::from(step)).sum();
    assert!((all / 2.0e8 - 1.0).abs() < 0.01, "{all} lumen seconds");
    assert!(s.lumens(0.29) == 0.0 && !s.over(0.5) && s.over(1.3));
}

/// NO SECOND HOLDS A FOURTH FLASH in ten minutes of the worst storm the file may ask for, whatever else asks the guard;
/// and what the guard forbids is dark.
#[test]
fn a_storm_keeps_to_the_flash_limit() {
    let t = Tuning { again: 1.0, ..shipped() };
    let mut dice = Dice(11);
    let mut guard = FlashGuard::new();
    let (mut now, dt) = (0.0_f64, 1.0 / 60.0);
    let (mut flash, mut wait) = (None::<Flashing>, 0.0_f32);
    let (mut last, mut low, mut rises) = (0.0_f32, 0.0_f32, Vec::<f64>::new());
    let mut lit = 0;
    for frame in 0..36_000 {
        now += f64::from(dt);
        // Something else that flashes, now and then.
        if frame % 47 == 0 {
            guard.ask(now);
        }
        wait -= dt;
        if flash.is_none() && wait <= 0.0 {
            flash = Some(Flashing::new(&t, HERE, Vec3::X, 2000.0, true, false, &mut dice));
            wait = Lightning::next(60.0, &mut dice);
        }
        if let Some(f) = &mut flash {
            f.step(dt, false, &mut |ask| guard.answer(now, ask));
        }
        let light = flash.as_ref().map_or(0.0, Flashing::lumens);
        flash = flash.filter(|f| !f.over());
        low = low.min(light);
        // A tenth brighter than it had come down to: a flash.
        if light > last && light > low * 1.1 + 1.0e6 {
            if rises.last().is_none_or(|r| now - r > 0.1) {
                rises.push(now);
            }
            low = f32::INFINITY;
            lit += 1;
        }
        if light < last {
            low = light;
        }
        last = light;
    }
    let worst = rises.iter().map(|t| rises.iter().filter(|u| **u >= *t && **u < t + 1.0).count()).max().unwrap_or(0);
    assert!(worst <= MOST_IN_A_SECOND, "{worst} flashes in one second");
    assert!(lit > 200, "a storm that hardly flashes: {lit}");
    let mut f = Flashing::new(&t, HERE, Vec3::X, 2000.0, true, false, &mut dice);
    f.step(0.03, false, &mut |_| None);
    assert_eq!(f.lumens(), 0.0, "the guard said no");
}

/// WITH REDUCE MOTION the cloud swells: no frame is much brighter than the last, and there is no bolt.
#[test]
fn with_reduce_motion_it_only_swells() {
    let t = shipped();
    let bright = |still: bool| {
        let mut f = Flashing::new(&t, HERE, Vec3::X, 3000.0, true, still, &mut Dice(3));
        let mut out = Vec::new();
        for _ in 0..240 {
            f.step(1.0 / 60.0, still, &mut |ask| match ask { Ask::New { .. } => Some(1), Ask::GoesOn(y) => Some(y) });
            assert!(f.now(&t, Vec3::ZERO, 1.0, still).is_none_or(|n| n.strips.is_empty() == still));
            out.push(f.lumens());
        }
        out
    };
    let steepest = |b: &[f32]| b.windows(2).map(|w| w[1] - w[0]).fold(0.0, f32::max);
    let (still, plain) = (bright(true), bright(false));
    assert!(steepest(&still) * 50.0 < steepest(&plain), "{} beside {}", steepest(&still), steepest(&plain));
    assert!(still.iter().any(|v| *v > 0.0));
}

/// ITS LIGHT IS THAT OF SO MANY LUMENS that far off, and never more than an eye used to the dark is spared.
#[test]
fn a_page_is_lit_as_far_as_it_is_and_never_too_much() {
    let t = shipped();
    for away in [600.0_f32, 5000.0] {
        let mut f = Flashing::new(&t, HERE, Vec3::X, away, true, false, &mut Dice(9));
        f.held = true;
        let lumens = f.lumens();
        let page = |now: &Flash| now.power / now.at.length_squared();
        let day = f.now(&t, Vec3::ZERO, 1.0, false).unwrap();
        let lux = page(&day) * std::f32::consts::PI * LUX_PER_UNIT;
        let by_hand = lumens / (4.0 * std::f32::consts::PI * day.at.length_squared());
        assert!((lux / by_hand - 1.0).abs() < 1.0e-3, "{lux} lux, {by_hand} by hand");
        let night = f.now(&t, Vec3::ZERO, 50_000.0, false).unwrap();
        let shown = page(&night) * 50_000.0;
        assert!((shown / t.at_most - 1.0).abs() < 1.0e-3 || shown < t.at_most, "{shown} on a page by night");
        // The bolt and its arms leave the cloud together with its light.
        assert_eq!(day.strips.len(), f.bolt.len());
        assert!(day.strips[0].light > 3.0 * day.strips[1].light);
        assert!(day.strips[0].points[0].y > 1200.0 && day.strips[0].points.last().unwrap().y < 0.0);
    }
}

/// THE DEVELOPER'S WORDS for it.
#[test]
fn the_request_says_what_it_means() {
    assert_eq!(Pin::parse("auto"), Pin::Auto);
    assert_eq!(Pin::parse("off"), Pin::Off);
    assert_eq!(Pin::parse("bolt 800 -20"), Pin::One(800.0, -20.0, true, false));
    assert_eq!(Pin::parse("hold:cloud:4000"), Pin::One(4000.0, 0.0, false, true));
    assert_eq!(Pin::parse("hold bolt"), Pin::One(1500.0, 0.0, true, true));
}
