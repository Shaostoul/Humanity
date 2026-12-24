//! What a trade's two offers have to be (2026-12-23; docs/design/game-modes.md, "No stealing"). The operator, that day:
//! "Players are disallowed from stealing from each other through the game."
//!
//! Every line of an offer is an item of data/items.csv, under the name that file gives it: what a person reads is what
//! arrives. And a person confirms the two offers they were shown: each trade goes out with `offers`, a number for the
//! two as they stand, a confirmation says it back, and one for any others does not count.

use std::sync::LazyLock;

use humanity_core::embedded_data::load_data_or_embedded;
use humanity_systems::inventory::ItemRegistry;

use crate::relay::relay::TradeItem;
use crate::relay::storage::TradeRecord;

/// The most lines one side offers.
const MOST_LINES: usize = 40;

static ITEMS: LazyLock<ItemRegistry> = LazyLock::new(|| {
    load_data_or_embedded(&humanity_core::storage::data_dir(), "items.csv", |b| ItemRegistry::from_csv(b).map_err(|e| e.to_string())).unwrap_or_else(|e| {
        tracing::error!("Trades: items.csv does not read, so nothing can be offered: {e}");
        ItemRegistry::default()
    })
});

/// Every item there is, for a server to look an id up in.
pub(super) fn items() -> &'static ItemRegistry {
    &ITEMS
}

/// One side's offer as it is kept, or why it cannot be offered, in words.
pub fn checked(items: Vec<TradeItem>) -> Result<Vec<TradeItem>, String> {
    if items.len() > MOST_LINES {
        return Err(format!("A trade offer holds {MOST_LINES} lines at the most."));
    }
    let line = |i: TradeItem| match i.reference_id.as_ref().and_then(|id| ITEMS.items.get(id)) {
        Some(known) if i.quantity > 0 => Ok(TradeItem { item_type: "item".into(), name: known.name.clone(), description: String::new(), ..i }),
        _ => Err(format!("\"{}\" cannot be in a trade: offer items from your backpack, in the game.", humanity_core::text::prefix(&i.name, 60))),
    };
    items.into_iter().map(line).collect()
}

/// Is every line of both offers one that can be offered? (One from before 2026-12-23 may not be.)
pub fn both_hold(trade: &TradeRecord) -> Result<(), String> {
    for side in [&trade.initiator_items, &trade.recipient_items] {
        checked(serde_json::from_str(side).unwrap_or_default())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::relay::handlers::msg_handlers::{handle_trade_confirm, handle_trade_update_items};
    use crate::relay::relay::{RelayMessage, RelayState};
    use std::sync::Arc;

    fn line(name: &str, id: Option<&str>, quantity: u32) -> TradeItem {
        TradeItem { item_type: "gold".into(), name: name.into(), quantity, description: "as new".into(), reference_id: id.map(str::to_string), wear: Some(150), quality: Some(2) }
    }

    /// AN OFFER HOLDS ITEMS AND NOTHING ELSE (2026-12-23): under the name the item has, whatever it was sent as; its wear
    /// and grade kept; a name with no item behind it, an item there is none of, none of an item, and a list without end
    /// are refused.
    ///
    /// RED 2026-12-23 with each of: any name is taken; none of an item is taken.
    #[test]
    fn an_offer_holds_items_and_nothing_else() {
        let held = checked(vec![line("A gold bar", Some("rope_0"), 3)]).expect("a rope can be offered");
        let i = &held[0];
        assert_eq!((i.name.as_str(), i.description.as_str(), i.item_type.as_str(), i.quantity), ("Rope", "", "item", 3));
        assert_eq!((i.reference_id.as_deref(), i.wear, i.quality), (Some("rope_0"), Some(150), Some(2)));
        for bad in [line("A gold bar", None, 1), line("Rope", Some("no_such_thing"), 1), line("Rope", Some("rope_0"), 0)] {
            assert!(checked(vec![bad]).is_err());
        }
        assert!(checked((0..=MOST_LINES).map(|_| line("Rope", Some("rope_0"), 1)).collect()).is_err());
    }

    /// NOBODY CONFIRMS WHAT THEY WERE NOT SHOWN (2026-12-23), over the messages themselves: the name Alice makes up is
    /// not taken; Bob's confirmation of three ropes does not count once she offers one, and he is sent the trade again;
    /// with the number he was sent it counts, and the trade is done when Alice has done the same.
    ///
    /// RED 2026-12-23 with each of: a confirmation of anything counts; nobody is shown it again.
    #[test]
    fn nobody_confirms_what_they_were_not_shown() {
        let state = Arc::new(RelayState::new(crate::relay::storage::Storage::open_temp("trade_offers")));
        let rt = tokio::runtime::Runtime::new().unwrap();
        state.db.create_trade("t1", "alice", "bob", None).unwrap();
        state.db.respond_to_trade("t1", true).unwrap();
        let offer = |items: serde_json::Value| rt.block_on(handle_trade_update_items(&state, "alice", &serde_json::json!({ "trade_id": "t1", "items": items })));
        let now = || state.db.get_trade("t1").unwrap().unwrap();
        let ropes = |n: u32| serde_json::json!([{ "item_type": "item", "name": "Rope", "quantity": n, "reference_id": "rope_0" }]);
        offer(serde_json::json!([{ "item_type": "goods", "name": "A gold bar", "quantity": 1, "description": "" }]));
        assert_eq!(now().initiator_items, "[]", "a name with nothing behind it");

        offer(ropes(3));
        let saw = now().offers();
        offer(ropes(1));
        let mut heard = state.broadcast_tx.subscribe();
        let confirm = |who: &str, seen: &str| rt.block_on(handle_trade_confirm(&state, who, &serde_json::json!({ "trade_id": "t1", "seen": seen })));
        confirm("bob", &saw);
        assert!(!now().recipient_confirmed, "he saw three ropes");
        let mut told = Vec::new();
        while let Ok(m) = heard.try_recv() {
            if let RelayMessage::Private { to, message } = m {
                told.extend((to == "bob").then_some(message));
            }
        }
        let number = now().offers();
        assert!(told.iter().any(|m| m.starts_with("__trade_data__:") && m.contains(&number)), "he is shown it again: {told:?}");
        assert!(told.iter().any(|m| m.contains("changed before you confirmed")), "and told why: {told:?}");
        confirm("bob", &number);
        assert!(now().recipient_confirmed && now().status == "active");
        confirm("alice", &number);
        assert_eq!(now().status, "completed");
    }
}
