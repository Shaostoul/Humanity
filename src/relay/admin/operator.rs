//! `operator.set`: the server's OWNER says who runs it (2026-11-30; storage/server_operator.rs says
//! why, src/relay/server_operator.rs serves it). Through the action registry, so both apps and an
//! AI find it in "Every admin action", and the desktop app's Server Settings > Who runs this server
//! (src/gui/pages/server_settings/operator.rs) runs it with a form of its own.
//!
//! OWNER ONLY. The entry's role is `owner`, which [`super::role_refusal`] holds above an admin's;
//! this runner asks again ([`Storage::is_owner`]), so a registry entry edited to a lower role still
//! changes nothing. What is said here is said in the server's name, on its privacy page, to people
//! deciding whether to trust it: an admin the owner appointed cannot put another person's name or
//! address there.
//!
//! The change replaces the whole record: an input left out is said as empty, and all empty clears
//! it. The answer carries what the route now serves, so a panel shows it without asking again.
//!
//! [`Storage::is_owner`]: crate::relay::storage::Storage::is_owner

use std::sync::Arc;

use axum::http::StatusCode;

use super::{Caller, Inputs, Ran, Refusal};
use crate::relay::relay::RelayState;
use crate::relay::storage::server_operator::checked;

/// Save what the owner said.
pub async fn set(state: Arc<RelayState>, caller: Caller, inputs: Inputs) -> Result<Ran, Refusal> {
    if !state.db.is_owner(&caller.key) {
        return Err(Refusal::with(StatusCode::FORBIDDEN, "Only this server's owner can say who runs it."));
    }
    let text = |name: &str| inputs.text(name).unwrap_or_default();
    let today = crate::relay::storage::funding_figures::today();
    let op = checked(&text("responsible"), &text("contact"), &text("country"), &text("regulators"), &today).map_err(Refusal::bad)?;
    match state.db.set_server_operator(&op) {
        Ok(true) => {}
        Ok(false) => return Err(Refusal::failed("The server settings row is missing: restart the relay.")),
        Err(e) => return Err(Refusal::failed(format!("Not saved: {e}"))),
    }
    let message = if op.is_empty() {
        "Cleared. The privacy page now says this server's operator has not said who they are."
    } else if op.is_said() {
        "Saved. The privacy page and the rules page show it now."
    } else {
        "Saved. The privacy page shows it, but people need both a name and a contact address to use their rights."
    };
    // The log says that it changed, never what: the contact is a person's address.
    Ok(Ran::said(message).with_data(crate::relay::server_operator::served(&state.db)).logged_as("Changed who runs this server."))
}

#[cfg(test)]
mod tests {
    use super::super::{find, role_refusal, Caller, Inputs};
    use crate::relay::relay::RelayState;
    use crate::relay::storage::server_operator::ServerOperator;
    use crate::relay::storage::Storage;
    use std::sync::Arc;

    fn inputs(v: serde_json::Value) -> Inputs {
        super::super::check_inputs(find("operator.set").expect("the entry"), &v).expect("the inputs check")
    }

    fn caller(st: &RelayState, key: &str) -> Caller {
        Caller { key: key.into(), role: st.db.get_role(key).unwrap_or_default() }
    }

    /// ONLY THE OWNER CAN SAY WHO RUNS THE SERVER. The registry refuses an admin, a moderator and a
    /// member before the runner (the entry's role is `owner`), and the runner refuses them again on
    /// its own; nothing they send is stored. The owner's change is stored, stamped today, and the
    /// answer carries what the public route now serves.
    ///
    /// Seen red 2026-11-30 twice: with `needed_rank("owner")` answering 3 (an admin's rank), "admin_key:
    /// an admin is refused by the registry"; with the runner's `is_owner` check taken out (the
    /// registry as it is), "called `Result::unwrap_err()` on an `Ok` value: Ran { message: \"Saved.
    /// ..\" }" at the runner's own refusal (the admin's words were saved).
    #[tokio::test]
    async fn only_the_owner_can_say_who_runs_the_server() {
        let st = Arc::new(RelayState::new(Storage::open_temp("operator_owner_only")));
        st.db.claim_owner("owner_key", 0).unwrap();
        st.db.set_role("admin_key", "admin").unwrap();
        st.db.set_role("mod_key", "mod").unwrap();
        let def = find("operator.set").unwrap();
        let said = serde_json::json!({ "responsible": "Mallory", "contact": "m@example.org", "country": "Philippines", "regulators": "ph-npc" });

        for who in ["admin_key", "mod_key", "member_key"] {
            let c = caller(&st, who);
            assert!(role_refusal(def, &c.role).is_some(), "{who}: an admin is refused by the registry");
            let r = super::set(st.clone(), c, inputs(said.clone())).await;
            assert_eq!(r.unwrap_err().status, axum::http::StatusCode::FORBIDDEN, "{who}: the runner refuses an admin on its own");
            assert_eq!(st.db.get_server_operator().unwrap(), ServerOperator::default(), "{who} changed nothing");
        }

        let c = caller(&st, "owner_key");
        assert!(role_refusal(def, &c.role).is_none(), "the owner passes the registry");
        let ran = super::set(st.clone(), c, inputs(said)).await.expect("the owner's change runs");
        let stored = st.db.get_server_operator().unwrap();
        assert_eq!(stored.responsible, "Mallory");
        assert_eq!(stored.updated, crate::relay::storage::funding_figures::today(), "stamped today");
        assert_eq!(ran.data["operator"], serde_json::to_value(&stored).unwrap(), "the answer carries the record");
        assert!(!ran.log.unwrap().contains("m@example.org"), "the admin log never keeps the address");
    }
}
