//! Showing a file sent into a private conversation (10k of
//! docs/design/blocking-and-safe-mode.md, 2026-10-10): a `[[hum:file:v1]]` marker in a direct
//! message or a P2P group message, shown the same way in both.
//!
//! A picture (by its `mime`) is fetched, decrypted and drawn inline. A picture from someone who
//! is not a friend waits for a click (6.2's "Pictures and files from non-friends: click to
//! load"), and one whose ciphertext sits on another website waits for the click that names the
//! website (loading it shows that website this device's address). While the protected setup
//! hides non-friends' pictures nothing is fetched at all: the message row already shows the
//! preset's line instead (chat.rs, `protected::picture_hidden_line`). Anything else is a card
//! with its name and size and a Save button that fetches and decrypts only when pressed.
//!
//! Nothing here runs on the frame but drawing: the fetch, the decryption and the decoding run
//! on the image cache's worker threads (`ImageCache::request_bytes`, `save_with`), and the
//! decrypted bytes stay in memory (as the picture's pixels) unless the person presses Save. A
//! download or decryption that fails says "This file could not be opened." and nothing else:
//! never the ciphertext, never the error's own text.
//!
//! Takes `use super::*` like the page's other children.

use super::*;
use crate::gui::widgets::image_cache::{route_image, ImageCache, ImageRoute, ImageStatus, PRIVATE_KEY_PREFIX};
use crate::net::dm_pq::DmAttachment;
use crate::net::files_policy as policy;
use crate::net::kept_files::KeptFiles;
use crate::net::person_controls::FileVerdict;
use humanity_core::i18n::{t, tf};

/// The largest ciphertext Save fetches: the largest private file any server can allow
/// (attach_send.rs `private_ceiling`, since each server now sets its own per role, 2026-10-11)
/// plus the 4 KiB the relay allows on top for the encryption's own bytes. A marker pointing at
/// something bigger is refused before it is written. Until 2026-10-11 every fetch was capped at
/// the old built-in 6 MB, which left a file sent under a server's higher limit unopenable here.
/// Save streams it to disk and decrypts it a megabyte at a time (net/dm_file_stream.rs), so
/// even a gigabyte is never held in memory.
pub(crate) fn max_ciphertext() -> u64 {
    super::attach_send::private_ceiling() + 4096
}

/// The largest ciphertext shown in place as a picture (fetched into memory, decrypted, decoded):
/// what the image cache shows (`MAX_IMAGE_BYTES`) plus the tag. A bigger picture is a Save.
pub(crate) const MAX_INLINE_CIPHERTEXT: usize = crate::gui::widgets::image_cache::MAX_IMAGE_BYTES + 16;

/// Picture types drawn inline: what the image decoder reads. Any other type is a card.
const INLINE_TYPES: &[&str] = &["image/png", "image/jpeg", "image/gif", "image/webp"];

/// Where the picture sits under the message text, and its width.
const INDENT: f32 = 40.0;
const THUMB_W: f32 = 240.0;

/// The private file a message carries, if it is one.
pub(crate) fn file_in(msg: &ChatMessage) -> Option<DmAttachment> {
    crate::net::dm_pq::parse_file_marker(&msg.content)
}

/// Whether the file is a picture type the image decoder reads.
pub(crate) fn is_inline(att: &DmAttachment) -> bool {
    INLINE_TYPES.contains(&att.mime.to_ascii_lowercase().as_str())
}

/// Whether the file is drawn as a picture in place rather than a card with Save: a picture type,
/// and no larger than the image cache shows (round 3 of docs/design/files-showcase.md, the
/// review's finding 4: a private picture over 16 MB went to the in-place path, whose fetch refused
/// it, and showed only "This file could not be opened." with no Save, so it could be neither
/// opened nor saved). Routed by the size the marker states: the sender's app writes the true size
/// (attach_send.rs), and a marker that understates it fails the in-place fetch, as any file that
/// does not open does.
pub(crate) fn shows_in_place(att: &DmAttachment) -> bool {
    is_inline(att) && att.size <= crate::gui::widgets::image_cache::MAX_IMAGE_BYTES as u64
}

/// The name a private file goes by in the image cache: a hash of its address, key and nonce. The
/// key is in it so a tampered marker can never reuse a picture another marker opened, and it is
/// hashed so the file's key is never a texture name or the image viewer's title.
pub(crate) fn cache_key(att: &DmAttachment) -> String {
    let h = blake3::hash(format!("{}\n{}\n{}", att.url, att.k, att.n).as_bytes());
    format!("{PRIVATE_KEY_PREFIX}{}", humanity_core::text::prefix(&h.to_hex(), 32))
}

/// How a private file is shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Show {
    /// The protected setup leaves it out; the message row says so.
    Hidden,
    /// From someone this person does not accept files from (Settings > Privacy, "Accept files
    /// from", the files section of docs/design/files-showcase.md), or one their profile card says
    /// to ask about (always, or over its size: docs/design/per-person-controls.md 3.2): nothing is
    /// fetched, a picture or not; the card asks (these words), and Accept fetches that one file.
    NotAccepted(String),
    /// From someone whose profile card says Never for files (per-person controls): nothing is
    /// fetched and there is no Accept; the row says so (these words).
    Refused(String),
    /// A picture from someone who is not a friend: waits for a click.
    AskNotFriend,
    /// A friend's picture while pictures show without asking from nobody (the setting, or the
    /// protected setup, which is always Nobody): waits for a click.
    AskPicture,
    /// Its ciphertext sits on another website, named here: waits for a click.
    AskOtherWebsite(String),
    /// A picture on mobile data with "Pictures on mobile data: Tap to load" (2026-11-30,
    /// chat/attach_mobile_data.rs): its name, size and a Load button; nothing fetched until Load.
    AskMobileData,
    /// Fetched, decrypted and drawn now.
    Load,
}

/// What `draw` needs: the cache key, the full address of the ciphertext, how it is shown, whether
/// its sender's app could not check it (the marker's `unchecked`), and where an opened copy is kept.
#[derive(Debug, Clone)]
pub(crate) struct Plan {
    pub key: String,
    pub url: String,
    pub show: Show,
    pub unchecked: bool,
    /// This device's kept private files (None without an identity): opening looks here first, and
    /// what is fetched is kept (part 4).
    pub kept: Option<KeptFiles>,
    /// Given to HumanityOS (2026-12-11, pages/give_made.rs): what the marker says was given and who
    /// gave it, shown under the card and written beside the file on Save.
    pub given: Option<GivenFrom>,
}

/// A file given to HumanityOS (docs/design/contributions.md): the details its marker carries and
/// the message it came in. The giver's key is the one the direct message's inner signature was
/// checked against (sealed-sender v2), so the note says who promised, not who claims to have.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct GivenFrom {
    pub given: crate::net::dm_pq::Given,
    pub sender_key: String,
    pub sender_name: String,
    pub sent_ms: u64,
}

/// The name of the note written beside a saved gift: the saved file's own name and `.given.json`,
/// which `just intake` looks for (scripts/intake-contribution.js).
pub(crate) fn given_note_path(saved: &std::path::Path) -> std::path::PathBuf {
    let mut name = saved.file_name().map(|n| n.to_os_string()).unwrap_or_default();
    name.push(".given.json");
    saved.with_file_name(name)
}

/// The note written beside a saved gift: what it is, the file as sent (its name and size), the
/// details given, who gave it and when. Read by scripts/intake-contribution.js; kept on the
/// receiver's computer only (the public log, data/contributions.json, carries only what the giver
/// chose).
pub(crate) fn given_note_json(att: &DmAttachment, o: &GivenFrom) -> String {
    let note = serde_json::json!({
        "kind": "humanityos-given",
        "v": 1,
        "file": att.name,
        "size": att.size,
        "given": o.given,
        "from": { "key": o.sender_key, "name": o.sender_name },
        "sent_ms": o.sent_ms,
    });
    serde_json::to_string_pretty(&note).unwrap_or_default()
}

/// Decide how `att`, carried by `msg`, is shown. The protected setup's rule comes first and
/// nothing overrides it; then a click already given; then another website's address; then the
/// person's own Files in messages settings (net/files_policy.rs): files only from the people they
/// accept files from, and pictures without a click only from friends (or nobody). Who is a friend
/// is the pictures rule's own test, `picture_friend`. Our own files load by themselves.
pub(crate) fn plan(state: &GuiState, msg: &ChatMessage, att: &DmAttachment) -> Plan {
    let key = cache_key(att);
    // The server this message came through, as for any picture in a message.
    let server = if msg.server.is_empty() { state.servers.server_url.as_str() } else { msg.server.as_str() };
    let route = route_image(&att.url, server);
    let url = route.url().to_string();
    let own = !msg.sender_key.is_empty() && msg.sender_key == state.profile.profile_public_key;
    let prefs = &state.prefs.settings.files_in_messages;
    let friend = crate::engine::protected::picture_friend(state, &msg.sender_key);
    let protected = crate::engine::protected::is_on(state);
    // What the person's profile card chose for files from this sender (per-person controls 3.2):
    // Never comes before a click given earlier (there is no Accept to give one), and "Up to N MB"
    // takes a file within N past "Accept files from"; our own files are never asked about.
    let verdict = if own {
        FileVerdict::Mine
    } else {
        let mine = state.prefs.settings.person_controls.get(&state.profile.profile_public_key, &msg.sender_key);
        crate::net::person_controls::file_verdict(&mine, att.size, protected)
    };
    let person_line = crate::net::person_controls::verdict_line(verdict, &msg.sender_name);
    let show = if crate::engine::protected::hides_pictures_from(state, &msg.sender_key) {
        Show::Hidden
    } else if let (FileVerdict::Never, Some(line)) = (verdict, person_line.clone()) {
        Show::Refused(line)
    } else if state.chat.image_cache.is_allowed(&key) {
        Show::Load
    } else if let ImageRoute::AskFirst { host, .. } = route {
        Show::AskOtherWebsite(host)
    } else if let Some(line) = person_line {
        Show::NotAccepted(line)
    } else if verdict != FileVerdict::Accept && !policy::accepts(prefs.accept_from, own, friend) {
        Show::NotAccepted(policy::not_accepted_line(&msg.sender_name, prefs.accept_from))
    } else if !policy::shows_picture(prefs.show_pictures_from, protected, own, friend) {
        if friend {
            Show::AskPicture
        } else {
            Show::AskNotFriend
        }
    } else if shows_in_place(att) && super::attach_mobile_data::pictures_wait(state) {
        Show::AskMobileData // every picture, my own too: each one costs data to load
    } else {
        Show::Load
    };
    let kept = state.identity.identity_keys.as_ref().map(|keys| KeptFiles::for_identity(keys, prefs.kept_cap_mb.saturating_mul(1024 * 1024)));
    let given = crate::net::dm_pq::file_marker_given(&msg.content).map(|given| GivenFrom {
        given,
        sender_key: msg.sender_key.clone(),
        sender_name: msg.sender_name.clone(),
        sent_ms: msg.timestamp_ms,
    });
    Plan { key, url, show, unchecked: crate::net::dm_pq::file_marker_unchecked(&msg.content), kept, given }
}

/// Fetch the ciphertext at `url` with `fetch` (capped at what a picture shown in place may be)
/// and decrypt it in memory with the marker's key and nonce: the in-place picture. Any failure is
/// an error; the caller shows `chat.attach_view.cannot_open`, never the error.
#[cfg(test)]
pub(crate) fn open<F>(url: &str, k: &str, n: &str, fetch: F) -> Result<Vec<u8>, String>
where
    F: FnOnce(&str, usize) -> Result<Vec<u8>, String>,
{
    open_kept(url, k, n, None, fetch)
}

/// [`open`], looking in this device's kept files first (part 4: a file opened once still opens
/// after the server's copy is gone) and keeping what it fetches. A kept copy that does not open
/// (changed on disk) is forgotten and the server is asked instead.
pub(crate) fn open_kept<F>(url: &str, k: &str, n: &str, kept: Option<&KeptFiles>, fetch: F) -> Result<Vec<u8>, String>
where
    F: FnOnce(&str, usize) -> Result<Vec<u8>, String>,
{
    if let Some(store) = kept {
        if let Some(ciphertext) = store.get(url, k, n, MAX_INLINE_CIPHERTEXT as u64) {
            match crate::net::dm_pq::decrypt_attachment(&ciphertext, k, n) {
                Ok(plain) => return Ok(plain),
                Err(_) => store.forget(url, k, n),
            }
        }
    }
    let ciphertext = fetch(url, MAX_INLINE_CIPHERTEXT)?;
    let plain = crate::net::dm_pq::decrypt_attachment(&ciphertext, k, n)?;
    if let Some(store) = kept {
        // Only a file that opened is kept; a failure to keep it changes nothing for the person now.
        let _ = store.put(url, k, n, &ciphertext);
    }
    Ok(plain)
}

/// A file name safe to write in the downloads folder: the sender chose it, so only its last part
/// is kept (a name like `..\..\x` cannot leave the folder), characters Windows refuses become
/// `_`, and an empty or reserved name becomes "attachment".
pub(crate) fn save_name(name: &str) -> String {
    let last = name.rsplit(['/', '\\']).next().unwrap_or("");
    let cleaned: String = last
        .chars()
        .map(|c| if c.is_control() || "<>:\"|?*".contains(c) { '_' } else { c })
        .take(120)
        .collect();
    let cleaned = cleaned.trim().trim_matches('.').trim().to_string();
    let stem = cleaned.split('.').next().unwrap_or("").to_ascii_uppercase();
    let reserved = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || ((stem.starts_with("COM") || stem.starts_with("LPT"))
            && stem.len() == 4
            && stem.as_bytes()[3].is_ascii_digit());
    if cleaned.is_empty() || reserved {
        "attachment".to_string()
    } else {
        cleaned
    }
}

/// What Save does, on its worker thread: fetch the ciphertext with `fetch` straight to a hidden
/// part file in `dir` (at most `max_ciphertext`, written as it arrives), decrypt it from there into
/// a second part file (net/dm_file_stream.rs: the tag over the whole file first, then the plaintext
/// a megabyte at a time, so a file of up to a gigabyte is never held in memory), and only then
/// give that its name, made safe and never over an existing one ("x (2).pdf" and so on, claimed,
/// widgets/part_file.rs). Round 3 (the review's finding 6): the decryption used to write into the
/// final name, so the app quitting mid-way left a partial file there, and the hidden ciphertext
/// file was left behind too. Both are part files now, deleted on any failure, at the app's exit,
/// and, for what a crash left, at the next start. A file that cannot be opened writes nothing.
///
/// With `kept` (part 4 of the files section, 2026-10-11): the ciphertext comes from this device's
/// kept copy when there is one (so a file saved once saves again after the server's copy left), and
/// otherwise what is fetched is kept, once it decrypted. A kept copy that does not open is
/// forgotten and the server is asked instead.
pub(crate) fn save_file<F>(url: &str, k: &str, n: &str, name: &str, dir: &std::path::Path, kept: Option<&KeptFiles>, fetch: F) -> Result<std::path::PathBuf, String>
where
    F: FnOnce(&str, u64, &mut std::fs::File) -> Result<u64, String>,
{
    use crate::net::part_file::Part;
    use std::io::{Seek, SeekFrom};
    if let Some(store) = kept.filter(|s| s.has(url, k, n)) {
        let mut sealed = Part::create(dir)?;
        if store.get_into(url, k, n, sealed.file()) {
            let mut plain = Part::create(dir)?;
            if crate::net::dm_file_stream::decrypt_file(sealed.path(), plain.file(), k, n).is_ok() {
                drop(sealed);
                return plain.finish(dir, &save_name(name));
            }
        }
        store.forget(url, k, n);
    }
    let mut sealed = Part::create(dir)?;
    fetch(url, max_ciphertext(), sealed.file())?;
    let mut plain = Part::create(dir)?;
    crate::net::dm_file_stream::decrypt_file(sealed.path(), plain.file(), k, n)?;
    if let Some(store) = kept {
        let f = sealed.file();
        if let (Ok(len), Ok(_)) = (f.metadata().map(|m| m.len()), f.seek(SeekFrom::Start(0))) {
            let _ = store.put_from(url, k, n, f, len);
        }
    }
    drop(sealed); // the ciphertext goes as soon as it is decrypted (and kept)
    plain.finish(dir, &save_name(name))
}

/// The word of caution about private file `att`: from what was saved once it is (its first bytes
/// too, so a "picture" that is a program is called out), else by its name.
pub(crate) fn caution(att: &DmAttachment, saved: Option<&std::path::Path>) -> Option<crate::net::file_risk::Caution> {
    match saved {
        Some(path) => crate::net::file_risk::assess_saved(&att.name, path),
        None => crate::net::file_risk::assess(&att.name, None),
    }
}

/// A file's size in plain words.
pub(crate) fn size_words(bytes: u64) -> String {
    if bytes < 1024 {
        humanity_core::i18n::tn("files.api.size_bytes", bytes as i64, &[])
    } else if bytes < 1024 * 1024 {
        tf("files.api.size_kb", &[("n", &((bytes + 512) / 1024))])
    } else {
        tf("files.api.size_mb", &[("n", &format!("{:.1}", bytes as f64 / (1024.0 * 1024.0)))])
    }
}

/// A box under a message asking for a click before anything is fetched: `first` in the normal
/// colour, `second` muted. Returns true on the click. Shared with the click-to-load placeholder
/// for another website's picture (chat.rs `draw_click_to_load`).
pub(super) fn draw_ask_box(ui: &mut egui::Ui, theme: &Theme, row_bg: Color32, indent: f32, first: &str, second: &str) -> bool {
    let row_w = ui.available_width();
    let box_h = theme.font_size_small * 2.0 + 18.0;
    let (row_rect, resp) = ui.allocate_exact_size(Vec2::new(row_w, box_h + 4.0), egui::Sense::click());
    let resp = resp.hint("chat.attach_view.ask_box_hint");
    ui.painter().rect_filled(row_rect, 0.0, row_bg);
    let box_w = (row_w - indent - 8.0).clamp(160.0, 480.0);
    let box_rect = egui::Rect::from_min_size(
        egui::pos2(row_rect.left() + indent, row_rect.top() + 2.0),
        Vec2::new(box_w, box_h),
    );
    let hovered = resp.hovered();
    let fill = if hovered { theme.hover_over(row_bg) } else { row_bg };
    let edge = if hovered { theme.hover_stroke() } else { Stroke::new(1.0_f32, theme.border()) };
    ui.painter().rect_filled(box_rect, CornerRadius::same(4), fill);
    ui.painter().rect_stroke(box_rect, CornerRadius::same(4), edge, egui::StrokeKind::Inside);
    // Clipped to the box, so a long name cannot spill over the chat.
    let painter = ui.painter_at(box_rect.shrink(1.0));
    let line_h = theme.font_size_small + 4.0;
    let left = box_rect.left() + 8.0;
    let top = box_rect.top() + 6.0 + theme.font_size_small / 2.0;
    let font = egui::FontId::proportional(theme.font_size_small);
    painter.text(egui::pos2(left, top), egui::Align2::LEFT_CENTER, first, font.clone(), theme.text_primary());
    painter.text(egui::pos2(left, top + line_h), egui::Align2::LEFT_CENTER, second, font, theme.text_muted());
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.clicked()
}

/// One line under a message, indented like its pictures.
fn draw_line(ui: &mut egui::Ui, theme: &Theme, row_bg: Color32, text: &str, color: Color32) {
    let row_w = ui.available_width();
    let (row_rect, _) = ui.allocate_exact_size(Vec2::new(row_w, theme.font_size_small + 10.0), egui::Sense::hover());
    ui.painter().rect_filled(row_rect, 0.0, row_bg);
    ui.painter_at(row_rect).text(
        egui::pos2(row_rect.left() + INDENT, row_rect.center().y),
        egui::Align2::LEFT_CENTER,
        text,
        egui::FontId::proportional(theme.font_size_small),
        color,
    );
}

/// Draw the private file `att` from `sender_name` under its message, as `plan` says. Borrows
/// only the cache and the viewer's slot, so the message list can keep its borrow of the
/// messages while this runs.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw(
    ui: &mut egui::Ui,
    theme: &Theme,
    cache: &mut ImageCache,
    viewer: &mut Option<String>,
    sender_name: &str,
    att: &DmAttachment,
    plan: &Plan,
    row_bg: Color32,
) {
    if plan.show == Show::Hidden {
        return; // the row already carries the protected setup's line; nothing is fetched
    }
    draw_file(ui, theme, cache, viewer, sender_name, att, plan, row_bg);
    // Answer 5: the sender sent it although their app could not check it for hidden location.
    if plan.unchecked {
        draw_line(ui, theme, row_bg, policy::unchecked_line(), theme.warning());
    }
    if let Some(o) = &plan.given {
        draw_given(ui, theme, row_bg, o);
    }
}

/// The lines under a file given to HumanityOS: what it is called, the name the giver chose to
/// show, the promise they ticked, and what it does in their words.
fn draw_given(ui: &mut egui::Ui, theme: &Theme, row_bg: Color32, o: &GivenFrom) {
    draw_line(ui, theme, row_bg, &tf("give_made.card_heading", &[("title", &o.given.title)]), theme.accent());
    let name = if o.given.name.is_empty() { t("give_made.card_unnamed").to_string() } else { tf("give_made.card_name", &[("name", &o.given.name)]) };
    draw_line(ui, theme, row_bg, &name, theme.text_secondary());
    draw_line(ui, theme, row_bg, &tf("give_made.card_promised", &[("version", &o.given.agreed)]), theme.text_secondary());
    if !o.given.about.is_empty() {
        draw_line(ui, theme, row_bg, &o.given.about, theme.text_primary());
    }
    draw_line(ui, theme, row_bg, t("give_made.card_save"), theme.text_muted());
}

/// [`draw`]'s file: the question when it is not accepted, the picture in place, or the card.
#[allow(clippy::too_many_arguments)]
fn draw_file(
    ui: &mut egui::Ui,
    theme: &Theme,
    cache: &mut ImageCache,
    viewer: &mut Option<String>,
    sender_name: &str,
    att: &DmAttachment,
    plan: &Plan,
    row_bg: Color32,
) {
    // Not accepted (Settings > Privacy, "Accept files from"): nothing is fetched, picture or not,
    // until Accept, which lets this one file in (the same click a picture's question takes).
    if let Show::NotAccepted(first) = &plan.show {
        if draw_ask_box(ui, theme, row_bg, INDENT, first, &tf("chat.attach_view.click_to_accept", &[("file", &att.name)])) {
            cache.allow(&plan.key);
        }
        return;
    }
    // Never, from the sender's profile card (per-person controls): the line, and nothing to press.
    if let Show::Refused(line) = &plan.show {
        draw_line(ui, theme, row_bg, line, theme.text_muted());
        return;
    }
    if shows_in_place(att) {
        match &plan.show {
            Show::AskNotFriend | Show::AskPicture => {
                let first = if plan.show == Show::AskNotFriend {
                    tf("chat.attach_view.not_friend", &[("name", &sender_name)])
                } else {
                    tf("chat.attach_view.pictures_when_chosen", &[("name", &sender_name)])
                };
                if draw_ask_box(ui, theme, row_bg, INDENT, &first, &tf("chat.attach_view.click_to_show", &[("file", &att.name)])) {
                    cache.allow(&plan.key);
                }
                return;
            }
            Show::AskOtherWebsite(host) => {
                if draw_click_to_load(ui, theme, row_bg, INDENT, host) {
                    cache.allow(&plan.key);
                }
                return;
            }
            Show::AskMobileData => {
                let words = super::attach_mobile_data::waiting_words(&att.name, Some(Some(att.size)));
                if super::attach_mobile_data::draw_waiting(ui, theme, row_bg, INDENT, &words) {
                    cache.allow(&plan.key);
                }
                return;
            }
            Show::Load | Show::Hidden | Show::NotAccepted(_) | Show::Refused(_) => {}
        }
        if matches!(cache.status(&plan.key), ImageStatus::Idle) {
            let (url, k, n, kept) = (plan.url.clone(), att.k.clone(), att.n.clone(), plan.kept.clone());
            cache.request_bytes(&plan.key, move || {
                open_kept(&url, &k, &n, kept.as_ref(), crate::gui::widgets::image_cache::download_bytes)
            });
        }
        match cache.status(&plan.key) {
            ImageStatus::Ready { width, height } => {
                let aspect = width as f32 / height.max(1) as f32;
                let thumb_h = (THUMB_W / aspect.max(0.1)).min(360.0).max(60.0);
                let row_w = ui.available_width();
                let (row_rect, resp) = ui.allocate_exact_size(Vec2::new(row_w, thumb_h + 4.0), egui::Sense::click());
                let resp = resp.hint("chat.rows.picture_hint");
                ui.painter().rect_filled(row_rect, 0.0, row_bg);
                if let Some(tex) = cache.get_texture(&plan.key) {
                    let img_rect = egui::Rect::from_min_size(
                        egui::pos2(row_rect.left() + INDENT, row_rect.top() + 2.0),
                        Vec2::new(THUMB_W, thumb_h),
                    );
                    let mut mesh = egui::Mesh::with_texture(tex.id());
                    mesh.add_rect_with_uv(img_rect, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
                    ui.painter().add(egui::Shape::mesh(mesh));
                    ui.painter().rect_stroke(img_rect, CornerRadius::same(3), Stroke::new(1.0_f32, theme.border()), egui::StrokeKind::Inside);
                }
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if resp.clicked() {
                    *viewer = Some(plan.key.clone()); // the viewer shows no address for these
                }
            }
            ImageStatus::Fetching | ImageStatus::Idle => {
                draw_line(ui, theme, row_bg, &tf("chat.attach_view.opening", &[("file", &att.name)]), theme.text_muted());
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(200));
                return;
            }
            ImageStatus::Failed(_) => {
                draw_line(ui, theme, row_bg, t("chat.attach_view.cannot_open"), theme.danger());
                return;
            }
        }
    }
    draw_file_card(ui, theme, cache, att, plan, row_bg);
}

/// The card under a private file: its name, its size and Save, which fetches, decrypts and
/// writes it to the downloads folder on a worker thread, then says where it went.
fn draw_file_card(ui: &mut egui::Ui, theme: &Theme, cache: &mut ImageCache, att: &DmAttachment, plan: &Plan, row_bg: Color32) {
    let mut save = false;
    // Its type first, always (widgets/file_badge.rs): from what is inside once saved, else its name.
    let file_type = match cache.downloaded_path(&plan.key) {
        Some(path) => crate::net::file_risk::file_type_saved(&att.name, path),
        None => crate::net::file_risk::file_type(&att.name, None),
    };
    Frame::NONE
        .fill(row_bg)
        .inner_margin(egui::Margin { left: INDENT as i8, right: 8, top: 2, bottom: 4 })
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            Frame::NONE
                .fill(theme.bg_card())
                .stroke(Stroke::new(1.0_f32, theme.border()))
                .corner_radius(CornerRadius::same(4))
                .inner_margin(egui::Margin::symmetric(8, 6))
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(theme.spacing_sm, theme.spacing_xs);
                    ui.horizontal(|ui| {
                        widgets::file_badge::show(ui, theme, &file_type);
                        ui.label(RichText::new(&att.name).size(theme.font_size_small).color(theme.text_primary()));
                        ui.label(RichText::new(size_words(att.size)).size(theme.font_size_small).color(theme.text_muted()));
                        if cache.is_saving(&plan.key) {
                            ui.label(RichText::new(t("chat.attach_view.saving")).size(theme.font_size_small).color(theme.text_muted()));
                            // Keep drawing until the worker reports, or "Saved to" waits for the mouse.
                            ui.ctx().request_repaint_after(std::time::Duration::from_millis(200));
                        } else if widgets::Button::secondary(t("common.save")).size(widgets::ButtonSize::Small).hint("chat.attach_view.save_hint").show(ui, theme) {
                            save = true;
                        }
                    });
                    // The word of caution (net/file_risk.rs, 2026-10-17): by its name until it is
                    // saved, then by what is inside too. A private file is encrypted before it is
                    // uploaded, so the server never saw its real name or contents: this check, on the
                    // receiving side, is the only one it gets.
                    let saved = cache.downloaded_path(&plan.key).map(|p| p.to_path_buf());
                    if let Some(caution) = caution(att, saved.as_deref()) {
                        widgets::file_caution::show(ui, theme, &caution);
                    }
                    if let Show::AskOtherWebsite(host) = &plan.show {
                        let note = tf("chat.public_files.saving_shows", &[("host", host)]);
                        ui.label(RichText::new(note).size(theme.font_size_small).color(theme.text_muted()));
                    }
                    if cache.save_failed(&plan.key) {
                        ui.label(RichText::new(t("chat.attach_view.cannot_open")).size(theme.font_size_small).color(theme.danger()));
                    } else if let Some(path) = &saved {
                        ui.horizontal_wrapped(|ui| {
                            let words = tf("chat.public_files.saved_to", &[("path", &path.display())]);
                            ui.label(RichText::new(words).size(theme.font_size_small).color(theme.success()));
                            if widgets::Button::secondary(t("chat.transfer_rows.show_in_folder")).size(widgets::ButtonSize::Small).hint("chat.public_files.show_in_folder_hint").show(ui, theme) {
                                crate::gui::widgets::file_caution::show_in_folder(path);
                            }
                        });
                    }
                });
        });
    if save {
        let (url, k, n, name, kept) = (plan.url.clone(), att.k.clone(), att.n.clone(), att.name.clone(), plan.kept.clone());
        let dir = crate::gui::widgets::image_cache::default_downloads_dir();
        // A gift's note goes beside the file once the file is saved (never before: a file that
        // does not open leaves nothing), for `just intake` to read.
        let note = plan.given.as_ref().map(|o| given_note_json(att, o));
        cache.save_with(&plan.key, move || {
            let saved = save_file(&url, &k, &n, &name, &dir, kept.as_ref(), |url, max, file| crate::gui::widgets::image_cache::download_to(url, max, file))?;
            if let Some(note) = note {
                if let Err(e) = std::fs::write(given_note_path(&saved), note) {
                    log::warn!("The gift's note could not be written beside the saved file: {e}");
                }
            }
            Ok(saved)
        });
    }
}

#[cfg(test)]
#[path = "attach_view_tests.rs"]
mod tests;
#[cfg(test)]
#[path = "attach_view_kept_tests.rs"]
mod kept_tests;
