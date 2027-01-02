//! THE WORDS IN THE MAP'S BOTTOM CORNERS: where the camera is and how it moves, at the left, and the sky events seen from
//! Earth, now and coming, at the right. Moved out of `system_view.rs` 2027-01-01.

use egui::{Color32, Pos2, Rect};

use humanity_core::cosmos::{body_world_position_3d_au, find_body, M_PER_AU};
use humanity_core::i18n::{t, tf};
use crate::gui::theme::Theme;
use crate::gui::GuiState;

use super::camera::MapProjector;
use super::overlays;
use super::sky_events::{format_geo, subpoint_lat_lon_deg, ConjunctionTightness};
use super::time_bar::format_sim_time;
use super::{body_name, format_with_commas};

/// How far down a narrow canvas the sky events may begin, as a part of its height.
const NARROW_SKY_TOP: f32 = 0.68;

/// The clock and this frame's sky events: (seconds since J2000, the
/// conjunctions now, an eclipse now).
pub(super) type SkyNow<'a> = (f64, &'a [super::sky_events::ConjunctionEvent], Option<&'a super::sky_events::EclipseEvent>);

/// The camera lines at the bottom-left and the sky-events list at the
/// bottom-right, laid out first (so the names keep off them) and painted
/// last (so they sit on top).
pub(super) struct Hud {
    cam: (Pos2, std::sync::Arc<egui::Galley>),
    help: (Pos2, std::sync::Arc<egui::Galley>),
    sky: Vec<(Pos2, std::sync::Arc<egui::Galley>)>,
}

impl Hud {
    /// `sky` is the clock and this frame's sky events, while their switch is on.
    pub(super) fn layout(ui: &egui::Ui, theme: &Theme, state: &GuiState, rect: Rect, proj: &MapProjector, sky: Option<SkyNow>) -> Self {
        let font = egui::FontId::proportional(10.0);
        let wrap = (rect.width() - 16.0).max(40.0);
        let (yaw, pitch) = (state.tools.maps.camera.yaw.to_degrees(), state.tools.maps.camera.pitch.to_degrees());
        let cam_text = tf(
            "maps.camera.line",
            &[("distance", &format_distance(proj.pose.distance)), ("what", &anchor_name(&state.tools.maps)), ("yaw", &format!("{yaw:+.0}")), ("pitch", &format!("{pitch:+.0}"))],
        );
        let cam_g = ui.fonts_mut(|f| f.layout(cam_text, font.clone(), theme.text_muted(), wrap));
        let help_g = ui.fonts_mut(|f| {
            f.layout(t("maps.camera.controls").to_string(), font.clone(), theme.text_muted(), wrap)
        });
        let help_top = rect.bottom() - 8.0 - help_g.size().y;
        let cam_top = help_top - 2.0 - cam_g.size().y;
        let hud_w = cam_g.size().x.max(help_g.size().x);
        let lines = sky.map(|s| sky_lines(theme, state, s)).unwrap_or_default();
        let mut sky_galleys: Vec<_> = lines.into_iter().map(|(l, c)| ui.fonts_mut(|f| f.layout(l, font.clone(), c, wrap))).collect();
        let sky_w = sky_galleys.iter().map(|g| g.size().x).fold(0.0_f32, f32::max);
        // On the bottom edge when it clears the camera lines, else above them
        // (2026-09-27 snapshot review: on a narrow panel they shared the edge).
        let base = if hud_w + sky_w + 24.0 <= rect.width() { rect.bottom() - 8.0 } else { cam_top - 8.0 };
        // From the top down, each line as high as it is: one too wide for a phone takes two (it ran off the left edge). On a
        // narrow canvas the list keeps to the lowest part, under Find and the level picker, and leaves out the events furthest off.
        let highest = if rect.width() < overlays::NARROW_PX { rect.top() + rect.height() * NARROW_SKY_TOP } else { f32::MIN };
        let high = |g: &std::sync::Arc<egui::Galley>| g.size().y.max(14.0);
        while sky_galleys.len() > 1 && base - sky_galleys.iter().map(high).sum::<f32>() < highest {
            sky_galleys.pop();
        }
        // Nor the heading of what comes with nothing left under it.
        if sky_galleys.last().is_some_and(|g| g.text() == t("maps.sky.upcoming")) {
            sky_galleys.pop();
        }
        let mut y = base - sky_galleys.iter().map(high).sum::<f32>();
        let sky = sky_galleys
            .into_iter()
            .map(|g| {
                let at = Pos2::new(rect.right() - 8.0 - g.size().x, y);
                y += high(&g);
                (at, g)
            })
            .collect();
        Self { cam: (Pos2::new(rect.left() + 8.0, cam_top), cam_g), help: (Pos2::new(rect.left() + 8.0, help_top), help_g), sky }
    }

    pub(super) fn rects(&self) -> Vec<Rect> {
        std::iter::once(&self.cam).chain(std::iter::once(&self.help)).chain(self.sky.iter()).map(|(p, g)| Rect::from_min_size(*p, g.size())).collect()
    }

    pub(super) fn paint(self, paint: &egui::Painter) {
        for (p, g) in std::iter::once(self.cam).chain(std::iter::once(self.help)).chain(self.sky) {
            paint.galley(p, g, Color32::WHITE);
        }
    }
}

/// The sky-events readout's lines, top to bottom, with their colours: a
/// heading, the ring legend when a ring is on screen, any eclipse, the
/// tightest conjunctions now, and the next ones coming.
fn sky_lines(theme: &Theme, state: &GuiState, (sim_time, conjunctions, eclipse): SkyNow) -> Vec<(String, Color32)> {
    let mut lines: Vec<(String, Color32)> = vec![(t("maps.sky.title").to_string(), theme.text_primary())];
    if !conjunctions.is_empty() || eclipse.is_some() {
        lines.push((t("maps.sky.ring_legend").to_string(), theme.warning()));
    }
    if let Some(ev) = eclipse {
        lines.push((tf("maps.sky.eclipse_now", &[("kind", &ev.kind.label()), ("percent", &format!("{:.0}", (ev.coverage * 100.0).round())), ("deg", &format!("{:.3}", ev.separation_deg))]), theme.danger()));
        if let (Some(earth), Some(moon)) = (find_body("earth"), find_body("moon")) {
            let (lat, lon) = subpoint_lat_lon_deg(body_world_position_3d_au(moon, sim_time), body_world_position_3d_au(earth, sim_time), sim_time);
            lines.push((format!("  {}", tf("maps.sky.eclipse_shadow", &[("place", &format_geo(lat, lon))])), theme.warning()));
        }
    }
    let mut any = false;
    for ev in conjunctions.iter().take(3) {
        if eclipse.is_some() && (ev.body_a_id == "sun" || ev.body_b_id == "sun") && (ev.body_a_id == "moon" || ev.body_b_id == "moon") {
            continue;
        }
        let color = match ev.tightness {
            ConjunctionTightness::Occultation => theme.danger(),
            ConjunctionTightness::Tight | ConjunctionTightness::Conjunction => theme.warning(),
            ConjunctionTightness::Close => theme.text_secondary(),
        };
        lines.push((tf("maps.sky.pair_now", &[("a", &ev.body_a_name), ("b", &ev.body_b_name), ("deg", &format!("{:.2}", ev.angular_sep_deg)), ("how", &ev.tightness.label())]), color));
        any = true;
    }
    if !any && eclipse.is_none() {
        lines.push((t("maps.sky.quiet").to_string(), theme.text_muted()));
    }
    if !state.tools.maps.upcoming_events.is_empty() {
        lines.push((t("maps.sky.upcoming").to_string(), theme.text_muted()));
        for ue in state.tools.maps.upcoming_events.iter().take(5) {
            let delta = (ue.when_sim_seconds - sim_time).max(0.0);
            let when = if delta < 86_400.0 { tf("maps.sky.in_hours", &[("n", &format!("{:.0}", (delta / 3600.0).max(1.0)))]) } else { tf("maps.sky.in_days", &[("n", &format!("{:.0}", delta / 86_400.0))]) };
            let date = format_sim_time(ue.when_sim_seconds);
            let date = date.split("  ").next().unwrap_or(&date).to_string();
            let color = match ue.severity {
                2 => theme.danger(),
                1 => theme.warning(),
                _ => theme.text_secondary(),
            };
            lines.push((tf("maps.sky.upcoming_line", &[("when", &when), ("date", &date), ("what", &ue.label)]), color));
        }
    }
    lines
}

/// A distance as the HUD says it: metres, km, or AU.
fn format_distance(m: f64) -> String {
    if m < 1.0e4 {
        format!("{m:.0} m")
    } else if m < 1.0e10 {
        format!("{} km", format_with_commas((m / 1000.0).round() as i64))
    } else {
        format!("{:.2} AU", m / M_PER_AU)
    }
}

/// What the camera is anchored on, as the HUD names it.
fn anchor_name(maps: &crate::gui::state_types::MapsState) -> String {
    use super::camera::MapAnchor;
    match &maps.camera.anchor {
        MapAnchor::You => t("maps.camera.you").to_string(),
        MapAnchor::Me => match maps.me.as_ref() {
            Some(me) if me.aboard => tf("maps.camera.ship", &[("ship", &me.ship_name)]),
            Some(_) => t("maps.camera.you").to_string(),
            None => t("maps.camera.sun").to_string(),
        },
        MapAnchor::Aboard(_) => maps.find.chosen.as_ref().map(|f| f.name.clone()).unwrap_or_else(|| t("maps.find.aboard").to_string()),
        MapAnchor::Beside(_) => tf("maps.camera.near", &[("body", &maps.me.as_ref().map_or("", |me| me.ship_name.as_str()))]),
        MapAnchor::Body(id) => find_body(id).map(|b| b.shown.clone()).unwrap_or_else(|| id.clone()),
        MapAnchor::Point { body, .. } => tf("maps.camera.near", &[("body", &body_name(body))]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ON A PHONE THE SKY EVENTS STAY IN THE CANVAS AND UNDER THE LEVEL PICKER (2027-01-01: they ran off the left edge and through its
    /// buttons); on a desktop the whole list shows.
    #[test]
    fn the_sky_events_keep_to_their_corner() {
        let (ctx, theme, mut state) = (crate::gui::headless::context(), crate::gui::theme::load_theme(), GuiState::default());
        for n in 0..5 {
            state.tools.maps.upcoming_events.push(super::super::sky_events::UpcomingSkyEvent {
                when_sim_seconds: f64::from(n) * 9.0e6,
                label: "Jupiter + Moon 0.99 degrees apart (conjunction), low in the evening".into(),
                severity: 0,
            });
        }
        let mut drawn = Vec::new();
        for (w, h) in [(300.0, 460.0), (1700.0, 1100.0)] {
            let rect = Rect::from_min_size(Pos2::new(50.0, 40.0), egui::vec2(w, h));
            let _ = ctx.run_ui(egui::RawInput::default(), |ui| {
                let proj = MapProjector::new(state.tools.maps.camera.pose(&super::super::camera::MapScene::new(None, 0.0, false)), rect);
                let hud = Hud::layout(ui, &theme, &state, rect, &proj, Some((0.0, &[], None)));
                drawn.push((rect, hud.sky.iter().map(|(p, g)| Rect::from_min_size(*p, g.size())).collect::<Vec<_>>()));
            });
        }
        let (rect, phone) = &drawn[0];
        assert!(phone.len() > 1 && phone.iter().all(|r| rect.contains_rect(*r) && r.top() >= rect.top() + rect.height() * NARROW_SKY_TOP), "{phone:?}");
        assert!(phone.windows(2).all(|l| l[1].top() >= l[0].bottom() - 0.5), "one under the other: {phone:?}");
        assert_eq!(drawn[1].1.len(), 8, "a heading, nothing now, what comes, and five of them");
        // However low the canvas, its last line is never a heading with nothing under it.
        for h in (200..700).step_by(20) {
            let rect = Rect::from_min_size(Pos2::new(50.0, 40.0), egui::vec2(300.0, h as f32));
            let _ = ctx.run_ui(egui::RawInput::default(), |ui| {
                let proj = MapProjector::new(state.tools.maps.camera.pose(&super::super::camera::MapScene::new(None, 0.0, false)), rect);
                let hud = Hud::layout(ui, &theme, &state, rect, &proj, Some((0.0, &[], None)));
                assert_ne!(hud.sky.last().map(|(_, g)| g.text()), Some(t("maps.sky.upcoming")), "on a canvas {h} points high");
            });
        }
    }
}
