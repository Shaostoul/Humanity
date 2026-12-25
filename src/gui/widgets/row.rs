//! Universal message/item row widget.
//!
//! Layout (v0.95 — consistent-indent Discord-style):
//!
//!   [ICON] **Shaostoul** 12:34 · first message text
//!          12:35 · continuation (same sender, no name, same indent)
//!          12:36 · another continuation
//!   [ICON] **Other**      12:40 · new sender starts here
//!
//! The icon square is a fixed 32 px for every sender so all message text
//! aligns vertically at the same x for every user and every line. No
//! wrap-around-the-userbox — every line starts at one indent and wraps at
//! the right edge of the column. Continuation rows draw no icon but keep
//! the same indent so they align with the first message above.
//!
//! All sizing and fonts come from `Theme` so changes in theme.ron restyle
//! the whole chat at once.

use egui::{Color32, Rect, CornerRadius, Sense, Stroke, Vec2};
use egui::epaint::StrokeKind;
use crate::gui::theme::Theme;

/// Who a row is from, as it shows them.
pub struct Sender<'a> {
    /// The letter on their picture, and the picture's colour.
    pub letter: char,
    pub picture: Color32,
    /// Their name and its ink (theme/people.rs).
    pub name: &'a str,
    pub ink: Color32,
    /// The badge of their role, after the name, as the website has it.
    pub badge: Option<super::role_badge::RoleBadge>,
}

impl Sender<'_> {
    /// The name, then two spaces with room before them for the badge: what stands before the time.
    fn append(&self, job: &mut egui::text::LayoutJob, theme: &Theme, badge_room: f32) {
        let format = |size, color| egui::TextFormat { font_id: egui::FontId::proportional(size), color, ..Default::default() };
        job.append(self.name, 0.0, format(theme.name_size, self.ink));
        job.append("  ", badge_room, format(theme.body_size, theme.text_muted()));
    }
}

/// The space between a name and its badge.
const BADGE_GAP: f32 = 4.0;

/// Interpunct separator between timestamp and message content.
pub const INTERPUNCT: &str = " \u{00B7} "; // ` · `

// The avatar/userbox column size and its gap to the message text now live in
// the shared theme (data/gui/theme.ron → theme.avatar_size / theme.avatar_gap)
// so the web view and native read ONE source — gen-theme-css.js emits them as
// --avatar-size / --avatar-gap. Access via the `theme` param inside
// message_row. Changing avatar_size shifts every message's indent consistently.

/// Render a universal row with optional userbox and word-wrapped content.
///
/// `show_header` true  = first message of a sender group; draws userbox.
/// `show_header` false = continuation from same sender; no userbox but
///                       text starts at the same x offset so it aligns.
///
/// First row includes the sender's name in bold before the timestamp.
/// Continuation rows just show `timestamp · content`.
/// Render a universal row with optional userbox + word-wrapped content +
/// optional reserved space for a "timestamp pill" widget the caller
/// paints over the returned `pill_rect`.
///
/// `pill_width` (NEW v0.184): width in pixels to reserve between the
/// name (or row start, for continuation rows) and the content text. Pass
/// 0.0 to preserve the legacy inline-timestamp behavior. When > 0:
/// - the timestamp text is OMITTED from the in-row layout job (caller's
///   pill is expected to render it)
/// - the row reserves `pill_width` of horizontal space at the pill's
///   anchor point so content wraps cleanly to its right
/// - `pill_rect` in the response gives the caller the exact rect to
///   paint into (top-aligned with the row, height = first line height).
pub fn message_row(
    ui: &mut egui::Ui,
    theme: &Theme,
    who: &Sender,
    timestamp: &str,
    content: &str,
    show_header: bool,
    bg_color: Color32,
    channeling: bool,
    pill_width: f32,
    // Char ranges within `content` to render as clickable @mention
    // highlights (accent color). Each is `(char_start, char_len)`
    // relative to `content`. The caller resolves which range maps to
    // which user; `message_row` just colors them + reports which one
    // was clicked via `MessageRowResponse.clicked_mention`. v0.236.
    mention_ranges: &[(usize, usize)],
    // Inline formatting spans from `widgets::msg_format::parse` (v0.702):
    // bold/italic/code/strike styling + clickable links. Char-indexed into
    // `content` (the caller passes the already-stripped display text).
    // Links report clicks via `MessageRowResponse.clicked_link` (an index
    // into the Link spans, counted in order of appearance).
    format_spans: &[crate::gui::widgets::msg_format::FormatSpan],
) -> MessageRowResponse {
    let full_width = ui.available_width();
    let border_color = theme.border();
    let text_color = theme.text_primary();
    let bw = crate::gui::theme::LINE;
    let body_font = theme.body_size;

    // Constant content offset for every sender, every line — this is the
    // alignment invariant that keeps the channel visually tidy.
    let content_left_offset = theme.avatar_size + theme.avatar_gap;
    let content_width = (full_width - content_left_offset - 4.0).max(100.0);

    // Strip " UTC" so timestamps are tight.
    let ts_clean = timestamp.trim().trim_end_matches(" UTC").trim().to_string();
    let use_pill = pill_width > 0.0;

    // Build the text galley using a LayoutJob so we can bold the name only
    // on header rows and keep the rest at the normal weight.
    use egui::text::LayoutJob;
    let mut job = LayoutJob::default();
    job.wrap.max_width = content_width;

    // Count of chars appended BEFORE `content` — needed to map a clicked
    // galley char index back to a content-relative index for mention
    // hit-testing.
    let mut prefix_chars: usize = 0;

    let name = who.name;
    let badge = who.badge.as_ref().filter(|_| show_header && !name.is_empty());
    let badge_wide = badge.map_or(0.0, |b| b.size(ui, theme).x);
    let badge_room = if badge.is_some() { 0.0 * (BADGE_GAP + badge_wide) } else { 0.0 };
    if show_header && !name.is_empty() {
        who.append(&mut job, theme, badge_room);
        prefix_chars += name.chars().count() + 2;
    }
    // Inline timestamp (legacy behavior) only when pill_width == 0.
    // When the caller is painting a pill instead, omit timestamp + interpunct
    // here so the pill displays it. We leave a SPACE (taking pill_width worth
    // of horizontal advance) between name and content; the caller paints the
    // pill on top of that gap.
    if !use_pill && !ts_clean.is_empty() {
        job.append(
            &ts_clean,
            0.0,
            egui::TextFormat {
                font_id: egui::FontId::proportional(theme.small_size),
                color: theme.text_muted(),
                ..Default::default()
            },
        );
        job.append(
            INTERPUNCT,
            0.0,
            egui::TextFormat {
                font_id: egui::FontId::proportional(body_font),
                color: theme.text_muted(),
                ..Default::default()
            },
        );
        prefix_chars += ts_clean.chars().count() + INTERPUNCT.chars().count();
    } else if use_pill {
        // Reserve EXACTLY pill_width worth of layout space using transparent
        // spaces. We must measure the space's actual rendered width or our
        // estimate will be off and message text will overlap the pill.
        // Measured per-call in case the body font / theme changes.
        let space_w = ui.fonts_mut(|f| {
            f.layout_no_wrap(
                " ".to_string(),
                egui::FontId::proportional(body_font),
                Color32::TRANSPARENT,
            )
        }).size().x.max(1.0);
        // pill_width PLUS a gap: reserving exactly the pill's width put the
        // message's first letter flush against the pill's right edge (the
        // name side already gets its two-space gap in the prefix above).
        let reserve = pill_width + theme.spacing_sm;
        let n = ((reserve / space_w).ceil() as usize).max(1);
        job.append(
            &" ".repeat(n),
            0.0,
            egui::TextFormat {
                font_id: egui::FontId::proportional(body_font),
                color: Color32::TRANSPARENT,
                ..Default::default()
            },
        );
        prefix_chars += n;
    }
    // Append `content` with per-char styling merged from BOTH the mention
    // ranges and the msg_format spans (v0.702: bold/italic/code/strike +
    // links). Shared with the in-world HUD chat feed (2026-09-27), so the
    // two surfaces draw the same message the same way.
    append_formatted(&mut job, theme, content, mention_ranges, format_spans, body_font, text_color);

    // Laid out with a placeholder in each emoji that has a picture (widgets/emoji/inline.rs,
    // docs/design/emoji.md rung 3); exactly `painter.layout_job(job)` while none does.
    let (galley, emoji_pictures) = crate::gui::widgets::emoji::layout(ui.ctx(), job);
    let text_h = galley.size().y;

    // For pill placement: re-lay just the "Name  " prefix to find where
    // the pill should anchor (right after the name on header rows; at
    // content_x for continuation rows).
    let pill_x_offset = if use_pill && show_header && !name.is_empty() {
        let mut prefix = LayoutJob::default();
        who.append(&mut prefix, theme, badge_room);
        // Measured as the row draws it: a name's emoji as the pack's pictures.
        crate::gui::widgets::emoji::layout(ui.ctx(), prefix).0.size().x
    } else {
        0.0
    };

    // Row height = just (text_h + 4), no avatar floor. The avatar is
    // painted in a DEFERRED post-pass (caller iterates over returned
    // `MessageRowResponse.deferred_avatar` after the message loop ends
    // and calls `paint_avatar` for each), so it can overflow into the
    // next row's territory without leaving an empty gap below short
    // single-line header rows. Operator feedback 2026-05-12 — "Yeah
    // Just working ... [GAP] As updates happen ... we want to get rid
    // of that gap / extra row".
    //
    // The previous behaviour was `min_h = icon_size + 6 = 38 px`, which
    // padded EVERY short header row to fit the 32×32 avatar — that's
    // what produced the visible gap below short messages.
    let min_h = 16.0;
    let row_h = (text_h + 4.0).max(min_h);

    let (full_rect, response) =
        ui.allocate_exact_size(Vec2::new(full_width, row_h), Sense::click());

    if !ui.is_rect_visible(full_rect) {
        if channeling {
            ui.ctx().request_repaint();
        }
        return MessageRowResponse {
            response,
            userbox_rect: Rect::NOTHING,
            pill_rect: Rect::NOTHING,
            deferred_avatar: None,
            clicked_mention: None,
            clicked_link: None,
        };
    }

    let painter = ui.painter();
    painter.rect_filled(full_rect, CornerRadius::same(4), bg_color);

    let hx = full_rect.min.x;
    let hy = full_rect.min.y;

    let mut userbox_hit = Rect::NOTHING;
    let mut deferred_avatar: Option<DeferredAvatar> = None;

    if show_header {
        // Userbox is a FIXED SQUARE (USERBOX_SIZE × USERBOX_SIZE) anchored
        // to the top-left of the row. May extend BELOW row_h when the
        // header row contains short single-line text (because we dropped
        // the avatar floor on row_h to eliminate the gap). The avatar
        // gets painted in a DEFERRED post-pass after all rows are
        // rendered, so the overflow into the next row's bg is invisible
        // (overflow gets painted on top of subsequent row bgs).
        userbox_hit = Rect::from_min_size(
            egui::pos2(hx, hy),
            Vec2::splat(theme.avatar_size),
        );
        deferred_avatar = Some(DeferredAvatar {
            rect: userbox_hit,
            letter: who.letter,
            icon_color: who.picture,
            channeling,
        });
    }
    let _ = bw;
    let _ = border_color;

    // Text content — fixed x offset for everyone so alignment is consistent.
    let content_x = hx + content_left_offset;
    let content_y = hy + 2.0;

    // Mention + link click hit-test — must run BEFORE painter.galley consumes
    // the galley. Map the click position → galley char index → content
    // char index (subtract prefix_chars) → which mention range / Link span.
    let mut clicked_mention: Option<usize> = None;
    let mut clicked_link: Option<usize> = None;
    let any_links = format_spans
        .iter()
        .any(|sp| matches!(sp.kind, crate::gui::widgets::msg_format::SpanKind::Link(_)));
    if response.clicked() && (!mention_ranges.is_empty() || any_links) {
        if let Some(click_pos) = response.interact_pointer_pos() {
            let galley_origin = egui::pos2(content_x, content_y);
            let local = click_pos - galley_origin;
            let cursor = galley.cursor_from_pos(local);
            let gi = cursor.index.0;
            if gi >= prefix_chars {
                let ci = gi - prefix_chars;
                for (idx, &(start, len)) in mention_ranges.iter().enumerate() {
                    if ci >= start && ci < start + len {
                        clicked_mention = Some(idx);
                        break;
                    }
                }
                if clicked_mention.is_none() {
                    // clicked_link indexes into the LINK spans only, in
                    // order of appearance (the caller keeps a parallel
                    // Vec of URLs built the same way).
                    let mut link_idx = 0usize;
                    for sp in format_spans {
                        if matches!(sp.kind, crate::gui::widgets::msg_format::SpanKind::Link(_)) {
                            if ci >= sp.start && ci < sp.start + sp.len {
                                clicked_link = Some(link_idx);
                                break;
                            }
                            link_idx += 1;
                        }
                    }
                }
            }
        }
    }

    painter.galley(egui::pos2(content_x, content_y), galley.clone(), text_color);
    crate::gui::widgets::emoji::paint(painter, egui::pos2(content_x, content_y), &galley, &emoji_pictures);
    if let Some(badge) = badge {
        // In the room before the two spaces, level with the name: where the first of them is drawn, less its own width.
        let after = galley.pos_from_cursor(egui::text::CCursor::new(name.chars().count()));
        badge.draw(ui, theme, content_x + after.left() - badge_wide, content_y + after.center().y, response.id.with("role"));
    }

    // Pill rect: anchored at content_x + name_width, height = first line of
    // content. Caller paints the actual pill contents (timestamp + Þ +
    // reactions) into this rect.
    let pill_rect = if use_pill {
        let pill_h = (theme.icon_size * 0.6).max(18.0).min(text_h);
        Rect::from_min_size(
            egui::pos2(content_x + pill_x_offset, content_y),
            Vec2::new(pill_width, pill_h),
        )
    } else {
        Rect::NOTHING
    };

    MessageRowResponse {
        response,
        userbox_rect: userbox_hit,
        pill_rect,
        deferred_avatar,
        clicked_mention,
        clicked_link,
    }
}

/// Append a chat message's DISPLAY text to `job`, styled from its inline
/// spans exactly as the Chat page draws it. The one place the dialect turns
/// into ink: `message_row` calls it for every chat row and the in-world HUD
/// feed (`pages::hud`) for its one-line preview, so a message cannot read one
/// way on the Chat page and another over the world.
///
/// `content` is the text AFTER `msg_format::parse` stripped its markers;
/// `mention_ranges` and `format_spans` are char ranges into it. A per-char
/// style mask is built from both, then runs of identical style are appended.
/// Mentions and links take the accent (links underlined); code is monospace
/// on `bg_card`; quotes are muted; bold is `text_strong`, since the app's font
/// has no bold face and brighter ink is the emphasis.
pub fn append_formatted(
    job: &mut egui::text::LayoutJob,
    theme: &Theme,
    content: &str,
    mention_ranges: &[(usize, usize)],
    format_spans: &[crate::gui::widgets::msg_format::FormatSpan],
    font_size: f32,
    text_color: Color32,
) {
    use crate::gui::widgets::msg_format::SpanKind;
    let chars: Vec<char> = content.chars().collect();
    const M_MENTION: u8 = 1;
    const M_BOLD: u8 = 2;
    const M_ITALIC: u8 = 4;
    const M_CODE: u8 = 8;
    const M_STRIKE: u8 = 16;
    const M_LINK: u8 = 32;
    const M_QUOTE: u8 = 64;
    let mut mask = vec![0u8; chars.len()];
    for &(start, len) in mention_ranges {
        for m in mask.iter_mut().skip(start).take(len) {
            *m |= M_MENTION;
        }
    }
    for sp in format_spans {
        let bit = match sp.kind {
            SpanKind::Bold => M_BOLD,
            SpanKind::Italic => M_ITALIC,
            SpanKind::Code => M_CODE,
            SpanKind::Strike => M_STRIKE,
            SpanKind::Link(_) => M_LINK,
            SpanKind::Quote | SpanKind::LinkSite => M_QUOTE,
        };
        for m in mask.iter_mut().skip(sp.start).take(sp.len) {
            *m |= bit;
        }
    }
    // A message holding kana or Hangul draws its Chinese characters in the Japanese or Korean
    // style (gui/fonts/mod.rs `cjk_family_for`); any other, in the interface language's.
    let text_family = crate::gui::fonts::cjk_family_for(content).unwrap_or(egui::FontFamily::Proportional);
    let fmt_for = |m: u8| -> egui::TextFormat {
        let family = if m & M_CODE != 0 {
            egui::FontFamily::Monospace
        } else {
            text_family.clone()
        };
        let color = if m & M_MENTION != 0 || m & M_LINK != 0 {
            theme.accent()
        } else if m & M_BOLD != 0 {
            theme.text_strong()
        } else if m & M_QUOTE != 0 {
            // Blockquote lines render muted, matching web's `.quote-block`, and so does the site
            // beside a named link (its `.link-site`).
            theme.text_muted()
        } else {
            text_color
        };
        egui::TextFormat {
            font_id: egui::FontId::new(font_size, family),
            color,
            italics: m & M_ITALIC != 0,
            underline: if m & M_LINK != 0 {
                Stroke::new(1.0_f32, theme.accent())
            } else {
                Stroke::NONE
            },
            strikethrough: if m & M_STRIKE != 0 {
                Stroke::new(1.0_f32, text_color)
            } else {
                Stroke::NONE
            },
            background: if m & M_CODE != 0 {
                theme.bg_card()
            } else {
                Color32::TRANSPARENT
            },
            ..Default::default()
        }
    };
    let mut run_start = 0usize;
    while run_start < chars.len() {
        let m = mask[run_start];
        let mut run_end = run_start + 1;
        while run_end < chars.len() && mask[run_end] == m {
            run_end += 1;
        }
        let text: String = chars[run_start..run_end].iter().collect();
        job.append(&text, 0.0, fmt_for(m));
        run_start = run_end;
    }
}

/// Response bundle for `message_row`.
pub struct MessageRowResponse {
    pub response: egui::Response,
    pub userbox_rect: Rect,
    /// Rect where the caller should paint the timestamp pill (when
    /// `pill_width > 0` was passed in). Empty rect when the pill was
    /// not requested.
    pub pill_rect: Rect,
    /// Avatar paint info for header rows. The caller MUST collect these
    /// and call `paint_avatar` for each after the message loop ends so
    /// the avatar's bottom isn't clipped by subsequent rows' bg fills
    /// (avatars are 32×32 but rows can now be as short as a single
    /// text line; the avatar overflows but post-pass paint covers it).
    pub deferred_avatar: Option<DeferredAvatar>,
    /// Index into the LINK spans (order of appearance) that was clicked,
    /// if any. The caller resolves it against its parallel URL list. v0.702.
    pub clicked_link: Option<usize>,
    /// Index into the `mention_ranges` slice that was clicked this
    /// frame, if any. The caller maps it back to a username and opens
    /// the user modal. v0.236.
    pub clicked_mention: Option<usize>,
}

/// Avatar info captured during a header row render, painted later in a
/// post-pass so the avatar's overflow into the next row stays visible.
#[derive(Clone)]
pub struct DeferredAvatar {
    pub rect: Rect,
    pub letter: char,
    pub icon_color: Color32,
    pub channeling: bool,
}

/// Paint a deferred avatar (stroke + filled circle + letter) at its
/// captured position. Call this for each `DeferredAvatar` AFTER the
/// message loop has finished so the avatar renders on top of any
/// subsequent row bgs that would otherwise clip its bottom edge.
pub fn paint_avatar(
    ui: &mut egui::Ui,
    theme: &Theme,
    avatar: &DeferredAvatar,
    ctx_time: f64,
) {
    let painter = ui.painter();
    let bw = crate::gui::theme::LINE;

    let pointer_pos = ui.ctx().input(|i| i.pointer.hover_pos());
    let hovered = pointer_pos
        .map(|p| avatar.rect.contains(p))
        .unwrap_or(false);

    let border_stroke = if avatar.channeling {
        rgb_from_time(ctx_time)
    } else if hovered {
        theme.nav_legacy_blue()
    } else {
        theme.border()
    };
    painter.rect_stroke(
        avatar.rect,
        theme.border_radius_widget,
        egui::Stroke::new(bw, border_stroke),
        StrokeKind::Inside,
    );

    let icon_r = (theme.icon_size * 0.38).max(6.0);
    let icon_center = avatar.rect.center();
    painter.circle_filled(icon_center, icon_r, avatar.icon_color);
    painter.text(
        icon_center,
        egui::Align2::CENTER_CENTER,
        &avatar.letter.to_uppercase().to_string(),
        egui::FontId::proportional(theme.name_size),
        Theme::ink_on(avatar.icon_color),
    );

    if avatar.channeling {
        ui.ctx().request_repaint();
    }
}

impl MessageRowResponse {
    /// True if this frame had a click landing on the userbox specifically.
    pub fn userbox_clicked(&self, ctx: &egui::Context) -> bool {
        if !self.response.clicked() {
            return false;
        }
        let click_pos = ctx.input(|i| i.pointer.interact_pos().unwrap_or_default());
        self.userbox_rect.contains(click_pos)
    }
}

/// Generate an RGB color cycling through the hue spectrum over time.
pub fn rgb_from_time(time: f64) -> Color32 {
    let hue = ((time * 30.0) % 360.0) as f32; // 12-second full cycle
    let s = 1.0_f32;
    let l = 0.5_f32;
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((hue / 60.0) % 2.0 - 1.0).abs());
    let m = l - c / 2.0;
    let (r, g, b) = if hue < 60.0 {
        (c, x, 0.0)
    } else if hue < 120.0 {
        (x, c, 0.0)
    } else if hue < 180.0 {
        (0.0, c, x)
    } else if hue < 240.0 {
        (0.0, x, c)
    } else if hue < 300.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };
    Color32::from_rgb( // theme-exempt: programmatic HSV-to-RGB (avatar hue from a name hash), not a theme color
        ((r + m) * 255.0) as u8,
        ((g + m) * 255.0) as u8,
        ((b + m) * 255.0) as u8,
    )
}
