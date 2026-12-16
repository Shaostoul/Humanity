//! What the base service does with a notice from its connections (docs/design/base-service.md, rung 1
//! piece 1d, step 3, 2026-12-15): THE rule (`notifications::decide`, through engine/notify.rs
//! `outcome_at`, on the links' page state) says whether it notifies; this does what the rule said
//! with what the base service has. The game's own way is engine/notify_act.rs (its banner over the
//! world, its mixer, the taskbar's flash).
//!
//! - **The rule's inputs.** The person's synced switches come from the server they chose (the links
//!   ask for them at every sign-in, as the game does); until they come nothing notifies
//!   (`Why::NotLoaded`). "On the screen" is the Chat window, open on that conversation and focused.
//! - **The list and the burst guard** are the links' page state's, as the game keeps them, so the
//!   Chat window's notice list shows what came while it was closed.
//! - **The operating system's notice** carries the token a click hands back (src/base/mod.rs opens
//!   the Chat window on its conversation). A base service a script started (a rig) shows nothing on
//!   the screen and serves no clicks: it logs each notice instead, by kind only, never its words.
//! - **The sound** plays on the Notifications volume through a sound device opened for it and closed
//!   [`SOUND_KEPT`] after the last one, so a base service holds no sound device between notices. A
//!   base service a script started opens none (a rig is silent, as the game's is).
//! - **Calls.** A call's ring needs the call code, which moves into the base service in piece 1g:
//!   until then a ring raises no notice here, and the Stay connected hint says calls ring only while
//!   HumanityOS is open.

use crate::engine::notify::{note_notice, outcome_at};
use crate::gui::GuiState;
use crate::notifications::{self as n, Candidate};
use std::time::{Duration, Instant};

/// How long the sound device stays open after a notice's sound, for the next one in a burst.
pub const SOUND_KEPT: Duration = Duration::from_secs(5);

/// The bus a notice's sound plays on: Settings > Audio's Notifications volume (as engine/sfx.rs).
const NOTICE_BUS: &str = "notifications";

/// The base service's notices: the sound device while it is open, and whether a person started it.
pub struct Notices {
    /// A person started this base service (or a launch a person made): notices may show and sound.
    person: bool,
    /// The sound device, while a notice's sound may still be playing, and when it closes.
    sound: Option<(humanity_core::audio::AudioManager, Instant)>,
    /// The sound catalogue (data/sounds.toml), read when the first sound plays.
    catalog: Option<humanity_core::audio::sounds::SoundCatalog>,
}

impl Notices {
    pub fn new(person: bool) -> Notices {
        Notices { person, sound: None, catalog: None }
    }

    /// Hand `c` to THE rule on the links' page state `gs`, and do what it says. `focused`: a Chat
    /// window has the keyboard focus (with its conversation open, the notice is on the screen).
    pub fn deliver(&mut self, gs: &mut GuiState, c: Candidate, focused: bool) {
        let now = n::now_secs();
        if c.kind == "call" {
            log::info!("[Base] a call rang: the base service answers calls from piece 1g; no notice");
            return;
        }
        let out = outcome_at(gs, &c, now, n::quiet::local_minute(now), focused);
        if out.why != n::Why::Notify {
            log::debug!("[Base] a {} notice: quiet ({})", c.kind, out.why.code());
            return;
        }
        let file = n::data::get();
        let local = &gs.prefs.settings.notifications;
        let show = local.show;
        let sound_id = if out.sound { local.sound_of(file, &c.kind).map(str::to_string) } else { None };
        let lock_screen_line = local.lock_screen_line;
        let volumes = (gs.prefs.settings.master_volume, gs.prefs.settings.notifications_volume);
        let (title, body) = n::decide::words(file, &c, show);
        let rt = &mut gs.updates.notify;
        if out.list {
            rt.list.add(&c, show, now);
        }
        if file.kind(&c.kind).is_none_or(|k| k.burst) {
            note_notice(rt, &c, now);
        }
        if !self.person {
            log::info!("[Base] a {} notice (started by a script: logged, not shown{})", c.kind, if sound_id.is_some() { ", no sound" } else { "" });
            return;
        }
        if out.toast {
            let launch = rt.targets.token(n::list::Entry::of(&c, None, now));
            let place = Some(n::clicks::Place { server: c.server.clone(), conversation: c.conversation.clone(), room: c.room.clone() });
            let tag = n::toast::tag_for(&n::decide::burst_key(&c));
            n::toast::show(n::toast::Toast { title, body, tag, group: c.kind.clone(), launch, expire_ms: n::toast::EXPIRE_MS, lock_screen_line, place });
        }
        if let Some(id) = sound_id {
            self.play(&id, volumes);
        }
        log::info!("[Base] a {} notice{}{}", c.kind, if out.toast { ", shown" } else { "" }, if out.sound { ", with its sound" } else { "" });
    }

    /// Play the notice sound `id` (the data file's catalogue entry) on the Notifications volume,
    /// opening the sound device if it is closed. `volumes`: Settings' master and Notifications volumes.
    fn play(&mut self, id: &str, volumes: (f32, f32)) {
        let Some(s) = n::data::get().sound(id) else { return };
        if self.sound.is_none() {
            match humanity_core::audio::AudioManager::try_new() {
                Ok(audio) => self.sound = Some((audio, Instant::now())),
                Err(e) => {
                    log::warn!("[Base] a notice's sound: no sound device ({e})");
                    return;
                }
            }
        }
        let catalog = self.catalog.get_or_insert_with(|| humanity_core::audio::sounds::SoundCatalog::load(&humanity_core::storage::data_dir()));
        let Some((audio, close_at)) = self.sound.as_mut() else { return };
        audio.set_master_volume(f64::from(volumes.0));
        audio.set_notifications_volume(f64::from(volumes.1));
        let path = humanity_core::audio::sounds::asset_path(&humanity_core::storage::assets_dir(), &catalog.path_or(&s.id, &s.path));
        if let Err(e) = audio.play_sound_bus(&path, catalog.volume_or_default(&s.id), NOTICE_BUS) {
            log::warn!("[Base] a notice's sound {}: {e}", s.id);
        }
        *close_at = Instant::now() + SOUND_KEPT;
    }

    /// When the sound device closes (None while it is closed), for the event loop's next wake.
    pub fn next_wake(&self) -> Option<Instant> {
        self.sound.as_ref().map(|(_, at)| *at)
    }

    /// Close the sound device once its time has come.
    pub fn tick(&mut self, now: Instant) {
        if self.sound.as_ref().is_some_and(|(_, at)| now >= *at) {
            self.sound = None;
            log::debug!("[Base] the sound device closed");
        }
    }
}
