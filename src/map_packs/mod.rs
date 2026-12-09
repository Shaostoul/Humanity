//! The map packs, fetched when the Maps page first needs them (2026-12-09; docs/design/platforms.md S8,
//! docs/design/mobile-pilot.md gap C2 (b)).
//!
//! WHY. A Philippine village pilot installs the phone app, often on prepaid mobile data, so the first
//! download's size matters. At v0.1589.0 the APK was 189,146,475 bytes, and the two map packs
//! (`data/maps/packs/*.hmpack`, the whole-Earth maps around home, stored uncompressed) took 82,654,934 of
//! them (read from the release's own zip directory that day), unchanged in nine releases. Only the Maps
//! page's Planet view reads them on a phone (it has no 3D world yet), and many people may never open it.
//! So the phone app's APK leaves them out (scripts/lib/release-files.js OPTIONAL), about 106.5 MB instead
//! of 189.1 MB, and the app fetches them when the Planet view first needs them, or ahead of time from
//! Settings > Data. The desktop's download still carries them: its 3D world draws the ground around home
//! from them.
//!
//! WHAT VOUCHES FOR A PACK. `data/maps/packs.json` ([`catalog`]) lists each pack with its size and
//! SHA-256 (scripts/gen-map-pack-catalog.js writes it; `just preflight` and the release's bundle-data
//! job refuse a stale one). It is a data file like any other, so it reaches the phone the way they all
//! do: inside the APK at the first install (Android checked the APK's signature), then through each
//! update, checked against the release's data manifest, which the signed release manifest or the update
//! APK's own certificate vouches for (src/updater/data_sync.rs). The release manifest also lists each
//! pack directly (scripts/make-release-manifest.js, which refuses a pack whose bytes are not the
//! catalog's). A fetched pack is kept only when its SHA-256 is the catalog's ([`fetch`]), and checked
//! again each time the Maps page loads it (src/gui/pages/maps/planet_view/places.rs): nothing unsigned
//! is ever drawn, and a pack damaged on the device is offered again rather than drawn.
//!
//! WHERE ONE COMES FROM: the catalog's `sources`, tried in order: the release's own asset (each release
//! uploads its packs, build-desktop.yml's bundle-data job, and is published only once they are on it,
//! scripts/publish-release.js), then GitHub's raw file host at the tag. The release is the one whose
//! files the app runs on (its own version, or a newer release of files only: data_sync `data_version`).
//! Each download goes into a `.part` beside the pack and continues where it stopped
//! (crate::updater::fetch, the updater's own downloads).
//!
//! MOBILE DATA, the updater's way: nothing downloads until the person taps Download, whose line says the
//! size and whether the connection is mobile data (Android's own answer, the updater's and the chat's
//! check). With "Download them by themselves on Wi-Fi" (Settings > Data, off by default) the Maps page
//! starts it by itself on Wi-Fi and pauses it on mobile data, the part kept.
//!
//! NOT A CACHE (CLAUDE.md's rule). A fetched pack is the data itself, the same bytes the desktop's
//! download carries, checked against the catalog each time it is loaded; an update keeps a held pack up
//! to date and never fetches one the device does not hold (data_sync `not_asked_for`).

/// `data/maps/packs.json`: each pack's name, size and SHA-256, and where packs are fetched from.
pub mod catalog;
/// Fetching one pack (checked against the catalog, continued where it stopped) and removing them.
pub mod fetch;
/// The state the Maps page and Settings > Data draw, and the frame step that runs their buttons.
pub mod ui;

#[cfg(test)]
mod tests;
