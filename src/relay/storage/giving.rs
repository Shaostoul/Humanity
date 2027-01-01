//! What giving goes to on this server (2027-01-01, docs/design/funding.md): the monthly steps and the
//! wishlist of the Donate page, as this server's owner changed them. One JSON record in the settings row's
//! `giving` column; a list nobody changed is not in it, and the apps then show the one they ship with.
//!
//! The shape and its limits: `humanity_protocol::giving`. The owner's changes: src/relay/admin/giving.rs.

use humanity_protocol::giving::{Giving, Step, Wish};

use super::Storage;

/// The steps and the wishlist as this server ships them: its own `data/donate/` files, which its owner may
/// have edited by hand, or the ones built in. An edited file that no longer reads is the built-in one.
pub fn shipped() -> (Vec<Step>, Vec<Wish>) {
    #[derive(serde::Deserialize)]
    struct Steps { steps: Vec<Step> }
    #[derive(serde::Deserialize)]
    struct Wishes { wishes: Vec<Wish> }
    fn read<T: serde::de::DeserializeOwned>(file: &str, built_in: &str) -> T {
        let path = humanity_core::storage::data_dir().join("donate").join(file);
        std::fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_else(|| serde_json::from_str(built_in).expect("the built-in list parses (humanity_protocol::giving's tests)"))
    }
    let steps: Steps = read("steps.json", include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/donate/steps.json")));
    let wishes: Wishes = read("wishlist.json", include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/donate/wishlist.json")));
    (steps.steps, wishes.wishes)
}

impl Storage {
    /// What the owner changed. Nothing said, or a record that does not read, is nothing changed.
    pub fn get_giving(&self) -> Result<Giving, rusqlite::Error> {
        self.with_conn(|conn| {
            conn.query_row("SELECT COALESCE(giving, '') FROM server_settings WHERE id = 1", [], |r| r.get::<_, String>(0))
                .map(|text| serde_json::from_str(&text).unwrap_or_default())
        })
    }

    /// Replace it. The caller has checked that the change is the owner's and may be published
    /// (admin/giving.rs). True when the settings row was there to take it.
    pub fn set_giving(&self, giving: &Giving) -> Result<bool, rusqlite::Error> {
        let text = if *giving == Giving::default() { String::new() } else { serde_json::to_string(giving).unwrap_or_default() };
        self.with_conn(|conn| conn.execute("UPDATE server_settings SET giving = ?1 WHERE id = 1", [text]).map(|n| n == 1))
    }
}
