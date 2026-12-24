//! WHO RUNS THIS SERVER (2026-11-30; docs/admin/SELF-HOSTING.md, "Say who runs your server", is
//! the owner's how-to).
//!
//! WHY. A village in the Philippines may use a server run by a local administrator, or one rented
//! in Singapore. The dated findings of 2026-11-30 say what the person who runs such a server must
//! tell people before collecting anything: the Philippines' Data Privacy Act, Section 16(b)(6), asks
//! for "The identity and contact details of the personal information controller or its
//! representative" and Section 21(b) for an accountable individual whose identity is "made known to
//! any data subject upon request"; Singapore's PDPA, Section 11(5) as the regulator states it, the
//! "business contact information of at least one individual" (an email or postal address); and the
//! Philippines' RA 11930 a way to receive notices (docs/reference/findings/2026-11-30-*.md). Not
//! legal advice: this is the place for those words, not a ruling on which law applies.
//!
//! WHAT. Four things a server's OWNER says (only the owner: the action registry's `operator.set`,
//! src/relay/admin/operator.rs): who is responsible (a person's or a group's name), one contact
//! address for privacy questions and for legal notices, the country the server's computer is in,
//! and the regulators people may complain to, each an id from `data/server/regulators.json`
//! (infinite-of-x: a country is a new entry there, never code). The relay stamps the day it was
//! saved. Empty, the shipped default, says nothing, and the privacy page says so in words ("This
//! server's operator has not said who they are yet"), never a blank.
//!
//! STORED as one JSON text column of the `server_settings` row (`operator`, added by the ALTER
//! block in storage/mod.rs), read and written ONLY here: it is not a field of `ServerSettings`, so
//! an admin's settings update, which writes that whole row, can never change it. Served to anyone
//! at `GET /api/server-operator` (src/relay/server_operator.rs), the same fields as stored. Compiled
//! in both builds: the desktop app reads the same shape from that route.

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

/// The longest name of who is responsible, in characters.
pub const MAX_RESPONSIBLE: usize = 120;
/// The longest contact address, in characters.
pub const MAX_CONTACT: usize = 200;
/// The longest country, in characters.
pub const MAX_COUNTRY: usize = 60;

/// What a server's owner says about who runs it. The default (all empty) says nothing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ServerOperator {
    /// Who is responsible for this server: a person's or a group's name.
    #[serde(default)]
    pub responsible: String,
    /// One address (email or postal) for privacy questions and legal notices.
    #[serde(default)]
    pub contact: String,
    /// The country the server's computer is in.
    #[serde(default)]
    pub country: String,
    /// The regulators people may complain to: ids in data/server/regulators.json, in the owner's order.
    #[serde(default)]
    pub regulators: Vec<String>,
    /// The day the owner last saved this, `YYYY-MM-DD` (stamped by the relay); empty while nothing is said.
    #[serde(default)]
    pub updated: String,
}

impl ServerOperator {
    /// Whether the owner has said who is responsible and how to reach them (both are needed for
    /// people to use their rights).
    pub fn is_said(&self) -> bool {
        !self.responsible.trim().is_empty() && !self.contact.trim().is_empty()
    }

    /// Whether nothing at all is said (what the relay stores as an empty column).
    pub fn is_empty(&self) -> bool {
        self.responsible.is_empty() && self.contact.is_empty() && self.country.is_empty() && self.regulators.is_empty()
    }

    /// Read the stored column. Empty or unreadable text is nothing said.
    pub fn from_column(text: &str) -> Self {
        if text.trim().is_empty() {
            return Self::default();
        }
        serde_json::from_str(text).unwrap_or_default()
    }

    /// The column's text: empty when nothing is said.
    pub fn to_column(&self) -> String {
        if self.is_empty() {
            String::new()
        } else {
            serde_json::to_string(self).unwrap_or_default()
        }
    }

    /// The regulators named, from the data file, in the owner's order (an id the file no longer
    /// lists is left out).
    pub fn regulators_named(&self) -> Vec<&'static Regulator> {
        self.regulators.iter().filter_map(|id| regulator(id)).collect()
    }
}

/// One regulator people may complain to (data/server/regulators.json).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Regulator {
    /// `<country code>-<short name>`, e.g. `ph-npc`.
    pub id: String,
    pub country: String,
    pub name: String,
    /// Where the regulator takes complaints (`https://`): its complaint page where a finding found
    /// one, else its home page; for one regulator per US state, the official list of them.
    pub web: String,
    /// Word keys (data/i18n/en.json) shown while this regulator is picked.
    #[serde(default)]
    pub notes: Vec<String>,
}

#[derive(Deserialize)]
struct RegulatorsFile {
    regulators: Vec<Regulator>,
}

/// The regulators file, as built into this program.
pub const REGULATORS_JSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/server/regulators.json"));

/// Every regulator an owner may pick, in the file's order. The file is checked by this module's
/// tests, so it always parses.
pub fn regulators() -> &'static [Regulator] {
    static R: OnceLock<Vec<Regulator>> = OnceLock::new();
    R.get_or_init(|| serde_json::from_str::<RegulatorsFile>(REGULATORS_JSON).map(|f| f.regulators).unwrap_or_default())
}

/// The regulator with `id`.
pub fn regulator(id: &str) -> Option<&'static Regulator> {
    regulators().iter().find(|r| r.id == id)
}

/// The record the owner's typing makes, held to its shape, stamped `today`; or why not, in words the
/// owner reads. `regulators` is the ids, separated by commas or spaces. Every field may be left
/// empty, and all empty clears the record (the page then says nothing has been said).
pub fn checked(responsible: &str, contact: &str, country: &str, regulators_text: &str, today: &str) -> Result<ServerOperator, String> {
    let field = |text: &str, max: usize, what: &str| -> Result<String, String> {
        let t = text.trim();
        if t.chars().any(char::is_control) {
            return Err(format!("{what} cannot hold line breaks or control characters."));
        }
        if t.chars().count() > max {
            return Err(format!("{what} is too long (at most {max} characters)."));
        }
        Ok(t.to_string())
    };
    let mut out = ServerOperator {
        responsible: field(responsible, MAX_RESPONSIBLE, "Who is responsible")?,
        contact: field(contact, MAX_CONTACT, "The contact address")?,
        country: field(country, MAX_COUNTRY, "The country")?,
        regulators: Vec::new(),
        updated: String::new(),
    };
    for id in regulators_text.split(|c: char| c == ',' || c.is_whitespace()).filter(|s| !s.is_empty()) {
        if regulator(id).is_none() {
            let known: Vec<String> = regulators().iter().map(|r| format!("{} ({})", r.id, r.country)).collect();
            return Err(format!("\"{id}\" is not a regulator this server knows. Choose from: {}.", known.join(", ")));
        }
        if !out.regulators.iter().any(|r| r == id) {
            out.regulators.push(id.to_string());
        }
    }
    if !out.is_empty() {
        out.updated = today.to_string();
    }
    Ok(out)
}

/// Today's date (UTC) as `YYYY-MM-DD`.
pub fn today() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    humanity_protocol::calendar::date_string((secs / 86_400) as i64)
}

impl super::Storage {
    /// What this server's owner has said about who runs it (nothing, on a new server).
    pub fn get_server_operator(&self) -> Result<ServerOperator, rusqlite::Error> {
        self.with_conn(|conn| {
            conn.query_row("SELECT COALESCE(operator, '') FROM server_settings WHERE id = 1", [], |r| r.get::<_, String>(0))
                .map(|t| ServerOperator::from_column(&t))
        })
    }

    /// Replace it. The caller has checked that the change is the owner's (admin/operator.rs).
    /// True when the settings row was there to take it.
    pub fn set_server_operator(&self, op: &ServerOperator) -> Result<bool, rusqlite::Error> {
        self.with_conn(|conn| conn.execute("UPDATE server_settings SET operator = ?1 WHERE id = 1", [op.to_column()]).map(|n| n == 1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::relay::storage::Storage;

    /// THE REGULATORS FILE HOLDS TOGETHER: it parses, ids are unique, each names a country, a name
    /// and an https:// home page, and every note is a word key that data/i18n/en.json has (else the
    /// page would show the bare key).
    ///
    /// Seen red 2026-11-30 with the NPC entry's note misspelt `server_operator.note_ph_sims`:
    /// "ph-npc names the word key server_operator.note_ph_sims, which data/i18n/en.json lacks".
    #[test]
    fn the_regulators_file_holds_together() {
        let list = regulators();
        assert!(list.len() >= 2, "the Philippines' and Singapore's regulators are listed");
        let en: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/i18n/en.json")).unwrap(),
        )
        .unwrap();
        let mut ids = std::collections::HashSet::new();
        for r in list {
            assert!(ids.insert(r.id.as_str()), "{} is listed twice", r.id);
            assert!(!r.country.trim().is_empty() && !r.name.trim().is_empty(), "{} names its country and itself", r.id);
            assert!(r.web.starts_with("https://"), "{}'s web address is https://", r.id);
            for key in &r.notes {
                let found = key.split('.').try_fold(&en, |v, part| v.get(part)).and_then(|v| v.as_str());
                assert!(found.is_some(), "{} names the word key {key}, which data/i18n/en.json lacks", r.id);
            }
        }
        assert!(regulator("ph-npc").is_some() && regulator("sg-pdpc").is_some());
        // The United States' two (docs/reference/findings/2026-12-01-us-privacy-regulators.md).
        // Seen red 2026-12-01 with the file as it was before them: "the FTC and the state
        // attorneys general are listed for US servers".
        assert!(
            regulator("us-ftc").is_some() && regulator("us-state-ag").is_some(),
            "the FTC and the state attorneys general are listed for US servers"
        );
    }

    /// WHAT THE OWNER TYPES IS HELD TO ITS SHAPE: trimmed, stamped today, regulators checked against
    /// the file and kept once in the owner's order; a line break, an over-long field or an unknown
    /// regulator refuses the whole change with words saying why; all empty clears the record and
    /// stamps no day.
    ///
    /// Seen red 2026-11-30 with the unknown-regulator check taken out: "called
    /// `Result::unwrap_err()` on an `Ok` value: ServerOperator { .. regulators: [\"xx-nobody\"] .. }"
    /// (it would have been stored).
    #[test]
    fn what_the_owner_types_is_held_to_its_shape() {
        let op = checked("  Barangay Tech Volunteers ", "privacy@example.org", "Philippines", "ph-npc, sg-pdpc ph-npc", "2026-11-30").unwrap();
        assert_eq!(op.responsible, "Barangay Tech Volunteers");
        assert_eq!(op.regulators, vec!["ph-npc", "sg-pdpc"], "each once, in the owner's order");
        assert_eq!(op.updated, "2026-11-30");
        assert!(op.is_said());
        assert!(checked("x", "y", "z", "xx-nobody", "2026-11-30").unwrap_err().contains("not a regulator"), "an unknown regulator is refused");
        assert!(checked("a\nb", "", "", "", "2026-11-30").is_err(), "no line breaks");
        assert!(checked(&"a".repeat(MAX_RESPONSIBLE + 1), "", "", "", "2026-11-30").is_err(), "no over-long name");
        let cleared = checked(" ", "", "", "", "2026-11-30").unwrap();
        assert!(cleared.is_empty() && cleared.updated.is_empty() && cleared.to_column().is_empty(), "all empty clears it");
        assert!(!checked("Ana", "", "", "", "2026-11-30").unwrap().is_said(), "a name without a contact is not enough to use one's rights");
    }

    /// THE RECORD IS STORED APART FROM THE OTHER SETTINGS: a new server says nothing; what is set
    /// reads back exactly; an admin's settings update (which writes the whole settings row) leaves
    /// it as it was.
    ///
    /// Seen red 2026-11-30 with `set_server_settings` also writing `operator = ''`: "an admin's
    /// settings update left who runs the server alone" (it was cleared).
    #[test]
    fn the_record_is_stored_apart_from_the_other_settings() {
        let db = Storage::open_temp("server_operator_store");
        assert_eq!(db.get_server_operator().unwrap(), ServerOperator::default(), "a new server says nothing");
        let op = checked("Ana Santos", "ana@example.org", "Philippines", "ph-npc", "2026-11-30").unwrap();
        assert!(db.set_server_operator(&op).unwrap());
        assert_eq!(db.get_server_operator().unwrap(), op, "it reads back exactly");
        let mut s = db.get_server_settings().unwrap();
        s.server_name = "Village".into();
        assert!(db.set_server_settings(&s, "an_admin").unwrap());
        assert_eq!(db.get_server_operator().unwrap(), op, "an admin's settings update left who runs the server alone");
    }

    /// A DATABASE FROM BEFORE THE COLUMN OPENS AND GAINS IT (the BUG-046 class: the live file is
    /// older than every fresh test database). The column is dropped from a new file to stand in
    /// for one made before 2026-11-30; opening it again adds the column and says nothing.
    ///
    /// Seen red 2026-11-30 with the column left out of the ALTER list: "the column is there:
    /// SqlInputError { .. msg: \"no such column: operator\" .. }".
    #[test]
    fn a_database_from_before_the_column_opens_and_gains_it() {
        let path = humanity_core::test_temp::db("server_operator_alter");
        {
            let db = Storage::open(&path).expect("open");
            db.with_conn(|c| c.execute_batch("ALTER TABLE server_settings DROP COLUMN operator;")).expect("drop the new column");
        }
        let db = Storage::open(&path).expect("an old file opens");
        assert_eq!(db.get_server_operator().expect("the column is there"), ServerOperator::default());
    }
}
