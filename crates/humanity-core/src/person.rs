//! SOMEBODY ELSE IN A SERVER'S SHARED WORLD, as far as this person may know them (2026-12-25; docs/design/names-in-the-world.md).
//! The server sends this wherever it speaks of a person there (src/relay/handlers/names_shown.rs): always the code it gives this one
//! player for them, and the name and the identity key only if they let this player know who they are.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Person {
    /// The server's code for them: the same every day, another one for every other player, and it does not say who they are. Empty
    /// for one of whom nothing has been said yet.
    pub who: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// Nobody who runs the server has verified them: they look round and change nothing (src/relay/visitors.rs).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub visitor: bool,
}

#[cfg(feature = "native")]
impl Person {
    /// Their name, or "Somebody".
    pub fn called(&self) -> &str {
        self.name.as_deref().unwrap_or_else(|| crate::i18n::t("person.somebody"))
    }
}
