//! The base service's tray icon (docs/design/base-service.md, rung 1 piece 1e, 2026-12-15): the icon
//! beside the clock that stays while HumanityOS runs in the background, the game or not.
//!
//! WHAT IT OFFERS. Its menu is worked out from the state alone (`notifications::tray::Look::menu`, a
//! lib test): Play Project Universe (Show Project Universe while it runs), Open Chat, Unlock or Lock
//! (as the identity is), Mute everything (the data file's lengths, or the muted line and Unmute), Quit
//! HumanityOS. Each line runs the base service's own handler for the matching pipe request (Play,
//! Open, Unlock, Lock, a settings change, Stop: src/base/mod.rs `tray_line`), so the tray adds no
//! path of its own; a left click on the icon is Play. Its look: the dot for notices not opened yet,
//! dimmed with a bell and a slash while everything is muted, the tooltip in words, saying too when
//! the identity is locked.
//!
//! WHO GETS ONE. A base service a person started, while Settings' "Show HumanityOS in the
//! notification area" is on (`notifications.tray`, on by default). One a script started (a rig, a
//! boot check) gets none unless it sets `HUMANITY_TRAY=1`, so agents' boots never pile icons into the
//! operator's tray. The game makes none (since this piece).
//!
//! HOW IT WAKES THE LOOP. The crate (tauri-apps `tray-icon`, its menus through `muda`;
//! docs/design/notifications.md, "The tray", for the licence and platform notes) hands each click to
//! a handler, which sends it to the event loop as a `BaseEvent::Tray` (src/base/mod.rs), so a click
//! wakes a loop that sleeps between events. On Windows the icon's window procedure runs on the loop's
//! thread; the icon is made from the loop (`about_to_wait`), after it started, as macOS requires.
//!
//! SEEN. On Linux the icon counts as made even on a desktop with no tray host (tray-icon's `ksni`
//! path assumes one), so whether it is SEEN is asked of the desktop (`icon_can_be_seen`): a base
//! service whose icon cannot be seen does not stay running in the background, since nothing would
//! show it runs.

use std::sync::Arc;

use crate::notifications::tray::{Look, MenuLine};
use crate::notifications::{self as n};

/// The environment variable a script sets to give its base service the icon anyway (a rig testing it).
pub const TRAY_ENV: &str = "HUMANITY_TRAY";

/// Where a settings change the tray made comes from (piece 1b's `MadeBy::Window`): an origin no tool
/// window has (each window's is its window id) and not the links' (`links::ORIGIN`), so the change goes
/// to the game, every window and the links alike.
pub const ORIGIN: u64 = u64::MAX - 1;

/// A click on the tray, as its handler hands it to the event loop.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Click {
    /// A menu line: its id (`notifications::tray::action` says what it asks for).
    Menu(String),
    /// The icon itself (a left click or a double-click): Play.
    Icon,
}

/// The icon, while it shows, and whether this base service may have one.
pub struct Tray {
    icon: Option<Shown>,
    /// A person's base service, or a script's that set [`TRAY_ENV`].
    allowed: bool,
    /// The icon could not be made this run (logged once; Settings still shows the switch).
    failed: bool,
    /// The desktop shows it (asked once, when it is made).
    seen: bool,
}

struct Shown {
    icon: tray_icon::TrayIcon,
    /// The app's icon, [`n::tray::ICON_PX`] square, straight RGBA: made once from the exe's own copy.
    base: Vec<u8>,
    /// What it shows now, and the language its menu is in.
    look: Look,
    lang: &'static str,
}

impl Tray {
    /// The tray of a base service a person started (`person`) or a script that asked for it, with
    /// its clicks handed to `send` (the event loop's proxy). Nothing is shown until [`Tray::follow`].
    pub fn new(person: bool, send: impl Fn(Click) + Send + Sync + 'static) -> Tray {
        let asked = std::env::var(TRAY_ENV).is_ok_and(|v| v == "1");
        let allowed = person || asked;
        if allowed {
            let send = Arc::new(send);
            let on_menu = send.clone();
            // muda takes the menu's handler shared, and hands back the one it replaced: there was none.
            let _ = tray_icon::menu::MenuEvent::set_event_handler(Some(Arc::new(move |e: tray_icon::menu::MenuEvent| on_menu(Click::Menu(e.id.0)))));
            tray_icon::TrayIconEvent::set_event_handler(Some(move |e: tray_icon::TrayIconEvent| {
                use tray_icon::{MouseButton, MouseButtonState, TrayIconEvent as E};
                // Only a click is Play; the pointer passing over the icon is not an event of ours.
                if let E::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } | E::DoubleClick { button: MouseButton::Left, .. } = e {
                    send(Click::Icon);
                }
            }));
        } else {
            log::info!("[Base] tray: none for this base service: a script started it ({TRAY_ENV}=1 asks for one)");
        }
        Tray { icon: None, allowed, failed: false, seen: false }
    }

    /// Make the icon or take it down as `wanted` says (Settings' "Show HumanityOS in the notification
    /// area"), and bring its picture, tooltip and menu up to `look` when that changed. Constant time
    /// when nothing did.
    pub fn follow(&mut self, wanted: bool, look: Look) {
        if !self.allowed {
            return;
        }
        match (self.icon.is_some(), wanted) {
            (false, true) if !self.failed => self.make(look),
            (true, false) => {
                self.icon = None;
                self.seen = false;
                log::info!("[Base] tray: the icon was taken down (Settings)");
            }
            (true, true) => self.refresh(look),
            _ => {}
        }
    }

    /// The icon was made and shows (Settings has it on, and it could be made).
    pub fn shown(&self) -> bool {
        self.icon.is_some()
    }

    /// The icon shows and the desktop shows it: only then may HumanityOS keep running in the
    /// background, where nothing else would show it runs.
    pub fn seen(&self) -> bool {
        self.icon.is_some() && self.seen
    }

    fn make(&mut self, look: Look) {
        let base = base_picture();
        let picture = n::tray::picture(&base, n::tray::ICON_PX, &look, &colours());
        let built = tray_icon::TrayIconBuilder::new()
            .with_tooltip(look.tooltip())
            .with_menu(Box::new(menu_of(&look.menu(n::data::get()))))
            // A left click is Play; the menu is the right click's.
            .with_menu_on_left_click(false);
        let built = match tray_icon::Icon::from_rgba(picture, n::tray::ICON_PX, n::tray::ICON_PX) {
            Ok(i) => built.with_icon(i),
            Err(_) => built,
        };
        match built.build() {
            Ok(icon) => {
                self.seen = icon_can_be_seen();
                log::info!("[Base] tray: the icon shows in the notification area{}", if self.seen { "" } else { ", but this desktop shows no tray icons" });
                self.icon = Some(Shown { icon, base, look, lang: humanity_core::i18n::language() });
            }
            Err(e) => {
                self.failed = true;
                log::warn!("[Base] tray: the icon could not be made ({e}); HumanityOS ends with the game");
            }
        }
    }

    fn refresh(&mut self, look: Look) {
        let Some(shown) = self.icon.as_mut() else { return };
        let lang = humanity_core::i18n::language();
        if look == shown.look && std::ptr::eq(lang, shown.lang) {
            return;
        }
        let picture = n::tray::picture(&shown.base, n::tray::ICON_PX, &look, &colours());
        if let Ok(icon) = tray_icon::Icon::from_rgba(picture, n::tray::ICON_PX, n::tray::ICON_PX) {
            if let Err(e) = shown.icon.set_icon(Some(icon)) {
                log::debug!("[Base] tray: the picture was not changed ({e})");
            }
        }
        let _ = shown.icon.set_tooltip(Some(look.tooltip()));
        if look.menu_differs(&shown.look) || !std::ptr::eq(lang, shown.lang) {
            shown.icon.set_menu(Some(Box::new(menu_of(&look.menu(n::data::get())))));
        }
        shown.look = look;
        shown.lang = lang;
    }
}

/// The theme's colours for the icon's marks: the unread colour of the bell's count, the card behind.
fn colours() -> n::tray::MarkColours {
    let th = crate::gui::theme::load_theme();
    n::tray::MarkColours { dot: th.danger().to_srgba_unmultiplied(), backing: th.bg_card().to_srgba_unmultiplied(), bell: th.text_primary().to_srgba_unmultiplied() }
}

/// The app's icon (the exe's own copy, the window's icon) at the tray's size.
fn base_picture() -> Vec<u8> {
    const ICON: &[u8] = include_bytes!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/icon.png"));
    let px = n::tray::ICON_PX;
    match image::load_from_memory(ICON) {
        Ok(img) => image::imageops::thumbnail(&img.to_rgba8(), px, px).into_raw(),
        Err(e) => {
            log::warn!("[Base] tray: the app icon could not be read ({e}); a plain square stands in");
            vec![128; (px * px * 4) as usize]
        }
    }
}

/// The platform menu for `lines`.
fn menu_of(lines: &[MenuLine]) -> tray_icon::menu::Menu {
    use tray_icon::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};
    let menu = Menu::new();
    for line in lines {
        let added = match line {
            MenuLine::Item { id, text, enabled } => menu.append(&MenuItem::with_id(id.as_str(), text, *enabled, None)),
            MenuLine::Separator => menu.append(&PredefinedMenuItem::separator()),
            MenuLine::Submenu { text, lines } => {
                let sub = Submenu::new(text, true);
                for l in lines {
                    let r = match l {
                        MenuLine::Item { id, text, enabled } => sub.append(&MenuItem::with_id(id.as_str(), text, *enabled, None)),
                        MenuLine::Separator => sub.append(&PredefinedMenuItem::separator()),
                        // One level deep is all the tray's menu has.
                        MenuLine::Submenu { .. } => Ok(()),
                    };
                    if let Err(e) = r {
                        log::debug!("[Base] tray: a menu line was not added ({e})");
                    }
                }
                menu.append(&sub)
            }
        };
        if let Err(e) = added {
            log::debug!("[Base] tray: a menu line was not added ({e})");
        }
    }
    menu
}

/// Can the person see the icon? On Linux a tray host must be registered with the
/// StatusNotifierWatcher: tray-icon's `ksni` path counts the icon made with no host at all, so on a
/// desktop with no tray (GNOME without its AppIndicator extension) nothing would show HumanityOS
/// runs. Asked through `busctl`, else `gdbus`, else `dbus-send`; none of them, or no watcher, is no
/// host. Elsewhere the icon that was made is seen.
fn icon_can_be_seen() -> bool {
    #[cfg(target_os = "linux")]
    {
        linux_tray_host()
    }
    #[cfg(not(target_os = "linux"))]
    {
        true
    }
}

/// Is a StatusNotifierHost registered (Linux)? Through the first of three D-Bus command-line tools
/// present; none present is no.
#[cfg(target_os = "linux")]
fn linux_tray_host() -> bool {
    const W: &str = "org.kde.StatusNotifierWatcher";
    const PROP: &str = "IsStatusNotifierHostRegistered";
    let tries: [(&str, Vec<&str>); 3] = [
        ("busctl", vec!["--user", "get-property", W, "/StatusNotifierWatcher", W, PROP]),
        ("gdbus", vec!["call", "--session", "--dest", W, "--object-path", "/StatusNotifierWatcher", "--method", "org.freedesktop.DBus.Properties.Get", W, PROP]),
        ("dbus-send", vec!["--session", "--print-reply", "--dest=org.kde.StatusNotifierWatcher", "/StatusNotifierWatcher", "org.freedesktop.DBus.Properties.Get", "string:org.kde.StatusNotifierWatcher", "string:IsStatusNotifierHostRegistered"]),
    ];
    for (tool, args) in tries {
        let out = std::process::Command::new(tool).args(&args).stdin(std::process::Stdio::null()).stderr(std::process::Stdio::null()).output();
        match out {
            // The tool is there: its answer decides (a failure is no watcher, so no host).
            Ok(o) => return o.status.success() && n::tray::sni_host_answer(&String::from_utf8_lossy(&o.stdout)),
            Err(_) => continue,
        }
    }
    false
}
