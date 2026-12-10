//! The organisation door's rows (storage/org_rows.rs; D5 and D10 of
//! docs/reference/research/2026-12-08-org-round8/design.md). Each test was seen red first; the
//! message it printed is in its comment.

use super::*;
use rusqlite::params;

const ADA: &str = "ada_issuer_key";
const DAY: i64 = 20_800;

fn serial(n: u32) -> String {
    format!("{n:032x}")
}

/// ORG ROWS ARE APART FROM FRIENDSHIP ROWS, RELAY-DATED, DELETED AFTER THEIR DAY. A friendship
/// withdrawal at its ceiling leaves organisation rows free, and organisation rows never count
/// toward the friendship ceiling. Every write is dated by the relay's day plus 187. A row is
/// returned by `cert_list` and counts as withdrawn through its last day, and not after; the sweep
/// deletes it.
/// Seen red 2026-12-09 with the friendship count left without `AND org_until IS NULL`
/// (storage/friend_passes.rs): "assertion `left == right` failed: organisation rows never count
/// toward the friendship ceiling / left: 1 / right: 0".
#[test]
fn org_rows_are_apart_relay_dated_and_deleted_after_their_day() {
    let db = Storage::open_temp("org_rows_apart");
    assert_eq!(db.withdraw_org_pass(ADA, &serial(1), OrgKind::Switch, None, DAY).unwrap(), OrgWithdrawal::Recorded { org_until: DAY + 187 });
    assert_eq!(db.friend_cert_withdrawals_of(ADA), 0, "organisation rows never count toward the friendship ceiling");
    let rows = db.org_rows_of(ADA, DAY);
    assert_eq!(rows, vec![OrgRow { serial: serial(1), kind: OrgKind::Switch, org_until: DAY + 187, tag: None, under_until: None }]);
    assert!(db.org_pass_withdrawn(ADA, &serial(1), DAY + 187), "withdrawn through its last day");
    assert!(!db.org_pass_withdrawn(ADA, &serial(1), DAY + 188), "and not after");
    assert!(db.org_rows_of(ADA, DAY + 188).is_empty(), "cert_list no longer shows it");
    assert_eq!(db.expire_org_rows(DAY + 188).unwrap(), 1, "the sweep deletes it");
    // A friendship row holds its serial for good, and an organisation write over it changes nothing.
    db.withdraw_friend_cert(ADA, &serial(2), DAY).unwrap();
    assert_eq!(db.withdraw_org_pass(ADA, &serial(2), OrgKind::Removal, Some("t"), DAY).unwrap(), OrgWithdrawal::Friendship);
    assert!(db.org_pass_withdrawn(ADA, &serial(2), DAY + 1000), "a friendship row never lapses");
    assert!(db.org_rows_of(ADA, DAY).is_empty(), "cert_list shows no friendship row");
    // The friendship ceiling full: organisation rows still go in.
    let fp = db.friend_pass_withdrawal_fingerprint("full_key");
    db.with_conn_mut(|conn| {
        let tx = conn.transaction().unwrap();
        for i in 0..crate::relay::storage::FRIEND_CERT_WITHDRAWALS_MAX {
            tx.execute("INSERT INTO friend_cert_revocations (issuer_fingerprint, serial, revoked_day) VALUES (?1, ?2, 1)", params![fp, format!("f{i:031x}")]).unwrap();
        }
        tx.commit().unwrap();
    });
    assert_eq!(db.withdraw_org_pass("full_key", &serial(3), OrgKind::Switch, None, DAY).unwrap(), OrgWithdrawal::Recorded { org_until: DAY + 187 }, "organisations never spend the friendship ceiling");
    assert_eq!(db.withdraw_friend_cert("full_key", &serial(4), DAY).unwrap(), crate::relay::storage::FriendCertWithdrawal::TooMany, "and the friendship ceiling is still its own");
}

/// A REPEATED WITHDRAWAL MOVES `org_until` (S2): a switch and a removal alike, where a friendship
/// withdrawal's resend changes nothing. A repeated removal carries the newer tag.
/// Seen red 2026-12-09 with the repeated switch's UPDATE leaving `org_until` as it was: "assertion
/// `left == right` failed / left: 20987 / right: 21037".
#[test]
fn a_repeated_withdrawal_moves_org_until() {
    let db = Storage::open_temp("org_rows_repeat");
    db.withdraw_org_pass(ADA, &serial(1), OrgKind::Switch, None, DAY).unwrap();
    assert_eq!(db.withdraw_org_pass(ADA, &serial(1), OrgKind::Switch, None, DAY + 50).unwrap(), OrgWithdrawal::Moved { org_until: DAY + 237 });
    assert_eq!(db.org_rows_of(ADA, DAY)[0].org_until, DAY + 237);
    db.withdraw_org_pass(ADA, &serial(2), OrgKind::Removal, Some("tag-one"), DAY).unwrap();
    assert_eq!(db.withdraw_org_pass(ADA, &serial(2), OrgKind::Removal, Some("tag-two"), DAY + 10).unwrap(), OrgWithdrawal::Moved { org_until: DAY + 197 });
    let row = db.org_rows_of(ADA, DAY).into_iter().find(|r| r.serial == serial(2)).unwrap();
    assert_eq!((row.org_until, row.tag.as_deref()), (DAY + 197, Some("tag-two")), "the newer tag");
}

/// THE KINDS (S3) AND THE TAG. A tag is stored and returned. A removal never replaces a switch. A
/// switch over a removal row keeps the row's tag and its `org_until` as `under_until`; restoring
/// that switch brings the removal row back (its own tag and `org_until`) while that day is ahead,
/// and deletes the switch once it has passed; a switch with no tag is deleted. `cert_restore` of a
/// removal never removes a switch, and never touches a friendship row.
/// Seen red 2026-12-09 with `restore_org_pass` deleting every switch: "assertion `left == right`
/// failed: the removal row comes back / left: Deleted / right: BackToRemoval { org_until: 20987 }".
#[test]
fn a_switch_keeps_the_removal_row_beneath_it() {
    let db = Storage::open_temp("org_rows_kinds");
    db.withdraw_org_pass(ADA, &serial(1), OrgKind::Removal, Some("keeps-out"), DAY).unwrap();
    assert_eq!(db.org_rows_of(ADA, DAY)[0].tag.as_deref(), Some("keeps-out"), "the tag stored and returned");
    assert_eq!(db.withdraw_org_pass(ADA, &serial(1), OrgKind::Switch, None, DAY + 10).unwrap(), OrgWithdrawal::SwitchOverRemoval { org_until: DAY + 197 });
    assert_eq!(
        db.org_rows_of(ADA, DAY + 10),
        vec![OrgRow { serial: serial(1), kind: OrgKind::Switch, org_until: DAY + 197, tag: Some("keeps-out".into()), under_until: Some(DAY + 187) }],
        "the tag kept beneath the switch, the removal's day as under_until"
    );
    assert_eq!(db.withdraw_org_pass(ADA, &serial(1), OrgKind::Removal, Some("other"), DAY + 11).unwrap(), OrgWithdrawal::SwitchStands, "a removal never replaces a switch");
    assert_eq!(db.restore_org_pass(ADA, &serial(1), OrgKind::Removal, DAY + 12).unwrap(), OrgRestore::Nothing, "cert_restore of a removal never removes a switch");
    assert_eq!(db.restore_org_pass(ADA, &serial(1), OrgKind::Switch, DAY + 20).unwrap(), OrgRestore::BackToRemoval { org_until: DAY + 187 }, "the removal row comes back");
    assert_eq!(db.org_rows_of(ADA, DAY + 20), vec![OrgRow { serial: serial(1), kind: OrgKind::Removal, org_until: DAY + 187, tag: Some("keeps-out".into()), under_until: None }]);
    // Off again and on again after the removal row's own day: the switch is deleted.
    db.withdraw_org_pass(ADA, &serial(1), OrgKind::Switch, None, DAY + 30).unwrap();
    assert_eq!(db.restore_org_pass(ADA, &serial(1), OrgKind::Switch, DAY + 188).unwrap(), OrgRestore::Deleted, "the kept day has passed");
    assert!(db.org_rows_of(ADA, DAY + 188).is_empty());
    // A switch with no tag is deleted.
    db.withdraw_org_pass(ADA, &serial(2), OrgKind::Switch, None, DAY).unwrap();
    assert_eq!(db.restore_org_pass(ADA, &serial(2), OrgKind::Switch, DAY + 1).unwrap(), OrgRestore::Deleted);
    // Never a friendship row.
    db.withdraw_friend_cert(ADA, &serial(3), DAY).unwrap();
    assert_eq!(db.restore_org_pass(ADA, &serial(3), OrgKind::Switch, DAY).unwrap(), OrgRestore::Nothing, "cert_restore refuses a friendship row");
    assert!(db.friend_cert_withdrawn(ADA, &serial(3)), "the friendship withdrawal stands");
}

/// THE DELIVERY CRITIC'S LINE (v14 review, Item 1): "A switch over a removal row, withdrawn again
/// at under 90 days, keeps its `tag` and `under_until`; turned back on, it brings the removal row
/// back." A refresh that rewrote the row would lose the removal row beneath: the member's door open
/// 132 days instead of 1.
/// Seen red 2026-12-09 with the repeated switch written as a fresh switch (`tag = NULL, under_until =
/// NULL` in its UPDATE): "assertion `left == right` failed: the refresh keeps the removal row
/// beneath / left: OrgRow { .., org_until: 21097, tag: None, under_until: None } / right: OrgRow {
/// .., org_until: 21097, tag: Some(\"keeps-out\"), under_until: Some(20987) }"; and with that UPDATE
/// leaving `org_until` as it was: the same line, left `org_until: 20997`.
#[test]
fn a_refreshed_switch_keeps_the_removal_row_beneath() {
    let db = Storage::open_temp("org_rows_refresh");
    db.withdraw_org_pass(ADA, &serial(1), OrgKind::Removal, Some("keeps-out"), DAY).unwrap();
    db.withdraw_org_pass(ADA, &serial(1), OrgKind::Switch, None, DAY + 10).unwrap();
    // 100 days later fewer than 90 remain on the switch (DAY + 197): the app withdraws it again.
    assert_eq!(db.withdraw_org_pass(ADA, &serial(1), OrgKind::Switch, None, DAY + 110).unwrap(), OrgWithdrawal::Moved { org_until: DAY + 297 });
    assert_eq!(
        db.org_rows_of(ADA, DAY + 110)[0],
        OrgRow { serial: serial(1), kind: OrgKind::Switch, org_until: DAY + 297, tag: Some("keeps-out".into()), under_until: Some(DAY + 187) },
        "the refresh keeps the removal row beneath"
    );
    assert_eq!(db.restore_org_pass(ADA, &serial(1), OrgKind::Switch, DAY + 120).unwrap(), OrgRestore::BackToRemoval { org_until: DAY + 187 }, "turned back on, the removal row comes back");
}

/// A SWITCH NEVER LENGTHENS A REMOVAL ROW (v12-rules-switch P1, P2): turned off over a removal row
/// and back on, the member stays refused to that row's own day, not the switch's. And PLACES (S1):
/// 4,096 organisation rows at once; a new row of either kind pushes out the oldest removal row; a
/// switch is recorded with 4,096 removal rows on record; a new row is refused only when all are
/// switches. A pushed-out removal row's serial is no longer withdrawn.
/// Seen red 2026-12-09 with the row pushed out chosen by `org_until DESC, serial DESC`: "the oldest
/// removal row is pushed out"; and with `restore_org_pass` never bringing a removal row back:
/// "refused to the removal row's own day".
#[test]
fn places_push_out_the_oldest_removal_and_a_switch_never_lengthens_one() {
    let db = Storage::open_temp("org_rows_places");
    // The pushed-out case first: a removal on DAY (until DAY + 187), the switch over it on DAY + 100,
    // on again on DAY + 110: refused to DAY + 187, not DAY + 287.
    db.withdraw_org_pass(ADA, &serial(9), OrgKind::Removal, Some("t"), DAY).unwrap();
    db.withdraw_org_pass(ADA, &serial(9), OrgKind::Switch, None, DAY + 100).unwrap();
    db.restore_org_pass(ADA, &serial(9), OrgKind::Switch, DAY + 110).unwrap();
    assert!(db.org_pass_withdrawn(ADA, &serial(9), DAY + 187), "refused to the removal row's own day");
    assert!(!db.org_pass_withdrawn(ADA, &serial(9), DAY + 188), "and no longer than that row's own org_until");
    db.restore_org_pass(ADA, &serial(9), OrgKind::Removal, DAY + 110).unwrap();

    // Fill 4,096 removal rows, the oldest first (org_until rising with i).
    let fp = db.friend_pass_withdrawal_fingerprint(ADA);
    db.with_conn_mut(|conn| {
        let tx = conn.transaction().unwrap();
        for i in 0..ORG_ROWS_MAX as i64 {
            tx.execute(
                "INSERT INTO friend_cert_revocations (issuer_fingerprint, serial, revoked_day, org, org_until, tag) VALUES (?1, ?2, ?3, 'removal', ?4, 'tag')",
                params![fp, format!("{:032x}", 0x1000 + i), DAY, DAY + 187 + i],
            )
            .unwrap();
        }
        tx.commit().unwrap();
    });
    assert_eq!(db.withdraw_org_pass(ADA, &serial(1), OrgKind::Switch, None, DAY).unwrap(), OrgWithdrawal::Recorded { org_until: DAY + 187 }, "a switch recorded with 4,096 removal rows on record");
    assert!(!db.org_pass_withdrawn(ADA, &format!("{:032x}", 0x1000), DAY), "the oldest removal row is pushed out");
    assert!(db.org_pass_withdrawn(ADA, &format!("{:032x}", 0x1001), DAY), "the next one stays");
    assert_eq!(db.org_rows_of(ADA, DAY).len(), ORG_ROWS_MAX, "capped at once");
    // All switches: a new row is refused.
    db.with_conn_mut(|conn| {
        conn.execute("UPDATE friend_cert_revocations SET org = 'switch' WHERE issuer_fingerprint = ?1", params![fp]).unwrap();
    });
    assert_eq!(db.withdraw_org_pass(ADA, &serial(2), OrgKind::Removal, Some("t"), DAY).unwrap(), OrgWithdrawal::Full, "every row a switch");
}

/// OWN ROWS ONLY: `cert_list`, `cert_restore` and the check act on the issuer's own fingerprint.
/// Seen red 2026-12-09 with `org_rows_of` reading every key's rows: "another key's rows are not
/// listed".
#[test]
fn rows_are_the_issuers_own() {
    let db = Storage::open_temp("org_rows_own");
    db.withdraw_org_pass(ADA, &serial(1), OrgKind::Switch, None, DAY).unwrap();
    assert!(db.org_rows_of("bo_key", DAY).is_empty(), "another key's rows are not listed");
    assert_eq!(db.restore_org_pass("bo_key", &serial(1), OrgKind::Switch, DAY).unwrap(), OrgRestore::Nothing, "nor restored");
    assert!(!db.org_pass_withdrawn("bo_key", &serial(1), DAY), "nor count for another issuer");
    assert!(db.org_pass_withdrawn(ADA, &serial(1), DAY));
}
