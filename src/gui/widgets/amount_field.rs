//! One control for picking an amount of an item (ore-to-parts.md rung 1): a whole number of things
//! counted each, or a weight of a material, said and typed as people say it ("3.5 kg", "500 g",
//! "1.2 t"). Drag it, or click it and type. The words and the reading are `humanity_core::amount`'s;
//! the website's twin is `web/shared/amount.js`.

use humanity_core::amount;

use super::hint::Hint;

/// A draggable, typeable amount of `item_id` between one and `max` (one gram, for a material).
pub fn amount_field(ui: &mut egui::Ui, item_id: &str, n: &mut u32, max: u32) -> egui::Response {
    let max = max.max(1);
    *n = (*n).clamp(1, max);
    // A drag of a hand's width crosses about the whole range, whatever the pile's size.
    let speed = (f64::from(max) / 400.0).max(0.05);
    let (shown, typed) = (item_id.to_string(), item_id.to_string());
    ui.add(
        egui::DragValue::new(n)
            .range(1..=max)
            .speed(speed)
            .custom_formatter(move |v, _| amount::exact(&shown, v.max(0.0) as u32))
            .custom_parser(move |s| amount::parse(&typed, s).map(f64::from)),
    )
    .hint("widgets.amount_hint")
}
