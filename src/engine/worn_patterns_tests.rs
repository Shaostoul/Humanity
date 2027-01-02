use super::*;

fn repo_data() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn worn(pattern: &str) -> Worn {
    Worn { pattern: pattern.into(), ..Worn::default() }
}

fn read() -> (std::path::PathBuf, humanity_animation::CharacterLibrary) {
    let data = repo_data();
    let lib = crate::engine::animation::read_library(&data).unwrap();
    (data, lib)
}

/// ONE PICTURE FOR ALL WHO WEAR THE SAME, and one painted at a time for somebody who pulls a slider: what they ask for meanwhile waits, and they
/// keep what they are seen in until the new one is there; then nobody else being seen in the old one, its slot is free. Trousers are none of ours.
#[test]
fn one_picture_for_all_who_wear_the_same() {
    let (data, lib) = read();
    let look = lib.look.as_ref().unwrap();
    let g = look.garment("swimsuit").unwrap();
    let mut it = WornPatterns::default();
    let (a, b) = (FigureKey::Me, FigureKey::Player(7));
    let one = it.ask(&data, look, a, g, &worn("waves"), 1.0, |_| false).expect("a picture");
    assert!(!one.anew && one.before.is_none());
    assert_eq!(it.seen_in(a, one.job.key), None);
    let two = it.ask(&data, look, b, g, &worn("waves"), 1.0, |_| false).unwrap();
    assert_eq!(two.job.key, one.job.key, "the same for both");
    assert_eq!(it.seen_in(b, two.job.key), None);
    // One of them pulls the size along.
    let larger = |size: f32| Worn { size, ..worn("waves") };
    let three = it.ask(&data, look, a, g, &larger(1.1), 2.0, |_| false).unwrap();
    assert!(three.job.key != one.job.key && three.before == Some(one.job.key));
    let wait = it.ask(&data, look, a, g, &larger(1.2), 2.1, |k| k == three.job.key).unwrap();
    assert_eq!((wait.job.key, wait.before), (three.job.key, Some(one.job.key)), "one at a time");
    assert_eq!(it.seen_in(a, three.job.key), None, "the other is still seen in the first");
    let last = it.ask(&data, look, a, g, &larger(1.2), 2.2, |_| false).unwrap();
    assert!(last.job.key != three.job.key);
    assert_eq!(it.seen_in(a, last.job.key), Some(three.job.key), "nobody is seen in that one any more");
    // Plain cloth has its color at once from the garment's own picture, and nothing before it.
    assert_eq!(it.ask(&data, look, a, g, &worn(PLAIN), 3.0, |_| false).unwrap().before, None);
    // As many as there can be, each another: a place nobody is seen in is taken again, the one longest unused first.
    for n in 0..60u16 {
        let many = it.ask(&data, look, a, g, &Worn { number: n + 1, ..worn("tiles") }, 4.0 + f32::from(n), |_| false).unwrap();
        it.seen_in(a, many.job.key);
        assert!(many.job.key < FIRST + MOST);
    }
    assert_eq!(it.ask(&data, look, b, g, &worn("waves"), 90.0, |_| false).unwrap().job.key, one.job.key, "theirs was left alone");
    let trousers = look.garments.iter().position(|x| x.def.kind == humanity_animation::GarmentKind::Clothes && !x.def.tags.iter().any(|t| t == "skin_tight")).unwrap();
    assert!(it.ask(&data, look, a, trousers, &worn("waves"), 91.0, |_| false).is_none());
}

/// A PICTURE PAINTED HERE FILLS A SLOT AS A FILE'S DOES, level by level, on a card that reads BC7 and on one that does not; both show the same, and
/// its far color is its mean.
#[test]
fn a_painted_picture_fills_a_slot() {
    let (data, lib) = read();
    let look = lib.look.as_ref().unwrap();
    for (of, pattern) in [("swimsuit", "fleet_kit"), ("swim_shorts", "leaves")] {
        let g = look.garment(of).unwrap();
        let mut it = WornPatterns::default();
        let job = it.ask(&data, look, FigureKey::Me, g, &worn(pattern), 0.0, |_| false).unwrap().job;
        let (packed, plain) = (job.paint(256, true), job.paint(256, false));
        for (made, compressed) in [(&packed, true), (&plain, false)] {
            assert_eq!(made.class, SlotClass::for_half(256, compressed));
            assert_eq!(made.levels.len(), made.class.levels as usize);
            for (l, level) in made.levels.iter().enumerate() {
                let (w, h) = (made.class.width >> l, made.class.height >> l);
                let bytes = if compressed { crate::renderer::bc7::level_bytes(w, h) } else { (w * h * 4) as usize };
                assert_eq!(level.len(), bytes, "{pattern}: level {l}, {w} by {h}");
            }
        }
        for l in 0..packed.levels.len() {
            let read = crate::renderer::bc7::decode_level(&packed.levels[l], packed.class.width >> l, packed.class.height >> l).unwrap();
            let off = read.iter().zip(&plain.levels[l]).map(|(a, b)| f32::from(a.abs_diff(*b))).sum::<f32>() / read.len() as f32;
            assert!(off < 3.0, "{pattern}: level {l} is {off} of 255 off");
        }
        let t0 = std::time::Instant::now();
        job.paint(1024, true);
        eprintln!("{pattern} at 1024 dots a side: {:.0} ms", t0.elapsed().as_secs_f32() * 1000.0);
        let far = it.afar(&data, look, &worn(pattern));
        assert!(far.iter().all(|x| (0.0..1.0).contains(x)) && far == it.afar(&data, look, &worn(pattern)));
    }
}

/// THE PAGE IS GIVEN EVERY PATTERN CLOTH CAN BE MADE OF, plain first and the fleet's after it, each with its colors and its picture; and one that is
/// worn in other colors is shown in those, the others staying as they are.
#[test]
fn the_page_is_given_every_pattern() {
    let (data, lib) = read();
    let look = lib.look.as_ref().unwrap();
    for body in ["female", "male"] {
        let mut it = WornPatterns::default();
        let mut get = |as_worn: &std::collections::BTreeMap<String, Worn>| {
            (0..600).find_map(|n| {
                std::thread::sleep(std::time::Duration::from_millis(if n == 0 { 0 } else { 100 }));
                it.choices(&data, look, body, as_worn)
            })
        };
        let there_are = get(&Default::default()).expect("they are painted within a minute");
        assert_eq!(there_are[0].name, PLAIN);
        assert!(there_are[1].name.starts_with("fleet") && there_are.len() > 9, "{:?}", there_are.iter().map(|c| &c.name).collect::<Vec<_>>());
        assert!(there_are.iter().all(|c| !c.colors.is_empty() && c.picture.resolution() == [TILE_PX; 2]));
        let red = Worn { pattern: "waves".into(), colors: vec!["#c01818".into()], ..Worn::default() };
        let as_worn: std::collections::BTreeMap<String, Worn> = [("waves".to_string(), red.clone())].into();
        let after = get(&as_worn).expect("painted again");
        for (a, b) in there_are.iter().zip(after.iter()) {
            assert_eq!(a.name, b.name);
            assert_eq!((a.picture == b.picture, a.shown == b.shown), (a.name != "waves", a.name != "waves"), "{}", a.name);
        }
        assert!(after.iter().any(|c| c.shown == red));
        assert!(it.choices(&data, look, body, &as_worn).is_none(), "once");
    }
}
