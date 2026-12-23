//! The effects' pictures: read from the folder, a bad one left out, halved without a rim.

use super::*;

fn data() -> std::path::PathBuf {
    Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

/// EVERY SHIPPED PICTURE READS, each with pages of its own that follow one another, and a name there
/// is no picture of is the soft dot, never a hole or somebody else's picture.
/// Seen red 2026-12-23 with the pictures under other names: one frame for eight.
#[test]
fn every_shipped_picture_is_there() {
    let p = Pictures::read(&data());
    let files = std::fs::read_dir(data().join(DIR)).unwrap().flatten().filter(|f| f.path().extension().is_some_and(|e| e == "png")).count();
    assert_eq!(p.names().count(), files);
    let mut next = 1;
    for n in p.names() {
        let (first, pages) = p.find(n);
        assert_eq!(first, next, "{n}");
        assert!(pages >= 1);
        next += pages;
    }
    assert_eq!(next as usize, p.pages.len());
    assert!(p.pages.iter().all(|t| t.len() == (SIDE * SIDE * 4) as usize));
    assert_eq!(p.find("flame").1, 8, "it plays");
    assert_eq!((p.find("no such"), p.has("no such"), p.has("")), ((0, 1), false, true));
}

/// A PICTURE THAT IS NOT A ROW OF SQUARES IS LEFT OUT, and so is a file that is no picture; the good
/// one beside them is there, brought to size.
/// Seen red 2026-12-23 with one that is no row of squares taken: "odd" was among them.
#[test]
fn a_picture_that_does_not_fit_is_left_out() {
    let dir = std::env::temp_dir().join(format!("hos-pictures-{}", std::process::id()));
    std::fs::create_dir_all(dir.join(DIR)).unwrap();
    let save = |name: &str, w, h| image::RgbaImage::from_pixel(w, h, image::Rgba([9, 8, 7, 255])).save(dir.join(DIR).join(name)).unwrap();
    save("good.png", 96, 32);
    save("odd.png", 50, 32);
    std::fs::write(dir.join(DIR).join("not.png"), "hello").unwrap();
    let p = Pictures::read(&dir);
    assert_eq!(p.names().collect::<Vec<_>>(), ["good"]);
    assert_eq!(p.find("good"), (1, 3));
    assert_eq!(p.pages[1].len(), (SIDE * SIDE * 4) as usize);
    let _ = std::fs::remove_dir_all(&dir);
}

/// THE SMALLER COPIES GROW NO DARK RIM: a white texel beside three that are black and see-through
/// halves to white, a quarter as solid.
/// Seen red 2026-12-23 with what cannot be seen counted into the colour: 63 for 255.
#[test]
fn a_smaller_copy_keeps_the_colour_of_what_is_there() {
    let two = [[255, 255, 255, 255], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]].concat();
    assert_eq!(halved(&two, 2), [255, 255, 255, 63]);
    assert_eq!(halved(&[1, 2, 3, 4], 1), [1, 2, 3, 4], "the last size stays");
}
