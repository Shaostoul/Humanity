//! Numbers a server's owner can set in two places: a data file under data/server/ (for a text editor), and Server
//! Settings, whose changes are kept in the server's database and win over the file until they are set back. Used by
//! the line for the shared world (world_line.rs) and the month's traffic (traffic.rs).

use serde::{de::DeserializeOwned, Serialize};
use serde_json::{json, Map, Value};

use super::storage::Storage;

pub trait OwnerRules: Serialize + DeserializeOwned {
    /// The file, under data/.
    const REL: &'static str;
    /// What was changed in Server Settings (`Storage::set_state`): a JSON object of those numbers alone.
    const KEY: &'static str;

    /// Every number in a range the server works with.
    fn in_range(self) -> Self;

    /// The file's own numbers.
    fn from_file() -> Self {
        let read = |bytes: &[u8]| -> Result<Self, String> { ron::from_str(std::str::from_utf8(bytes).map_err(|e| e.to_string())?).map_err(|e| e.to_string()) };
        humanity_core::embedded_data::load_data_or_embedded(&humanity_core::storage::data_dir(), Self::REL, read)
            .unwrap_or_else(|e| panic!("the built-in copy of data/{} does not read: {e}", Self::REL))
    }

    /// The file's numbers with the ones changed in Server Settings over them.
    fn load(db: &Storage) -> Self {
        let file = Self::from_file();
        file.with(&changed::<Self>(db)).unwrap_or(file).in_range()
    }

    /// These with `changes` over them; Err names what does not fit.
    fn with(&self, changes: &Map<String, Value>) -> Result<Self, String> {
        let mut all = json!(self);
        for (name, value) in changes {
            all[name] = value.clone();
        }
        serde_json::from_value(all).map_err(|e| e.to_string())
    }

    /// Keep `changes` in the server's database, over the file's numbers, and give the rules that now hold. A number
    /// set back to the file's is not kept, so a later change of the file reaches it.
    fn change(db: &Storage, changes: &Map<String, Value>) -> Result<Self, String> {
        let file = Self::from_file();
        let mut kept = changed::<Self>(db);
        kept.extend(changes.clone());
        let now = json!(file.with(&kept)?.in_range());
        let was = json!(file);
        kept.retain(|name, value| {
            *value = now[name].clone();
            now[name] != was[name]
        });
        db.set_state(Self::KEY, &Value::Object(kept).to_string()).map_err(|e| e.to_string())?;
        Ok(Self::load(db))
    }
}

/// What was changed in Server Settings, over the file. A name the rules have no more (a newer server's file) is left out: it would
/// take every other number the owner set with it.
pub(crate) fn changed<R: OwnerRules>(db: &Storage) -> Map<String, Value> {
    let mut kept: Map<String, Value> = db.get_state(R::KEY).ok().flatten().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    if !kept.is_empty() {
        let known = json!(R::from_file());
        kept.retain(|name, _| known.get(name).is_some());
    }
    kept
}
