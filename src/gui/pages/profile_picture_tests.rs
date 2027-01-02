//! A picture of your own on your profile: what is sent, and where it lands.

use super::*;

/// A file of `w` by `h` pixels in `dir`, by the kind its name says.
fn file(dir: &Path, name: &str, w: u32, h: u32) -> std::path::PathBuf {
    let path = dir.join(name);
    image::DynamicImage::ImageRgb8(image::RgbImage::from_fn(w, h, |x, y| image::Rgb([x as u8, y as u8, 90]))).save(&path).unwrap();
    path
}

/// A camera's photo goes at most 512 across with its shape kept, a small one is made anew too (so nothing hidden in
/// it goes), neither under its own name; and a file that is no picture is refused in words.
#[test]
fn a_picture_goes_small_and_without_its_name() {
    let dir = std::env::temp_dir().join(format!("hos_profile_picture_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for (name, w, h, want) in [("Our holiday.jpg", 2000, 1000, (512, 256)), ("me at work.png", 40, 60, (40, 60))] {
        let p = small(&file(&dir, name, w, h)).expect(name);
        assert_eq!((p.width, p.height), want, "{name}");
        assert_eq!(p.name, "picture.jpg", "{name}");
    }
    let no_picture = dir.join("letter.png");
    std::fs::write(&no_picture, b"Dear Ann, this is no picture at all.").unwrap();
    assert_eq!(small(&no_picture).unwrap_err(), t("profile.picture_unreadable"));
    std::fs::remove_dir_all(&dir).unwrap();
}

/// One that has arrived stands in the picture's box, for Save to send; one that did not leaves the box as it was and
/// says why.
#[test]
fn what_arrives_stands_in_the_box() {
    let (ctx, theme) = (egui::Context::default(), Theme::default());
    let mut state = GuiState::default();
    for (answer, well, holds) in [
        (Ok("https://here.example/uploads/1_picture.jpg".to_string()), true, "https://here.example/uploads/1_picture.jpg"),
        (Err("The server is full.".to_string()), false, "https://here.example/uploads/1_picture.jpg"),
    ] {
        let (tx, rx) = channel();
        state.profile.picture.sending = Some(rx);
        step(&ctx, &theme, &mut state);
        assert!(state.profile.picture.sending.is_some() && state.profile.picture.note.is_none(), "still on its way");
        tx.send(answer).unwrap();
        step(&ctx, &theme, &mut state);
        assert_eq!(state.profile.profile_network_avatar, holds);
        assert!(state.profile.picture.sending.is_none());
        assert_eq!(state.profile.picture.note.take().map(|n| n.0), Some(well));
    }
}
