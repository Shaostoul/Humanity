//! Peer-to-peer trades, guarded by both people confirming, and the order book's sell orders.
//!
//! NOT ESCROW. The server holds nobody's items: each player's backpack lives in their own game and
//! their own save. This file keeps each trade's record (who, the two offers, the two confirmations,
//! the status), and what guards a trade is that it completes only when both people have confirmed
//! (`complete_trade`), a changed offer clears both confirmations (`update_trade_items`), a
//! confirmation counts only for the two offers the person was shown (`TradeRecord::offers`), and the
//! desktop game will not let you confirm items you no longer carry, withdrawing a confirmation
//! whose items have left the backpack (gui/pages/market_trades.rs `tick`). When a trade completes,
//! each player's own game hands over its side (`market_trades::settle_completed`).
//!
//! THE ORDER BOOK lets players post sell orders at a fixed price and others buy some or all of what
//! is left. A fill only RECORDS the sale (`fill_trade_order`: the count goes down, a history row is
//! written); no items and no money move, and the website says so when you buy.

use super::Storage;
use rusqlite::{params, OptionalExtension};

/// A trade record from the database.
#[derive(Debug, Clone)]
pub struct TradeRecord {
    pub id: String,
    pub initiator_key: String,
    pub recipient_key: String,
    pub status: String,
    pub initiator_items: String,
    pub recipient_items: String,
    pub initiator_confirmed: bool,
    pub recipient_confirmed: bool,
    pub created_at: i64,
    pub completed_at: Option<i64>,
    pub message: Option<String>,
}

impl TradeRecord {
    /// A number for the two offers as they stand, which a confirmation says back.
    pub fn offers(&self) -> String {
        let mut h = blake3::Hasher::new();
        for side in [&self.initiator_items, &self.recipient_items] {
            h.update(&(side.len() as u64).to_le_bytes());
            h.update(side.as_bytes());
        }
        h.finalize().to_hex().to_string()
    }
}

/// What came of somebody's confirmation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Confirmed {
    /// The trade is not under way, or not theirs.
    No,
    /// The offers are not the ones they were shown.
    Changed,
    One,
    Both,
}

fn map_trade_row(row: &rusqlite::Row) -> rusqlite::Result<TradeRecord> {
    Ok(TradeRecord {
        id: row.get(0)?,
        initiator_key: row.get(1)?,
        recipient_key: row.get(2)?,
        status: row.get(3)?,
        initiator_items: row.get(4)?,
        recipient_items: row.get(5)?,
        initiator_confirmed: row.get::<_, i32>(6)? != 0,
        recipient_confirmed: row.get::<_, i32>(7)? != 0,
        created_at: row.get(8)?,
        completed_at: row.get(9)?,
        message: row.get(10)?,
    })
}

impl Storage {
    // ── Trading methods ──

    /// Create a new trade between two parties.
    pub fn create_trade(
        &self,
        id: &str,
        initiator_key: &str,
        recipient_key: &str,
        message: Option<&str>,
    ) -> Result<(), rusqlite::Error> {
        let now = super::now_millis() as i64;
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO trades (id, initiator_key, recipient_key, status, initiator_items, recipient_items, initiator_confirmed, recipient_confirmed, created_at, message)
                 VALUES (?1, ?2, ?3, 'pending', '[]', '[]', 0, 0, ?4, ?5)",
                params![id, initiator_key, recipient_key, now, message],
            )?;
            Ok(())
        })
    }

    /// Get a trade by ID.
    pub fn get_trade(&self, id: &str) -> Result<Option<TradeRecord>, rusqlite::Error> {
        self.with_conn(|conn| {
            conn.query_row(
                "SELECT id, initiator_key, recipient_key, status, initiator_items, recipient_items,
                        initiator_confirmed, recipient_confirmed, created_at, completed_at, message
                 FROM trades WHERE id = ?1",
                params![id],
                map_trade_row,
            ).optional()
        })
    }

    /// Update items for one side of a trade.
    /// `side` must be "initiator" or "recipient".
    /// Resets both confirmation flags when items change.
    pub fn update_trade_items(
        &self,
        trade_id: &str,
        side: &str,
        items_json: &str,
    ) -> Result<bool, rusqlite::Error> {
        let col = match side {
            "initiator" => "initiator_items",
            "recipient" => "recipient_items",
            _ => return Ok(false),
        };
        self.with_conn(|conn| {
            let updated = conn.execute(
                &format!(
                    "UPDATE trades SET {} = ?1, initiator_confirmed = 0, recipient_confirmed = 0
                     WHERE id = ?2 AND status = 'active'",
                    col
                ),
                params![items_json, trade_id],
            )?;
            Ok(updated > 0)
        })
    }

    /// Set a trade's status to 'active' (accepted) or 'cancelled' (rejected).
    pub fn respond_to_trade(
        &self,
        trade_id: &str,
        accepted: bool,
    ) -> Result<bool, rusqlite::Error> {
        let new_status = if accepted { "active" } else { "cancelled" };
        self.with_conn(|conn| {
            let updated = conn.execute(
                "UPDATE trades SET status = ?1 WHERE id = ?2 AND status = 'pending'",
                params![new_status, trade_id],
            )?;
            Ok(updated > 0)
        })
    }

    /// Confirm a trade for one side, whose person was shown the offers `seen` (`TradeRecord::offers`).
    pub fn confirm_trade(&self, trade_id: &str, user_key: &str, seen: &str) -> Result<Confirmed, rusqlite::Error> {
        self.with_conn(|conn| {
            // Determine which side the user is.
            let trade: Option<TradeRecord> = conn.query_row(
                "SELECT id, initiator_key, recipient_key, status, initiator_items, recipient_items,
                        initiator_confirmed, recipient_confirmed, created_at, completed_at, message
                 FROM trades WHERE id = ?1 AND status = 'active'",
                params![trade_id],
                map_trade_row,
            ).optional()?;

            let trade = match trade {
                Some(t) => t,
                None => return Ok(Confirmed::No),
            };
            if user_key != trade.initiator_key && user_key != trade.recipient_key {
                return Ok(Confirmed::No);
            }
            if trade.offers() != seen {
                return Ok(Confirmed::Changed);
            }

            // Match into a fully-static SQL string per side (rather than
            // format!() with a column name) so the query is parameterized
            // end-to-end. The column names are already hardcoded constants;
            // this just removes the unsafe-pattern smell so the security
            // audit lint can't mistake it for SQL injection.
            // (Security audit 2026-05-03 H1.)
            if user_key == trade.initiator_key {
                conn.execute(
                    "UPDATE trades SET initiator_confirmed = 1 WHERE id = ?1",
                    params![trade_id],
                )?;
            } else {
                conn.execute(
                    "UPDATE trades SET recipient_confirmed = 1 WHERE id = ?1",
                    params![trade_id],
                )?;
            }

            // Check if both are now confirmed.
            let (ic, rc): (i32, i32) = conn.query_row(
                "SELECT initiator_confirmed, recipient_confirmed FROM trades WHERE id = ?1",
                params![trade_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?;

            Ok(if ic != 0 && rc != 0 { Confirmed::Both } else { Confirmed::One })
        })
    }

    /// Complete a trade (both confirmed). Sets status to 'completed'.
    pub fn complete_trade(&self, trade_id: &str) -> Result<bool, rusqlite::Error> {
        let now = super::now_millis() as i64;
        self.with_conn(|conn| {
            let updated = conn.execute(
                "UPDATE trades SET status = 'completed', completed_at = ?1
                 WHERE id = ?2 AND status = 'active'
                 AND initiator_confirmed = 1 AND recipient_confirmed = 1",
                params![now, trade_id],
            )?;
            Ok(updated > 0)
        })
    }

    /// Cancel a trade. Only allowed if not already completed.
    pub fn cancel_trade(&self, trade_id: &str, user_key: &str) -> Result<bool, rusqlite::Error> {
        self.with_conn(|conn| {
            let updated = conn.execute(
                "UPDATE trades SET status = 'cancelled'
                 WHERE id = ?1 AND status IN ('pending', 'active')
                 AND (initiator_key = ?2 OR recipient_key = ?2)",
                params![trade_id, user_key],
            )?;
            Ok(updated > 0)
        })
    }

    /// Get all trades for a user (as initiator or recipient).
    pub fn get_trades_for_user(&self, user_key: &str) -> Result<Vec<TradeRecord>, rusqlite::Error> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, initiator_key, recipient_key, status, initiator_items, recipient_items,
                        initiator_confirmed, recipient_confirmed, created_at, completed_at, message
                 FROM trades
                 WHERE initiator_key = ?1 OR recipient_key = ?1
                 ORDER BY created_at DESC
                 LIMIT 50"
            )?;
            let rows = stmt.query_map(params![user_key], map_trade_row)?;
            rows.collect()
        })
    }
}

// ── Order Book types ──

/// A sell order on the order book.
#[derive(Debug, Clone, serde::Serialize)]
pub struct TradeOrder {
    pub id: i64,
    pub seller_key: String,
    pub item_type: String,
    pub item_id: String,
    pub quantity: i64,
    pub remaining_qty: i64,
    pub price_per_unit: f64,
    pub currency: String,
    pub status: String,
    pub created_at: i64,
    pub filled_at: Option<i64>,
}

/// A completed trade from the history ledger.
#[derive(Debug, Clone, serde::Serialize)]
pub struct TradeHistoryRecord {
    pub id: i64,
    pub order_id: i64,
    pub buyer_key: String,
    pub seller_key: String,
    pub item_type: String,
    pub item_id: String,
    pub quantity: i64,
    pub price_per_unit: f64,
    pub total_price: f64,
    pub timestamp: i64,
}

fn map_order_row(row: &rusqlite::Row) -> rusqlite::Result<TradeOrder> {
    Ok(TradeOrder {
        id: row.get(0)?,
        seller_key: row.get(1)?,
        item_type: row.get(2)?,
        item_id: row.get(3)?,
        quantity: row.get(4)?,
        remaining_qty: row.get(5)?,
        price_per_unit: row.get(6)?,
        currency: row.get(7)?,
        status: row.get(8)?,
        created_at: row.get(9)?,
        filled_at: row.get(10)?,
    })
}

fn map_history_row(row: &rusqlite::Row) -> rusqlite::Result<TradeHistoryRecord> {
    Ok(TradeHistoryRecord {
        id: row.get(0)?,
        order_id: row.get(1)?,
        buyer_key: row.get(2)?,
        seller_key: row.get(3)?,
        item_type: row.get(4)?,
        item_id: row.get(5)?,
        quantity: row.get(6)?,
        price_per_unit: row.get(7)?,
        total_price: row.get(8)?,
        timestamp: row.get(9)?,
    })
}

impl Storage {
    // ── Order Book methods ──

    /// Post a new sell order to the order book.
    pub fn create_trade_order(
        &self,
        seller_key: &str,
        item_type: &str,
        item_id: &str,
        quantity: i64,
        price_per_unit: f64,
        currency: &str,
    ) -> Result<i64, rusqlite::Error> {
        let now = super::now_millis() as i64;
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO trade_orders (seller_key, item_type, item_id, quantity, remaining_qty, price_per_unit, currency, status, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?4, ?5, ?6, 'open', ?7)",
                params![seller_key, item_type, item_id, quantity, price_per_unit, currency, now],
            )?;
            Ok(conn.last_insert_rowid())
        })
    }

    /// Cancel an open order. Only the seller can cancel their own order.
    pub fn cancel_trade_order(
        &self,
        order_id: i64,
        seller_key: &str,
    ) -> Result<bool, rusqlite::Error> {
        self.with_conn(|conn| {
            let updated = conn.execute(
                "UPDATE trade_orders SET status = 'cancelled'
                 WHERE id = ?1 AND seller_key = ?2 AND status = 'open'",
                params![order_id, seller_key],
            )?;
            Ok(updated > 0)
        })
    }

    /// Fill (buy from) an order. Supports partial fills.
    /// Returns the trade history record ID on success, or an error message.
    pub fn fill_trade_order(
        &self,
        order_id: i64,
        buyer_key: &str,
        quantity: i64,
    ) -> Result<i64, String> {
        let now = super::now_millis() as i64;
        self.with_conn_mut(|conn| {
            let tx = conn.transaction().map_err(|e| e.to_string())?;

            // Fetch the order.
            let order: TradeOrder = tx.query_row(
                "SELECT id, seller_key, item_type, item_id, quantity, remaining_qty,
                        price_per_unit, currency, status, created_at, filled_at
                 FROM trade_orders WHERE id = ?1 AND status = 'open'",
                params![order_id],
                map_order_row,
            ).map_err(|_| "Order not found or not open.".to_string())?;

            // Can't buy from yourself.
            if order.seller_key == buyer_key {
                return Err("Cannot fill your own order.".to_string());
            }

            if quantity <= 0 {
                return Err("Quantity must be positive.".to_string());
            }

            if quantity > order.remaining_qty {
                return Err(format!(
                    "Requested {} but only {} remaining.",
                    quantity, order.remaining_qty
                ));
            }

            let total_price = quantity as f64 * order.price_per_unit;
            let new_remaining = order.remaining_qty - quantity;

            // Update order remaining quantity (and status if fully filled).
            if new_remaining == 0 {
                tx.execute(
                    "UPDATE trade_orders SET remaining_qty = 0, status = 'filled', filled_at = ?1
                     WHERE id = ?2",
                    params![now, order_id],
                ).map_err(|e| e.to_string())?;
            } else {
                tx.execute(
                    "UPDATE trade_orders SET remaining_qty = ?1 WHERE id = ?2",
                    params![new_remaining, order_id],
                ).map_err(|e| e.to_string())?;
            }

            // Record the trade in history.
            tx.execute(
                "INSERT INTO trade_history (order_id, buyer_key, seller_key, item_type, item_id, quantity, price_per_unit, total_price, timestamp)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    order_id, buyer_key, order.seller_key,
                    order.item_type, order.item_id,
                    quantity, order.price_per_unit, total_price, now
                ],
            ).map_err(|e| e.to_string())?;

            let history_id = tx.last_insert_rowid();
            tx.commit().map_err(|e| e.to_string())?;
            Ok(history_id)
        })
    }

    /// Get open sell orders for an item type, sorted by price (lowest first), without those of anyone the
    /// market leaves out (marketplace.rs `KEPT_OUT`).
    pub fn get_open_orders(
        &self,
        item_type: &str,
    ) -> Result<Vec<TradeOrder>, rusqlite::Error> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(&format!(
                "SELECT id, seller_key, item_type, item_id, quantity, remaining_qty,
                        price_per_unit, currency, status, created_at, filled_at
                 FROM trade_orders
                 WHERE item_type = ?1 AND status = 'open' AND lower(seller_key) NOT IN ({})
                 ORDER BY price_per_unit ASC, created_at ASC
                 LIMIT 200",
                super::KEPT_OUT
            ))?;
            let rows = stmt.query_map(params![item_type], map_order_row)?;
            rows.collect()
        })
    }

    /// Get trade history for a user (as buyer or seller), most recent first.
    pub fn get_trade_history(
        &self,
        user_key: &str,
        limit: usize,
    ) -> Result<Vec<TradeHistoryRecord>, rusqlite::Error> {
        let limit = limit.min(200) as i64;
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, order_id, buyer_key, seller_key, item_type, item_id,
                        quantity, price_per_unit, total_price, timestamp
                 FROM trade_history
                 WHERE buyer_key = ?1 OR seller_key = ?1
                 ORDER BY timestamp DESC
                 LIMIT ?2"
            )?;
            let rows = stmt.query_map(params![user_key, limit], map_history_row)?;
            rows.collect()
        })
    }

    /// Get the latest trade price for an item type.
    pub fn get_market_price(
        &self,
        item_type: &str,
    ) -> Result<Option<f64>, rusqlite::Error> {
        self.with_conn(|conn| {
            conn.query_row(
                "SELECT price_per_unit FROM trade_history
                 WHERE item_type = ?1
                 ORDER BY timestamp DESC
                 LIMIT 1",
                params![item_type],
                |row| row.get(0),
            ).optional()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fresh_db() -> Storage {
        Storage::open_temp("trading")
    }

    /// `who` confirms what the trade offers now.
    fn confirm(db: &Storage, who: &str) -> Confirmed {
        let seen = db.get_trade("t1").unwrap().unwrap().offers();
        db.confirm_trade("t1", who, &seen).unwrap()
    }

    /// Happy path: pending → active (accepted) → both confirm → complete.
    /// Verifies the canonical trade lifecycle.
    #[test]
    fn trade_happy_path() {
        let db = fresh_db();
        db.create_trade("t1", "alice", "bob", Some("hi")).unwrap();
        let t = db.get_trade("t1").unwrap().unwrap();
        assert_eq!(t.status, "pending");
        assert!(!t.initiator_confirmed && !t.recipient_confirmed);

        // Recipient accepts → active.
        assert!(db.respond_to_trade("t1", true).unwrap());
        assert_eq!(db.get_trade("t1").unwrap().unwrap().status, "active");

        // Items locked in by both sides.
        assert!(db.update_trade_items("t1", "initiator", r#"[{"id":"sword","qty":1}]"#).unwrap());
        assert!(db.update_trade_items("t1", "recipient", r#"[{"id":"gold","qty":50}]"#).unwrap());

        assert_eq!(confirm(&db, "alice"), Confirmed::One);
        assert_eq!(confirm(&db, "bob"), Confirmed::Both);

        // Complete succeeds, status flips to completed.
        assert!(db.complete_trade("t1").unwrap());
        let t = db.get_trade("t1").unwrap().unwrap();
        assert_eq!(t.status, "completed");
        assert!(t.completed_at.is_some());
    }

    /// Cannot complete a trade until BOTH sides have confirmed.
    /// Prevents one party committing the swap unilaterally.
    #[test]
    fn complete_requires_both_confirms() {
        let db = fresh_db();
        db.create_trade("t1", "alice", "bob", None).unwrap();
        db.respond_to_trade("t1", true).unwrap();

        // Only initiator confirmed.
        assert_eq!(confirm(&db, "alice"), Confirmed::One);

        // complete should refuse — both confirms not yet present.
        assert!(!db.complete_trade("t1").unwrap());
        assert_eq!(db.get_trade("t1").unwrap().unwrap().status, "active");
    }

    /// Double-complete is a no-op: you cannot complete a trade twice.
    /// Defends against replayed completion messages from a flaky network.
    #[test]
    fn complete_is_idempotent() {
        let db = fresh_db();
        db.create_trade("t1", "alice", "bob", None).unwrap();
        db.respond_to_trade("t1", true).unwrap();
        confirm(&db, "alice");
        confirm(&db, "bob");
        assert!(db.complete_trade("t1").unwrap(), "first complete returns true");
        assert!(!db.complete_trade("t1").unwrap(), "second complete returns false (status is now 'completed')");
    }

    /// Updating items AFTER both sides have confirmed resets BOTH confirmations.
    /// This is the lock-and-swap defence — Alice cannot pivot to a different
    /// item bundle after Bob has already signed off on the previous one.
    #[test]
    fn updating_items_resets_confirmations() {
        let db = fresh_db();
        db.create_trade("t1", "alice", "bob", None).unwrap();
        db.respond_to_trade("t1", true).unwrap();
        db.update_trade_items("t1", "initiator", r#"[{"id":"sword","qty":1}]"#).unwrap();
        db.update_trade_items("t1", "recipient", r#"[{"id":"gold","qty":50}]"#).unwrap();
        confirm(&db, "alice");
        confirm(&db, "bob");
        let t = db.get_trade("t1").unwrap().unwrap();
        assert!(t.initiator_confirmed && t.recipient_confirmed);

        // Alice swaps her offered items at the last moment.
        db.update_trade_items("t1", "initiator", r#"[{"id":"stick","qty":1}]"#).unwrap();
        let t = db.get_trade("t1").unwrap().unwrap();
        assert!(!t.initiator_confirmed && !t.recipient_confirmed,
            "any item change clears BOTH confirmations — protects the counterparty");

        // Bob now must re-confirm; complete is rejected until he does.
        assert!(!db.complete_trade("t1").unwrap());
    }

    /// A CONFIRMATION IS FOR WHAT THE PERSON WAS SHOWN (2026-12-23): Bob's, on its way while Alice changes her offer, does
    /// not count for the changed one; nor does one that says nothing of what was seen. Once he has seen it, his counts.
    ///
    /// RED 2026-12-23 with each of: a confirmation of anything counts; the sides are run together.
    #[test]
    fn a_confirmation_counts_only_for_the_offers_it_saw() {
        let db = fresh_db();
        db.create_trade("t1", "alice", "bob", None).unwrap();
        db.respond_to_trade("t1", true).unwrap();
        db.update_trade_items("t1", "initiator", r#"[{"id":"sword","qty":1}]"#).unwrap();
        let saw = db.get_trade("t1").unwrap().unwrap().offers();
        db.update_trade_items("t1", "initiator", r#"[{"id":"stick","qty":1}]"#).unwrap();
        for seen in [saw.as_str(), ""] {
            assert_eq!(db.confirm_trade("t1", "bob", seen).unwrap(), Confirmed::Changed);
        }
        assert!(!db.get_trade("t1").unwrap().unwrap().recipient_confirmed);
        assert_eq!(confirm(&db, "bob"), Confirmed::One);
        // The same line on the other side is another trade.
        let of = |a: &str, b: &str| TradeRecord { initiator_items: a.into(), recipient_items: b.into(), ..db.get_trade("t1").unwrap().unwrap() }.offers();
        assert_ne!(of("[1]", "[]"), of("[]", "[1]"));
    }

    /// Cancelled trades cannot be resurrected via complete — the cancel
    /// is final and prevents zombie completions racing in late.
    #[test]
    fn cancelled_trade_cannot_be_completed() {
        let db = fresh_db();
        db.create_trade("t1", "alice", "bob", None).unwrap();
        db.respond_to_trade("t1", true).unwrap();
        confirm(&db, "alice");
        confirm(&db, "bob");

        // Either party cancels.
        assert!(db.cancel_trade("t1", "alice").unwrap());
        assert_eq!(db.get_trade("t1").unwrap().unwrap().status, "cancelled");

        // Complete refuses — status is no longer 'active'.
        assert!(!db.complete_trade("t1").unwrap());
        assert_eq!(db.get_trade("t1").unwrap().unwrap().status, "cancelled");
    }

    /// A third party cannot confirm a trade they are not part of.
    /// Prevents an attacker from forcing a swap between two unrelated users.
    #[test]
    fn third_party_cannot_confirm() {
        let db = fresh_db();
        db.create_trade("t1", "alice", "bob", None).unwrap();
        db.respond_to_trade("t1", true).unwrap();

        assert_eq!(confirm(&db, "mallory"), Confirmed::No, "non-party confirm is a no-op");

        // Status unchanged.
        let t = db.get_trade("t1").unwrap().unwrap();
        assert!(!t.initiator_confirmed && !t.recipient_confirmed);
        assert_eq!(t.status, "active");
    }

    /// You cannot confirm a trade that's still pending (recipient hasn't
    /// accepted yet) — confirmations only apply to active trades.
    #[test]
    fn cannot_confirm_pending_trade() {
        let db = fresh_db();
        db.create_trade("t1", "alice", "bob", None).unwrap();
        // Status is 'pending' — recipient hasn't accepted.
        assert_eq!(confirm(&db, "alice"), Confirmed::No, "pending trades reject confirmation until accepted");
    }

    /// Rejected trades go to 'cancelled' and can't be completed afterward.
    #[test]
    fn rejected_trade_is_cancelled() {
        let db = fresh_db();
        db.create_trade("t1", "alice", "bob", None).unwrap();
        // Recipient rejects.
        assert!(db.respond_to_trade("t1", false).unwrap());
        assert_eq!(db.get_trade("t1").unwrap().unwrap().status, "cancelled");

        // Subsequent operations are no-ops.
        assert!(!db.respond_to_trade("t1", true).unwrap());
        assert!(!db.complete_trade("t1").unwrap());
    }

    /// `update_trade_items` rejects an unknown side string and reports false.
    #[test]
    fn update_items_rejects_unknown_side() {
        let db = fresh_db();
        db.create_trade("t1", "alice", "bob", None).unwrap();
        db.respond_to_trade("t1", true).unwrap();
        assert!(!db.update_trade_items("t1", "spectator", "[]").unwrap());
    }

    /// `get_trades_for_user` lists trades for either initiator or recipient,
    /// not for unrelated users.
    #[test]
    fn list_trades_filters_by_party() {
        let db = fresh_db();
        db.create_trade("t1", "alice", "bob",   None).unwrap();
        db.create_trade("t2", "alice", "carol", None).unwrap();
        db.create_trade("t3", "carol", "dave",  None).unwrap();

        let alice = db.get_trades_for_user("alice").unwrap();
        let alice_ids: Vec<&str> = alice.iter().map(|t| t.id.as_str()).collect();
        assert!(alice_ids.contains(&"t1") && alice_ids.contains(&"t2"));
        assert!(!alice_ids.contains(&"t3"));

        let dave = db.get_trades_for_user("dave").unwrap();
        let dave_ids: Vec<&str> = dave.iter().map(|t| t.id.as_str()).collect();
        assert_eq!(dave_ids, vec!["t3"]);
    }
}
