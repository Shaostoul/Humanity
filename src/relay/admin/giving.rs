//! The Donate page's monthly steps and wishlist, changed by the server's OWNER (2027-01-01,
//! docs/design/funding.md): add or change one wish, one step or one line of a step, take one out, or go
//! back to the lists the server came with. Each is a registry action with a box for each thing asked, so
//! the desktop app's form (src/gui/pages/server_settings/giving.rs), the website's "Every admin action"
//! and an AI all do the same.
//!
//! An action with the id of a row that is there replaces that row whole: a box left empty is empty. With
//! no id it adds a new row. The first change to a list takes the shipped one over, so the rest of it stays.
//!
//! OWNER ONLY, as the registry's role says and [`change`] checks again: it is what the owner asks people
//! to give for. The answer carries what the route now serves.

use std::sync::Arc;

use axum::http::StatusCode;
use humanity_protocol::giving::{check_steps, check_wishes, id_for, Giving, Kind, Line, Step, Wish};
use humanity_protocol::server_books::Every;

use super::{Caller, Inputs, Ran, Refusal};
use crate::relay::relay::RelayState;
use crate::relay::storage::giving::shipped;

/// Make one change: `f` changes the lists and says what it did.
fn change(state: &RelayState, caller: &Caller, f: impl FnOnce(&mut Giving) -> Result<String, String>) -> Result<Ran, Refusal> {
    if !state.db.is_owner(&caller.key) {
        return Err(Refusal::with(StatusCode::FORBIDDEN, "Only this server's owner can change what giving goes to."));
    }
    let mut giving = state.db.get_giving().map_err(|e| Refusal::failed(format!("Not saved: {e}")))?;
    let did = f(&mut giving).map_err(Refusal::bad)?;
    check_steps(giving.steps.as_deref().unwrap_or_default()).map_err(Refusal::bad)?;
    check_wishes(giving.wishes.as_deref().unwrap_or_default()).map_err(Refusal::bad)?;
    match state.db.set_giving(&giving) {
        Ok(true) => Ok(Ran::said(did).with_data(crate::relay::giving::served(&state.db))),
        Ok(false) => Err(Refusal::failed("The server settings row is missing: restart the relay.")),
        Err(e) => Err(Refusal::failed(format!("Not saved: {e}"))),
    }
}

/// Put `row` where the row with its id stands, or last; then at `place` (1 is the first), if one is given.
fn put<T>(rows: &mut Vec<T>, row: T, id: fn(&T) -> &str, place: Option<i64>) {
    let at = match rows.iter().position(|r| id(r) == id(&row)) {
        Some(at) => {
            rows[at] = row;
            at
        }
        None => {
            rows.push(row);
            rows.len() - 1
        }
    };
    if let Some(place) = place {
        let row = rows.remove(at);
        let to = (place.max(1) as usize - 1).min(rows.len());
        rows.insert(to, row);
    }
}

/// The id an action names, which must be there, or a free one for a new row.
fn id<'a>(inputs: &Inputs, field: &str, name: &str, or: &str, there: impl Iterator<Item = &'a str> + Clone) -> Result<String, String> {
    match inputs.text(field) {
        Some(id) if there.clone().any(|t| t == id) => Ok(id),
        Some(id) => Err(format!("There is none with the id \"{id}\" here.")),
        None => Ok(id_for(name, or, there)),
    }
}

fn steps(g: &mut Giving) -> &mut Vec<Step> {
    g.steps.get_or_insert_with(|| shipped().0)
}

fn wishes(g: &mut Giving) -> &mut Vec<Wish> {
    g.wishes.get_or_insert_with(|| shipped().1)
}

/// `giving.wish`: add a wish, or change one.
pub async fn wish(state: Arc<RelayState>, caller: Caller, inputs: Inputs) -> Result<Ran, Refusal> {
    let text = |name: &str| inputs.text(name).unwrap_or_default();
    change(&state, &caller, |g| {
        let rows = wishes(g);
        let name = text("name");
        let id = id(&inputs, "id", &name, "wish", rows.iter().map(|w| w.id.as_str()))?;
        let wish = Wish {
            // What it is made of is the app's own list, not something the form asks for: it stays.
            parts: rows.iter().find(|w| w.id == id).map(|w| w.parts.clone()).unwrap_or_default(),
            id,
            icon: text("icon"),
            why: text("why"),
            kind: if text("kind") == "want" { Kind::Want } else { Kind::Need },
            usd: text("usd"),
            usd_read: text("usd_read"),
            link: text("link"),
            got: text("got"),
            thanks: text("thanks"),
            name: name.clone(),
        };
        put(rows, wish, |w| &w.id, inputs.number("place"));
        Ok(format!("Saved on the wishlist: {name}."))
    })
}

/// `giving.step`: add a step, or change one. Its lines stay as they are.
pub async fn step(state: Arc<RelayState>, caller: Caller, inputs: Inputs) -> Result<Ran, Refusal> {
    let text = |name: &str| inputs.text(name).unwrap_or_default();
    change(&state, &caller, |g| {
        let rows = steps(g);
        let name = text("name");
        let id = id(&inputs, "id", &name, "step", rows.iter().map(|s| s.id.as_str()))?;
        let lines = rows.iter().find(|s| s.id == id).map(|s| s.lines.clone()).unwrap_or_default();
        let step = Step { id, icon: text("icon"), brings: text("brings"), lines, note: text("note"), cite: text("cite"), link: text("link"), name: name.clone() };
        put(rows, step, |s| &s.id, inputs.number("place"));
        Ok(format!("Saved as a step: {name}."))
    })
}

/// `giving.line`: add a line to a step, or change one.
pub async fn line(state: Arc<RelayState>, caller: Caller, inputs: Inputs) -> Result<Ran, Refusal> {
    let text = |name: &str| inputs.text(name).unwrap_or_default();
    change(&state, &caller, |g| {
        let step = text("step");
        let step = steps(g).iter_mut().find(|s| s.id == step).ok_or_else(|| format!("There is no step with the id \"{step}\" here."))?;
        let what = text("what");
        let id = id(&inputs, "id", &what, "line", step.lines.iter().map(|l| l.id.as_str()))?;
        let line = Line {
            id,
            usd: text("usd"),
            every: if text("every") == "year" { Every::Year } else { Every::Month },
            as_of: text("as_of"),
            later_usd: text("later_usd"),
            later_from: text("later_from"),
            what: what.clone(),
        };
        put(&mut step.lines, line, |l| &l.id, inputs.number("place"));
        Ok(format!("Saved in \"{}\": {what}.", step.name))
    })
}

/// `giving.remove`: take out a wish, a step with its lines, or one line of a step.
pub async fn remove(state: Arc<RelayState>, caller: Caller, inputs: Inputs) -> Result<Ran, Refusal> {
    let (list, id) = (inputs.text("list").unwrap_or_default(), inputs.text("id").unwrap_or_default());
    change(&state, &caller, |g| {
        let gone = match list.as_str() {
            "wish" => take(wishes(g), |w| w.id == id).map(|w| w.name),
            "step" => take(steps(g), |s| s.id == id).map(|s| s.name),
            _ => {
                let step = inputs.text("step").ok_or("Say which step the line is in.")?;
                steps(g).iter_mut().find(|s| s.id == step).and_then(|s| take(&mut s.lines, |l| l.id == id)).map(|l| l.what)
            }
        };
        gone.map(|name| format!("Taken out: {name}.")).ok_or_else(|| format!("There is none with the id \"{id}\" here."))
    })
}

fn take<T>(rows: &mut Vec<T>, is: impl Fn(&T) -> bool) -> Option<T> {
    rows.iter().position(is).map(|at| rows.remove(at))
}

/// `giving.as_shipped`: back to the list this server came with.
pub async fn as_shipped(state: Arc<RelayState>, caller: Caller, inputs: Inputs) -> Result<Ran, Refusal> {
    change(&state, &caller, |g| {
        if inputs.text("list").as_deref() == Some("steps") {
            g.steps = None;
            Ok("The steps are the ones this server came with again.".into())
        } else {
            g.wishes = None;
            Ok("The wishlist is the one this server came with again.".into())
        }
    })
}

#[cfg(test)]
mod tests {
    use super::super::{check_inputs, find, role_refusal, runner_for, Caller};
    use crate::relay::relay::RelayState;
    use crate::relay::storage::Storage;
    use serde_json::json;
    use std::sync::Arc;

    fn server(name: &str) -> Arc<RelayState> {
        let st = Arc::new(RelayState::new(Storage::open_temp(name)));
        st.db.claim_owner("owner_key", 0).unwrap();
        st.db.set_role("admin_key", "admin").unwrap();
        st
    }

    /// Run `action` as `key`, as the endpoint does after it has checked the signature.
    async fn act(st: &Arc<RelayState>, key: &str, action: &str, v: serde_json::Value) -> Result<serde_json::Value, String> {
        let caller = Caller { key: key.into(), role: st.db.get_role(key).unwrap_or_default() };
        let inputs = check_inputs(find(action).expect("the entry"), &v)?;
        runner_for(action).expect("a runner")(st.clone(), caller, inputs).await.map(|r| r.data).map_err(|r| r.message)
    }

    /// Only the owner changes the lists: the registry refuses everybody else, and so does the runner by itself.
    #[tokio::test]
    async fn only_the_owner_changes_what_giving_goes_to() {
        let st = server("giving_owner_only");
        for action in ["giving.wish", "giving.step", "giving.line", "giving.remove", "giving.as_shipped"] {
            assert!(role_refusal(find(action).unwrap(), "admin").is_some(), "{action}: an admin is refused by the registry");
        }
        let refused = act(&st, "admin_key", "giving.wish", json!({ "name": "A yacht", "kind": "want" })).await.unwrap_err();
        assert!(refused.contains("Only this server's owner"), "{refused}");
        assert_eq!(crate::relay::giving::served(&st.db), json!({ "steps": null, "wishes": null }), "nothing changed");
    }

    /// A wish is added, changed, moved, got and taken out; the shipped wishes stay beside it, the steps stay
    /// the shipped ones, and going back to the shipped list clears it all.
    #[tokio::test]
    async fn a_wish_goes_on_the_list_and_off_it() {
        let st = server("giving_wishes");
        let names = |v: &serde_json::Value| v["wishes"].as_array().unwrap().iter().map(|w| w["id"].as_str().unwrap().to_string()).collect::<Vec<_>>();
        let shipped: Vec<String> = super::shipped().1.into_iter().map(|w| w.id).collect();

        let v = act(&st, "owner_key", "giving.wish", json!({ "name": "A second screen", "kind": "want", "why": "To see more at once.", "icon": "monitor" })).await.unwrap();
        assert_eq!(names(&v).last().unwrap(), "a-second-screen");
        assert_eq!(names(&v)[..shipped.len()], shipped[..], "the shipped wishes stay");
        assert!(v["steps"].is_null(), "the steps are still the shipped ones");

        let v = act(&st, "owner_key", "giving.wish", json!({ "id": "a-second-screen", "name": "A second screen", "kind": "want", "usd": "180", "usd_read": "2027-01-01", "place": 1 })).await.unwrap();
        assert_eq!(names(&v)[0], "a-second-screen", "first now");
        assert_eq!((v["wishes"][0]["usd"].as_str(), v["wishes"][0]["why"].as_str()), (Some("180"), None), "a box left empty is empty");

        for (bad, why) in [
            (json!({ "name": "X", "kind": "need", "usd": "about 5" }), "US dollars"),
            (json!({ "name": "X", "kind": "need", "usd": "5" }), "the day it was read"),
            (json!({ "name": "X", "kind": "need", "id": "no-such" }), "none with the id"),
        ] {
            let said = act(&st, "owner_key", "giving.wish", bad).await.unwrap_err();
            assert!(said.contains(why), "{said}");
        }

        // A shipped wish that opens into its parts still does after its owner changes its words.
        let v = act(&st, "owner_key", "giving.wish", json!({ "id": "dream-pc", "name": "Our dream PC", "kind": "want" })).await.unwrap();
        let pc = v["wishes"].as_array().unwrap().iter().find(|w| w["id"] == "dream-pc").unwrap();
        assert_eq!((pc["name"].as_str(), pc["parts"].as_str()), (Some("Our dream PC"), Some("dream-pc")));

        let v = act(&st, "owner_key", "giving.remove", json!({ "list": "wish", "id": "a-second-screen" })).await.unwrap();
        assert_eq!(names(&v), shipped);
        let v = act(&st, "owner_key", "giving.as_shipped", json!({ "list": "wishes" })).await.unwrap();
        assert!(v["wishes"].is_null());
    }

    /// The bills change: a line is added, one is changed, one is taken out, and the step keeps the rest.
    #[tokio::test]
    async fn a_steps_figures_are_changed() {
        let st = server("giving_steps");
        let lines = |v: &serde_json::Value| v["steps"][0]["lines"].as_array().unwrap().iter().map(|l| (l["id"].as_str().unwrap().to_string(), l["usd"].as_str().unwrap().to_string())).collect::<Vec<_>>();
        let (step, before) = { let s = super::shipped().0.remove(0); (s.id, s.lines) };
        let v = act(&st, "owner_key", "giving.line", json!({ "step": step, "what": "A test server", "usd": "20", "every": "month", "as_of": "2027-02" })).await.unwrap();
        assert_eq!(lines(&v).len(), before.len() + 1);
        assert!(v["wishes"].is_null(), "the wishlist is still the shipped one");
        let v = act(&st, "owner_key", "giving.line", json!({ "step": step, "id": "a-test-server", "what": "A test server", "usd": "25", "every": "month", "as_of": "2027-03" })).await.unwrap();
        assert!(lines(&v).contains(&("a-test-server".into(), "25".into())), "{:?}", lines(&v));
        let said = act(&st, "owner_key", "giving.line", json!({ "step": step, "what": "Another", "usd": "20", "every": "month", "as_of": "January" })).await.unwrap_err();
        assert!(said.contains("2027-01"), "{said}");
        let v = act(&st, "owner_key", "giving.step", json!({ "id": step, "name": "What it costs", "brings": "It all keeps running." })).await.unwrap();
        assert_eq!((v["steps"][0]["name"].as_str(), lines(&v).len()), (Some("What it costs"), before.len() + 1), "its lines stay");
        let v = act(&st, "owner_key", "giving.remove", json!({ "list": "line", "step": step, "id": "a-test-server" })).await.unwrap();
        assert_eq!(lines(&v).len(), before.len());
    }
}
