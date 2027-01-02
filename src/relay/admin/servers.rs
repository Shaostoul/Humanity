//! `system.servers`: every server the same people run, in one table (operator, 2027-01-01: "we'll likely need more domains
//! and more VPS ... and more everything else"). The servers are the entries of data/admin/servers.json, which the
//! deploy, `just servers` and the setup of a new one read too (docs/ai/release.md, "Our servers: one list").
//!
//! WHAT ONE SERVER CAN KNOW OF ANOTHER is what anybody can see: that it answers, how many people are in, how long its
//! certificate lasts, and where its names lead. Of itself it knows the rest: version, disk, memory, the last backup. The
//! app asks each of the others for theirs, signed by whoever looks, and each one answers its own admins only
//! (src/gui/pages/server_settings/all_servers.rs).
//!
//! A server that stands in no such list has none: a self-hoster who never wrote one gets an empty table, not ours.

use std::collections::BTreeSet;
use std::net::IpAddr;
use std::sync::Arc;
use std::time::Duration;

use humanity_protocol::calendar::days_from_civil;
use serde::Deserialize;
use serde_json::{json, Value};

use super::{Caller, Inputs, Ran, Refusal};
use crate::relay::relay::RelayState;

/// How long an answer is waited for.
const WAIT: Duration = Duration::from_secs(6);

#[derive(Debug, Deserialize)]
struct List {
    servers: Vec<Server>,
}

/// What is read here of an entry; the file says what each field is, and the rest of them are the scripts'.
#[derive(Debug, Clone, Deserialize)]
struct Server {
    name: String,
    #[serde(default)]
    does: String,
    #[serde(default)]
    host: String,
    #[serde(default)]
    updates: String,
    #[serde(default)]
    domains: Vec<Domain>,
}

#[derive(Debug, Clone, Deserialize)]
struct Domain {
    domain: String,
    #[serde(default)]
    names: Vec<String>,
}

impl Server {
    /// Every name that should lead to it ("" is the domain itself).
    fn names(&self) -> Vec<String> {
        self.domains.iter().flat_map(|d| d.names.iter().map(move |n| if n.is_empty() { d.domain.clone() } else { format!("{n}.{}", d.domain) })).collect()
    }
}

/// The list in this server's data folder, when this server stands in it.
fn ours(text: &str, here: &[String]) -> Result<Vec<Server>, String> {
    let list: List = serde_json::from_str(text).map_err(|e| format!("data/admin/servers.json cannot be read: {e}"))?;
    Ok(if list.servers.iter().any(|s| here.contains(&s.name)) { list.servers } else { Vec::new() })
}

/// `system.servers`
pub async fn list(state: Arc<RelayState>, _caller: Caller, _inputs: Inputs) -> Result<Ran, Refusal> {
    let file = humanity_core::storage::data_dir().join("admin/servers.json");
    let here = crate::relay::audience::of(&state).names().to_vec();
    let servers = ours(&std::fs::read_to_string(file).unwrap_or_else(|_| r#"{"servers":[]}"#.into()), &here).map_err(Refusal::failed)?;
    let client = humanity_protocol::http_client::client_builder().timeout(WAIT).tls_info(true).redirect(reqwest::redirect::Policy::none()).build().map_err(|e| Refusal::failed(e.to_string()))?;
    let rows = futures::future::join_all(servers.iter().map(|s| look(&client, s, here.contains(&s.name)))).await;
    let down: Vec<&str> = rows.iter().filter(|r| r["up"] == false).filter_map(|r| r["name"].as_str()).collect();
    let said = match (rows.len(), down.is_empty()) {
        (0, _) => "This server stands in no list of servers (data/admin/servers.json).".to_string(),
        (n, true) => format!("{n} servers, all of them answer."),
        (n, false) => format!("{n} servers. No answer from: {}.", down.join(", ")),
    };
    Ok(Ran::said(said).with_data(json!({ "servers": rows })))
}

/// One server's line: what anybody can see of it, and for this very server (`here`) what only it knows.
async fn look(client: &reqwest::Client, server: &Server, here: bool) -> Value {
    let names = server.names();
    let ((health, certificate_days), homes) = tokio::join!(health(client, &server.name), futures::future::join_all(names.iter().map(|n| addresses(n))));
    let home = names.iter().position(|n| *n == server.name).and_then(|at| homes[at].clone());
    // A name that leads nowhere, or somewhere else than the server.
    let astray: Vec<&String> = names.iter().zip(&homes).filter(|(_, to)| home.is_none() || **to != home).map(|(n, _)| n).collect();
    let mut row = json!({
        "name": server.name, "does": server.does, "host": server.host, "updates": server.updates, "here": here,
        // This one answers, whatever its way to itself through the internet says.
        "up": here || health["status"] == "ok",
        "people": health["connected_peers"], "uptime_s": health["uptime_seconds"],
        "certificate_days": certificate_days, "names": names.len(), "astray": astray,
    });
    if here {
        row["system"] = crate::relay::api::gather_system_health();
    }
    row
}

/// What a server's relay says of itself to anybody, and the days left on the certificate it said it under.
async fn health(client: &reqwest::Client, name: &str) -> (Value, Option<i64>) {
    let Ok(answer) = client.get(format!("https://{name}/health")).send().await else { return (Value::Null, None) };
    let last = answer.extensions().get::<reqwest::tls::TlsInfo>().and_then(|t| t.peer_certificate()).and_then(last_day);
    let today = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64 / 86_400);
    (answer.json().await.unwrap_or(Value::Null), last.map(|day| day - today))
}

/// Where a name leads; None where it leads nowhere.
async fn addresses(name: &str) -> Option<BTreeSet<IpAddr>> {
    let found = tokio::time::timeout(WAIT, crate::relay::outbound::system_addresses(name)).await.ok()?.ok()?;
    (!found.is_empty()).then(|| found.into_iter().collect())
}

/// The day a certificate ends, in days since 1970, read from its DER: inside the certificate's first part, the fourth
/// field after the version (number, algorithm, issuer, then when it is good) holds the two times.
fn last_day(der: &[u8]) -> Option<i64> {
    let (_, certificate, _) = field(der)?;
    let (_, signed, _) = field(certificate)?;
    let (tag, _, mut rest) = field(signed)?;
    // The version is left out of the oldest kind; then the first field is the number already.
    if tag == 0xa0 {
        rest = field(rest)?.2;
    }
    for _ in 0..2 {
        rest = field(rest)?.2;
    }
    let (_, good, _) = field(rest)?;
    let (kind, until, _) = field(field(good)?.2)?;
    let words = std::str::from_utf8(until).ok()?;
    let number = |from: usize, to: usize| words.get(from..to)?.parse::<u32>().ok();
    // Up to 2049 the year has two digits (the kind 0x17), and under 50 is this century; later it has four.
    let (year, at) = if kind == 0x17 { (number(0, 2).map(|y| y + if y < 50 { 2000 } else { 1900 })?, 2) } else { (number(0, 4)?, 4) };
    Some(days_from_civil(i64::from(year), number(at, at + 2)?, number(at + 2, at + 4)?))
}

/// One DER field: its kind, what is in it, and what comes after it.
fn field(der: &[u8]) -> Option<(u8, &[u8], &[u8])> {
    let (&kind, rest) = der.split_first()?;
    let (&first, rest) = rest.split_first()?;
    let (len, rest) = if first < 0x80 {
        (usize::from(first), rest)
    } else {
        let n = usize::from(first & 0x7f);
        if n == 0 || n > 4 {
            return None;
        }
        (rest.get(..n)?.iter().fold(0, |len, b| len << 8 | usize::from(*b)), rest.get(n..)?)
    };
    Some((kind, rest.get(..len)?, rest.get(len..)?))
}

#[cfg(test)]
#[path = "servers_tests.rs"]
mod tests;
