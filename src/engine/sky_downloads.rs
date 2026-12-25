//! THE SKY'S DOWNLOADS (Settings > Graphics > Light and sky): the larger star catalogues and the sharper
//! Milky Way glow. The page sets a request; this, once a frame, fetches the file on a thread of its own
//! and says when it is there, or takes one away.
//!
//! Each is fetched as every file of ours is (`map_packs::fetch::fetch_pack`, 2026-12-23): it goes on where
//! it stopped after a break, and only a file whose SHA-256 is the published one is put where the sky
//! reads it. Until then this file held two copies of one download that began again from nothing, checked
//! the catalogues by their first eight letters and the glow by unpacking the whole picture, half a minute
//! of a processor core.

use std::path::Path;
use std::sync::{Arc, Mutex};

use crate::gui::areas::world::SkyDownload;
use crate::gui::GuiState;
use crate::map_packs::catalog::MapPack;
use crate::map_packs::fetch::{fetch_pack, Refusal};
use crate::renderer::stars::{StarCatalogTier, GALAXY_GLOW_ULTRA_BYTES, GALAXY_GLOW_ULTRA_FILE, GALAXY_GLOW_ULTRA_SHA256, GALAXY_GLOW_ULTRA_URL};
use humanity_core::i18n::{t, tf};

/// A download's bytes so far, its bytes in all and where it is, read by the page.
type Handle = Arc<Mutex<(u64, u64, SkyDownload)>>;

/// A star catalogue as the file that is fetched.
fn catalogue(tier: StarCatalogTier) -> MapPack {
    MapPack { file: tier.filename().to_string(), bytes: tier.download_bytes(), sha256: tier.sha256().to_string() }
}

/// The sharper glow picture as the file that is fetched.
fn glow() -> MapPack {
    MapPack { file: GALAXY_GLOW_ULTRA_FILE.to_string(), bytes: GALAXY_GLOW_ULTRA_BYTES, sha256: GALAXY_GLOW_ULTRA_SHA256.to_string() }
}

/// Fetch `file` from `url` into the data folder, on a thread of its own.
fn start(file: MapPack, url: &str, data_dir: &Path) -> Handle {
    let handle: Handle = Arc::new(Mutex::new((0, file.bytes, SkyDownload::Connecting)));
    let (said, urls, dir) = (handle.clone(), vec![url.to_string()], data_dir.to_path_buf());
    // Says where it is, and answers whether to go on.
    let say = move |held: u64, stage: SkyDownload| {
        said.lock().map_or(true, |mut g| {
            let go_on = g.2 != SkyDownload::Stopping;
            g.0 = held;
            if go_on {
                g.2 = stage;
            }
            go_on
        })
    };
    log::info!("[Sky] downloading {} ({} bytes) from {url}", file.file, file.bytes);
    let last = handle.clone();
    std::thread::spawn(move || {
        let end = fetch_pack(&file, &urls, &dir, &mut |held| say(held, if held < file.bytes { SkyDownload::Downloading } else { SkyDownload::Verifying }));
        match &end {
            Ok(()) => log::info!("[Sky] {} is in place, the published file", file.file),
            Err(e) => log::warn!("[Sky] {} did not arrive: {e:?}", file.file),
        }
        if let Ok(mut g) = last.lock() {
            g.2 = end.map_or_else(ended, |()| SkyDownload::Done);
        }
    });
    handle
}

/// How a file that did not arrive ended.
fn ended(why: Refusal) -> SkyDownload {
    match why {
        Refusal::Stopped => SkyDownload::Failed(t("graphics.sky_download.why_stopped").to_string()),
        Refusal::Network(e) => SkyDownload::Failed(e),
        Refusal::NotTheListedPack(_) => SkyDownload::NotThePublished,
        Refusal::Disk(e) => SkyDownload::Failed(tf("graphics.sky_download.why_write", &[("error", &e)])),
    }
}

/// The size of `file` in the data folder; None when it is not there.
pub(crate) fn installed(data_dir: &Path, file: &str) -> Option<u64> {
    std::fs::metadata(data_dir.join(file)).ok().map(|m| m.len())
}

fn stage(handle: &Handle) -> SkyDownload {
    handle.lock().map_or(SkyDownload::Connecting, |g| g.2.clone())
}

/// Take `file` away; false when it could not be.
fn remove(data_dir: &Path, file: &str) -> bool {
    let removed = std::fs::remove_file(data_dir.join(file));
    match &removed {
        Ok(()) => log::info!("[Sky] {file} was removed; the next smaller one is drawn from the next world entry"),
        Err(e) => log::warn!("[Sky] could not remove {file}: {e}"),
    }
    removed.is_ok()
}

/// The frame step: start what the page asked for, take away what it asked to remove, and notice what has
/// arrived. A download that failed stays on the page until it is asked for again.
pub(crate) fn tick(gui: &mut GuiState, data_dir: &Path) {
    if let Some(tier) = gui.world.star_catalog_download.take() {
        if gui.world.star_catalog_dl.as_ref().is_none_or(|(_, h)| stage(h).failed()) {
            gui.world.star_catalog_dl = Some((tier, start(catalogue(tier), tier.url(), data_dir)));
        }
    }
    if let Some(tier) = gui.world.star_catalog_remove.take() {
        if remove(data_dir, tier.filename()) {
            gui.world.star_catalog_installed[tier.index()] = None;
        }
    }
    if let Some(tier) = gui.world.star_catalog_dl.as_ref().filter(|(_, h)| stage(h) == SkyDownload::Done).map(|(t, _)| *t) {
        gui.world.star_catalog_dl = None;
        gui.world.star_catalog_installed[tier.index()] = installed(data_dir, tier.filename());
    }

    if let Some(asked) = gui.world.galaxy_glow_download.take() {
        if gui.world.galaxy_glow_dl.as_ref().is_none_or(|(_, h)| stage(h).failed()) {
            gui.world.galaxy_glow_dl = Some((asked, start(glow(), GALAXY_GLOW_ULTRA_URL, data_dir)));
        }
    }
    if std::mem::take(&mut gui.world.galaxy_glow_remove) && remove(data_dir, GALAXY_GLOW_ULTRA_FILE) {
        gui.world.galaxy_glow_installed = None;
        // Back to the picture that is there.
        glow_tier(gui, "standard");
    }
    if let Some(asked) = gui.world.galaxy_glow_dl.as_ref().filter(|(_, h)| stage(h) == SkyDownload::Done).map(|(a, _)| *a) {
        gui.world.galaxy_glow_dl = None;
        gui.world.galaxy_glow_installed = installed(data_dir, GALAXY_GLOW_ULTRA_FILE);
        // Somebody who pressed Download wants to see it; one that came by itself changes nothing they chose.
        if gui.world.galaxy_glow_installed.is_some() && asked {
            glow_tier(gui, "ultra");
        }
    }
}

/// Draw the glow at `tier` from now on. While Everything at its best sets it, it stays the best there is (the
/// picture that ships is drawn where the sharper one is not here): written now, it would count as a setting
/// the person changed, and be held back.
fn glow_tier(gui: &mut GuiState, tier: &str) {
    if gui.prefs.settings.best.covers("sky_glow_tier") {
        return;
    }
    if gui.prefs.settings.sky_glow_tier != tier {
        gui.prefs.settings.sky_glow_tier = tier.to_string();
        gui.prefs.settings_dirty = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// WHAT IS PUT WHERE THE SKY READS IT IS THE PUBLISHED FILE: it arrives from a server on this computer and is
    /// in place; one of the right length whose bytes are others is refused, deleted and said to be another file.
    ///
    /// Seen red 2026-12-23 with the sum not compared (map_packs/fetch.rs): Done for NotThePublished.
    #[test]
    fn only_the_published_file_is_put_in_place() {
        use crate::instrument_packs::install_tests::serve_once;
        let dir = std::env::temp_dir().join(format!("sky-downloads-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let body = b"HOSSTAR1 and the stars after it".to_vec();
        let file = MapPack { file: "stars-test.bin".into(), bytes: body.len() as u64, sha256: humanity_protocol::release_signature::sha256_hex(&body) };
        let end = |sent: &[u8]| {
            let handle = start(file.clone(), &serve_once(sent.to_vec()), &dir);
            for _ in 0..4000 {
                if stage(&handle) == SkyDownload::Done || stage(&handle).failed() {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            stage(&handle)
        };
        assert_eq!(end(&body), SkyDownload::Done);
        assert_eq!(installed(&dir, "stars-test.bin"), Some(body.len() as u64));

        // The first eight letters are a catalogue's, and the rest is not what was published.
        std::fs::remove_file(dir.join("stars-test.bin")).unwrap();
        let mut other = body.clone();
        *other.last_mut().unwrap() ^= 1;
        assert_eq!(end(&other), SkyDownload::NotThePublished);
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0, "neither in place nor left beside it");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A PICTURE THAT IS TAKEN AWAY CHANGES NO CHOICE THAT IS NOT THE PERSON'S: with everything at its best the glow stays
    /// the best there is, and nothing is held back; without it, the person's own setting goes with the file. A picture
    /// that came by itself is not switched to, and one a person asked for is, also after one by itself that broke off.
    ///
    /// Seen red 2026-12-23 with the choice's cover not looked at: "standard", and so held back.
    #[test]
    fn a_picture_taken_away_or_arrived_changes_only_the_persons_own_choice() {
        let dir = std::env::temp_dir().join(format!("sky-glow-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let there = || std::fs::write(dir.join(GALAXY_GLOW_ULTRA_FILE), b"a picture").unwrap();
        let started = |config: serde_json::Value| {
            let mut gui = GuiState::default();
            serde_json::from_value::<crate::config::AppConfig>(config).unwrap().apply_to_gui_state(&mut gui);
            gui
        };
        for (best, after) in [(true, "ultra"), (false, "standard")] {
            there();
            let mut gui = started(serde_json::json!({ "graphics_best": best, "sky_glow_tier": "ultra" }));
            gui.world.galaxy_glow_remove = true;
            tick(&mut gui, &dir);
            assert_eq!(gui.prefs.settings.sky_glow_tier, after, "everything at its best: {best}");
            crate::gui::graphics_presets::settle(&mut gui);
            assert!(gui.prefs.settings.best.held.is_empty());
        }
        for (asked, after) in [(false, "standard"), (true, "ultra")] {
            there();
            let mut gui = started(serde_json::json!({ "sky_glow_tier": "standard" }));
            gui.world.galaxy_glow_dl = Some((asked, Arc::new(Mutex::new((9, 9, SkyDownload::Done)))));
            tick(&mut gui, &dir);
            assert_eq!((gui.world.galaxy_glow_installed, gui.prefs.settings.sky_glow_tier.as_str()), (Some(9), after), "asked for: {asked}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A DOWNLOAD THAT IS ASKED TO STOP STOPS, and what arrived is kept.
    ///
    /// Seen red 2026-12-23 with the request not looked at: Done.
    #[test]
    fn a_stopped_download_keeps_what_arrived() {
        use crate::instrument_packs::install_tests::serve_once;
        let dir = std::env::temp_dir().join(format!("sky-stop-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let body = vec![7u8; 32 << 20];
        let file = MapPack { file: "stars-stop.bin".into(), bytes: body.len() as u64, sha256: humanity_protocol::release_signature::sha256_hex(&body) };
        let handle = start(file, &serve_once(body), &dir);
        handle.lock().unwrap().2 = SkyDownload::Stopping;
        for _ in 0..4000 {
            if stage(&handle).failed() || stage(&handle) == SkyDownload::Done {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(stage(&handle), SkyDownload::Failed(t("graphics.sky_download.why_stopped").to_string()));
        assert_eq!(installed(&dir, "stars-stop.bin"), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Every file of the sky's has a sum to be checked against, and an address of our own releases.
    ///
    /// Seen red 2026-12-23 with one letter missing from the Ultra catalogue's sum.
    #[test]
    fn every_file_of_the_sky_has_its_published_sum() {
        let files = StarCatalogTier::ALL.map(|t| (catalogue(t), t.url())).into_iter().chain([(glow(), GALAXY_GLOW_ULTRA_URL)]);
        for (file, url) in files {
            assert!(file.sha256.len() == 64 && file.sha256.chars().all(|c| c.is_ascii_hexdigit()), "{}", file.file);
            assert!(url.starts_with("https://github.com/Shaostoul/Humanity/releases/") && url.ends_with(&file.file), "{url}");
        }
    }
}
