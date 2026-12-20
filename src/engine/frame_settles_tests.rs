// Child of engine/frame_settles.rs: the settle's tests. The player's health into the GUI, and the
// attack alert a drop raises (BUG-569, 2026-12-20). Each test was seen failing once on purpose;
// what it saw red is at the test.

use super::*;
use crate::gui::attack_alert;

/// A hit taken with a page open: the frame's health settle sees the drop and raises the attack
/// alert, which shows on the page and ends 3 real seconds later; the same health, or a rise
/// (eating, healing), raises none. Seen red on 2026-12-20 with the drop's test turned round
/// (`current > player_health`): "a fall of 10 points raised no alert".
#[test]
fn a_drop_in_health_raises_the_alert_on_a_page() {
    let theme = crate::gui::theme::load_theme();
    let mut gs = GuiState::default();
    settle_health(&mut gs, 100.0, 100.0);
    attack_alert::settle(&mut gs.acting);
    assert!(!gs.acting.attack_pulse_active, "the first reading raised an alert");
    settle_health(&mut gs, 100.0, 100.0);
    assert!(!gs.acting.attack_pulse_active, "the same health raised an alert");
    settle_health(&mut gs, 90.0, 100.0);
    attack_alert::settle(&mut gs.acting);
    assert!(gs.acting.attack_pulse_active, "a fall of 10 points raised no alert");
    assert!(attack_alert::now(&theme, &gs.acting, true).is_some(), "the alert shows on the page");
    assert_eq!((gs.world.player_health, gs.world.player_health_max), (90.0, 100.0), "the GUI reads the new health");
    attack_alert::shift_clock(attack_alert::SECONDS + 0.5);
    attack_alert::settle(&mut gs.acting);
    assert!(!gs.acting.attack_pulse_active, "the alert ended 3 s after the hit");
    settle_health(&mut gs, 95.0, 100.0);
    assert!(!gs.acting.attack_pulse_active, "healing raised an alert");
}
