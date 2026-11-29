// The link rules (profile_links.rs, 2026-11-29), held to the shared fixture the website's twin is
// held to as well (scripts/tests/fixtures/profile-links-v1.json, scripts/tests/profile-links-web.test.js).

use super::*;

fn fixture() -> Value {
    let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("scripts/tests/fixtures/profile-links-v1.json");
    serde_json::from_str(&std::fs::read_to_string(path).expect("the fixture is there")).expect("JSON")
}

/// A set of `n` links, each `url` (or an address of `url_bytes` bytes), as the generated rows ask.
fn generated(row: &Value) -> String {
    let url = match row.get("url_bytes").and_then(Value::as_u64) {
        Some(bytes) => {
            let head = "https://a.example/";
            format!("{head}{}", "x".repeat(bytes as usize - head.len()))
        }
        None => row["url"].as_str().unwrap().to_string(),
    };
    let links: Vec<Link> = (0..row["links"].as_u64().unwrap()).map(|_| Link { url: url.clone(), stream: false }).collect();
    LinkSet { links, live: None }.to_text()
}

/// THE SHARED FIXTURE: every refusal, every generated limit, when "I'm live" shows, and how a
/// person's links split into the two sets, with the limits the fixture names.
///
/// Seen red 2026-11-29 with `live_without_stream` left out of `refusal`: the row
/// `{"links":[{"url":"https://example.org"}],"live":...}` was kept (left None, right
/// Some("live_without_stream")); and with the repeated-key check taken out (the critic's review):
/// `{"links":[{"url":"javascript:alert(1)"}],"links":[...]}` was kept (left None, right
/// Some("links_shape")).
#[test]
fn the_shared_fixture_holds() {
    let fx = fixture();
    let limits = &fx["limits"];
    assert_eq!(limits["links_max_bytes"].as_u64(), Some(LINKS_MAX_BYTES as u64));
    assert_eq!(limits["link_max_bytes"].as_u64(), Some(LINK_MAX_BYTES as u64));
    assert_eq!(limits["links_max_count"].as_u64(), Some(LINKS_MAX_COUNT as u64));
    assert_eq!(limits["live_shown_for_ms"].as_u64(), Some(LIVE_SHOWN_FOR_MS));
    assert_eq!(limits["live_max_ahead_ms"].as_u64(), Some(LIVE_MAX_AHEAD_MS));
    assert_eq!(limits["live_max"].as_u64(), Some(LIVE_MAX));
    for r in fx["live_ahead"].as_array().unwrap() {
        let (live, now, want) = (r[0].as_u64().unwrap(), r[1].as_u64().unwrap(), r[2].as_bool().unwrap());
        assert_eq!(live_ahead(live, now), want, "live {live} ahead of {now}");
    }
    for r in fx["both_refusal"].as_array().unwrap() {
        let (public, friends) = (r[0].as_str().unwrap(), r[1].as_str().unwrap());
        assert_eq!(both_refusal(public, friends), r[2].as_str(), "{public} with {friends}");
    }
    for case in fx["merge_three"].as_array().unwrap() {
        let pair = |k: &str| (case[k][0].as_str().unwrap(), case[k][1].as_str().unwrap());
        let (public, friends) = merge_three(pair("base"), pair("local"), pair("other"));
        assert_eq!((public.as_str(), friends.as_str()), pair("want"), "{}", case["about"]);
    }
    for r in fx["refusals"].as_array().unwrap() {
        let text = r[0].as_str().unwrap();
        assert_eq!(refusal(text), r[1].as_str(), "refusal of {text:?}");
    }
    for r in fx["generated_refusals"].as_array().unwrap() {
        assert_eq!(refusal(&generated(r)), r["want"].as_str(), "{}", r["about"]);
    }
    for r in fx["live_shown"].as_array().unwrap() {
        let (at, now, want) = (r[0].as_u64(), r[1].as_u64().unwrap(), r[2].as_bool().unwrap());
        assert_eq!(live_shown(at, now), want, "live {at:?} at {now}");
    }
    for case in fx["split"].as_array().unwrap() {
        let links: Vec<(Link, bool)> = case["links"]
            .as_array()
            .unwrap()
            .iter()
            .map(|pair| (serde_json::from_value(pair[0].clone()).unwrap(), pair[1].as_bool().unwrap()))
            .collect();
        let (public, friends) = split(&links, case["live"].as_u64());
        assert_eq!(public.to_text(), case["public"].as_str().unwrap(), "{}", case["about"]);
        assert_eq!(friends.to_text(), case["friends"].as_str().unwrap(), "{}", case["about"]);
        assert_eq!(refusal(&public.to_text()), None, "a split set is one a server keeps: {}", case["about"]);
        assert_eq!(refusal(&friends.to_text()), None, "a split set is one a server keeps: {}", case["about"]);
    }
}

/// The sites file the apps ship (data/social/sites.json) reads, and the fixture's recognition and
/// add-box rows hold against it: which site an address belongs to, and the link a typed name makes.
///
/// Seen red 2026-11-29 with `host_of` no longer lower-casing the host: "https://TWITCH.TV/ann" was a
/// plain link (left None, right Some("twitch")); and with `make_link` keeping letters outside ASCII
/// as typed (the critic's review): "https://аpple.com/x" was refused (left "link_not_ascii", right
/// its plain form "https://xn--pple-43d.com/x").
#[test]
fn the_sites_file_reads_and_recognises_addresses() {
    let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/social/sites.json");
    let sites = parse_sites(&std::fs::read_to_string(path).expect("the sites file is there")).expect("it reads");
    assert!(sites.iter().any(|s| s.id == "twitch" && s.stream), "Twitch is a stream site");
    let fx = fixture();
    for r in fx["site_for"].as_array().unwrap() {
        let url = r[0].as_str().unwrap();
        assert_eq!(site_for(url, &sites).map(|s| s.id.as_str()), r[1].as_str(), "the site of {url:?}");
    }
    for r in fx["make_link"].as_array().unwrap() {
        let (id, typed, want) = (r[0].as_str().unwrap(), r[1].as_str().unwrap(), r[2].as_str().unwrap());
        let site = sites.iter().find(|s| s.id == id);
        assert!(id.is_empty() || site.is_some(), "the fixture names a site the file has: {id}");
        let got = match make_link(site, typed) {
            Ok(url) => url,
            Err(why) => why.to_string(),
        };
        assert_eq!(got, want, "{typed:?} with {id:?}");
    }
    assert!(parse_sites(r#"{"sites":[{"id":"a","name":"A","icon":"globe","hosts":["a.ex"]},{"id":"a","name":"B","icon":"globe","hosts":["b.ex"]}]}"#).is_err(), "two sites with one id");
    assert!(parse_sites(r#"{"sites":[{"id":"a","name":"A","icon":"globe","hosts":["a.ex"],"link":"https://a.ex/me"}]}"#).is_err(), "a link with no {{handle}}");
    assert!(parse_sites(r#"{"sites":[{"id":"a","name":"A","icon":"globe","hosts":[]}]}"#).is_err(), "a site with no host");
}

/// A HELD COPY'S LINKS ARE HELD TO THE PUBLIC LINKS HERE NOW (the critic's review of 2026-11-29): a
/// link since moved to friends only, or an "I'm live" since turned off, exposes the held copy, and
/// narrowing leaves only what is still public (the live time only beside a stream link still public).
///
/// Seen red 2026-11-29 with `links_exposed` checking only the live time: "a link since kept for
/// friends exposes the held copy" failed.
#[test]
fn a_held_copy_is_held_to_the_public_links_now() {
    let held = r#"{"links":[{"url":"https://www.twitch.tv/ann","stream":true},{"url":"https://www.facebook.com/ann"}],"live":1764400000000}"#;
    let same = held;
    let fb_private = r#"{"links":[{"url":"https://www.twitch.tv/ann","stream":true}],"live":1764400000000}"#;
    let live_off = r#"{"links":[{"url":"https://www.twitch.tv/ann","stream":true},{"url":"https://www.facebook.com/ann"}]}"#;
    assert!(!links_exposed(held, same), "nothing changed");
    assert!(links_exposed(held, fb_private), "a link since kept for friends exposes the held copy");
    assert!(links_exposed(held, live_off), "a live time since turned off exposes it");
    assert!(!links_exposed(fb_private, held), "a held copy showing less exposes nothing");
    assert_eq!(narrowed(held, fb_private), fb_private, "Facebook left out");
    assert_eq!(narrowed(held, live_off), live_off, "the live time left out");
    assert_eq!(narrowed(held, "{}"), "{}", "nothing public now");
    let fb_only = r#"{"links":[{"url":"https://www.facebook.com/ann"}]}"#;
    assert_eq!(narrowed(held, fb_only), fb_only, "the stream link gone: no live time beside the link left");
}

/// A set read back from its text is the set written, and `join` gives back each link with its
/// Friends only choice (public first) and the live time; a text that is not a set reads as empty.
#[test]
fn a_set_round_trips_and_a_bad_text_reads_as_empty() {
    let links = vec![
        (Link { url: "https://twitch.tv/ann".into(), stream: true }, false),
        (Link { url: "https://example.org".into(), stream: false }, true),
    ];
    let (public, friends) = split(&links, Some(1_764_400_000_000));
    assert_eq!(parse(&public.to_text()), public);
    assert_eq!(parse(&friends.to_text()), friends);
    let (back, live) = join(&parse(&public.to_text()), &parse(&friends.to_text()));
    assert_eq!(back, links);
    assert_eq!(live, Some(1_764_400_000_000));
    for bad in ["", "not json", r#"{"github":"ann"}"#, r#"{"links":[{"url":"http://a.example"}]}"#] {
        assert_eq!(parse(bad), LinkSet::default(), "{bad:?} reads as no links");
    }
}
