use super::*;

const TWO: &str = r#"{ "servers": [
    { "name": "example.org", "does": "one", "host": "A", "updates": "main", "domains": [{ "domain": "example.org", "dns": "A", "names": ["", "www"] }] },
    { "name": "example.net", "does": "two", "host": "B", "updates": "releases", "domains": [{ "domain": "example.net", "names": [""] }], "ssh": "x" } ] }"#;

/// A LIST IS SHOWN ONLY BY A SERVER THAT STANDS IN IT: whoever runs their own server has our list in their data folder
/// and sees none of it as theirs.
#[test]
fn a_server_shows_the_list_it_stands_in() {
    let named = |here: &str| ours(TWO, &[here.to_string()]).unwrap().into_iter().map(|s| s.name).collect::<Vec<_>>();
    assert_eq!(named("example.net"), ["example.org", "example.net"]);
    assert!(named("somebody.example").is_empty());
    assert!(ours("{", &[]).unwrap_err().contains("data/admin/servers.json"));
    assert_eq!(ours(TWO, &["example.org".into()]).unwrap()[0].names(), ["example.org", "www.example.org"]);
}

/// The list we ship can be read, and every server in it has a name that leads to it.
#[test]
fn our_own_list_reads() {
    let text = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/admin/servers.json"));
    let all: List = serde_json::from_str(text).unwrap();
    for s in &all.servers {
        assert!(s.names().contains(&s.name) && !s.does.is_empty() && !s.host.is_empty(), "{}", s.name);
    }
}

/// THE DAY A CERTIFICATE ENDS is the one it was made with, before and after 2050 (they are written in two ways), and
/// anything that is no certificate has none.
#[test]
fn a_certificate_says_when_it_ends() {
    for year in [2027, 2061] {
        let mut made = rcgen::CertificateParams::new(vec!["example.org".to_string()]).unwrap();
        made.not_after = rcgen::date_time_ymd(year, 4, 1);
        let key = rcgen::KeyPair::generate().unwrap();
        let der = made.self_signed(&key).unwrap();
        assert_eq!(last_day(der.der()), Some(days_from_civil(i64::from(year), 4, 1)));
        for cut in [0, 1, 20, 100] {
            assert_eq!(last_day(&der.der()[..cut]), None);
        }
    }
    assert_eq!(last_day(&[0x30, 0x84, 0xff, 0xff, 0xff, 0xff, 0x30]), None, "a length past its end");
}

/// A SERVER THAT CANNOT BE REACHED IS DOWN, WITH NO NUMBERS MADE UP; the one that answers the question is up, and says
/// of itself what no other could. (A lib test reaches no name, which is just the case here.)
#[tokio::test]
async fn one_that_does_not_answer_is_said_so() {
    let client = crate::relay::outbound::plain_client();
    let servers = ours(TWO, &["example.org".into()]).unwrap();
    let other = look(&client, &servers[1], false).await;
    assert_eq!((&other["up"], &other["people"], &other["certificate_days"]), (&json!(false), &Value::Null, &Value::Null));
    assert_eq!(other["astray"], json!(["example.net"]));
    assert!(other.get("system").is_none(), "what only it knows is not guessed");
    let this = look(&client, &servers[0], true).await;
    assert_eq!((&this["up"], &this["here"]), (&json!(true), &json!(true)));
    assert!(this["system"]["version"].is_string());
}
