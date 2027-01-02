//! Our own servers (2026-11-29; data/updater/mirrors.json, fetch.rs `to_part_from`): a release's big
//! files come from GitHub first and the project's servers after, one part file for all, every byte
//! checked against the signed manifest whichever host served it.

use super::*;
use crate::updater::test_server::{serve, sha256_hex, Mode};

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

/// An address nothing answers on (a port just let go).
fn refused_base() -> String {
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let a = l.local_addr().unwrap();
    drop(l);
    format!("http://{a}")
}

/// THE SERVERS ARE DATA, GITHUB FIRST: data/updater/mirrors.json lists the project's server with an
/// https address naming the file; a release's big file's addresses are GitHub's, then each server's
/// with the tag and the file's name filled in; a server without https or the file's name is refused.
///
/// Seen red 2026-11-29 with download_urls leaving the servers out: "the project's server is not among
/// the addresses: [\"https://github.com/...\"]".
#[test]
fn the_servers_are_data_and_github_comes_first() {
    let text = std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/updater/mirrors.json")).unwrap();
    let mirrors = choices::parse_mirrors(&text).expect("mirrors.json parses");
    assert!(mirrors.iter().any(|m| m.url.starts_with("https://united-humanity.us/")), "the project's own server is not listed: {mirrors:?}");
    let github = "https://github.com/Shaostoul/Humanity/releases/download/v0.1600.5/HumanityOS-windows-x64.exe";
    let urls = download_urls("v0.1600.5", "HumanityOS-windows-x64.exe", github);
    assert_eq!(urls.first().map(String::as_str), Some(github), "GitHub must come first: {urls:?}");
    assert!(urls.iter().any(|u| u == "https://united-humanity.us/releases/v0.1600.5/HumanityOS-windows-x64.exe"), "the project's server is not among the addresses: {urls:?}");
    assert!(choices::parse_mirrors(r#"{"mirrors":[{"id":"x","name":"x","url":"http://example.org/{name}"}]}"#).is_err(), "a server without https was taken");
    assert!(choices::parse_mirrors(r#"{"mirrors":[{"id":"x","name":"x","url":"https://example.org/file"}]}"#).is_err(), "a server address without the file's name was taken");
}

/// A DOWNLOAD GOES ON FROM THE NEXT HOST WHEN ONE FAILS, CONTINUING THE SAME PART: the first address
/// refuses, the second serves; a part already holding half the file is continued on the second host
/// with a Range request, not fetched again; a stop stops at once.
///
/// Seen red 2026-11-29 with to_part_from trying the first address only: "the download did not go on
/// from the project's server".
#[test]
fn a_download_goes_on_from_the_next_host_continuing_the_same_part() {
    let file: Vec<u8> = (0..200_000u32).map(|i| (i % 253) as u8).collect();
    let server = serve(vec![(leak("/v0.1600.6/app".into()), file.clone())], Mode::Ranges);
    let urls = vec![refused_base(), format!("{}/v0.1600.6/app", server.base)];
    let dir = humanity_core::test_temp::dir("mirror_next");
    let part = dir.path().join("app.part");
    std::fs::write(&part, &file[..100_000]).unwrap();
    let got = fetch::to_part_from(&urls, &part, file.len() as u64, &mut |_| true);
    let (fetched, from) = got.expect("the download did not go on from the project's server");
    assert_eq!((fetched.sha256, from), (sha256_hex(&file), 1));
    assert_eq!(server.ranges_for("/v0.1600.6/app"), vec![Some("bytes=100000-".to_string())], "the part was not continued on the next host");
    let stopped = fetch::to_part_from(&urls, &dir.path().join("other.part"), file.len() as u64, &mut |_| false);
    assert_eq!(stopped.err().as_deref(), Some(fetch::STOPPED));
}

/// THE PHONE'S WHOLE APK COMES FROM THE PROJECT'S SERVER WHEN GITHUB'S DOWNLOAD HOST FAILS, CHECKED THE
/// SAME: GitHub's address refuses, the server serves the APK, and it is kept only because it matches
/// the release's checksum; a server serving other bytes is refused.
///
/// Seen red 2026-11-29 with the phone's download given GitHub's address alone: "the APK did not come
/// from the project's server: [\"Failed(app_update.failed_download)\"]".
#[test]
fn the_phones_whole_apk_comes_from_the_server_when_github_fails() {
    let apk: Vec<u8> = (0..300_000u32).map(|i| (i % 249) as u8).collect();
    let tag = "v0.1600.7";
    let sum = format!("{}  {}\n", sha256_hex(&apk), phone::APK_NAME);
    let server = serve(
        vec![(leak(format!("/{tag}/sum")), sum.into_bytes()), (leak(format!("/mirror/{tag}/apk")), apk.clone()), (leak(format!("/bad/{tag}/apk")), vec![0u8; 300_000])],
        Mode::Ranges,
    );
    let run = |mirror: &str, dir: &humanity_core::test_temp::TempPath| {
        let (tx, rx) = std::sync::mpsc::channel();
        let reply = Reply { tx, waker: Waker::default() };
        phone_download(
            PhoneDownload {
                ver: tag.into(),
                apk_urls: vec![refused_base(), format!("{}/{mirror}/{tag}/apk", server.base)],
                sum_url: format!("{}/{tag}/sum", server.base),
                whole_size: apk.len() as u64,
                folder: dir.path().to_path_buf(),
                planned: None,
                job: None,
                sources: Vec::new(),
                plan_fn: |_| Ok(None),
                inspect_fn: |_, _| Err(phone::Refusal::UpdateApkRefused("this test inspects no update APK".into())),
                gate_fn: |_| hold::Read::NoHold,
                metered: || false,
                watch_network: false,
                charging: None,
                notes: NotesJob::default(),
                notes_sha: None,
            },
            &reply,
        );
        rx.try_iter()
            .filter_map(|m| match m {
                UpdateMsg::Applied(v) => Some(format!("Applied({v})")),
                UpdateMsg::Failed(k, _) => Some(format!("Failed({k})")),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let dir = humanity_core::test_temp::dir("mirror_apk");
    let got = run("mirror", &dir);
    assert_eq!(got, vec![format!("Applied({tag})")], "the APK did not come from the project's server: {got:?}");
    let dir = humanity_core::test_temp::dir("mirror_apk_bad");
    let got = run("bad", &dir);
    assert_eq!(got, vec!["Failed(app_update.checksum_mismatch)".to_string()], "a server's other bytes were kept: {got:?}");
}

/// A SERVER ON THIS COMPUTER OR A PRIVATE NETWORK IS REFUSED (2026-11-29, the critic's third look): a
/// mirrors.json edited to point inside a network would turn every app into a prober of it, so loopback,
/// private, link-local and shared addresses, IPv6 ones and IPv4 ones written as IPv6 included, and names
/// only a local network resolves, are refused, judged by the address the WHATWG URL parser reads
/// (ureq 3's `http::Uri` reads no other server, src/net/http.rs's tests), not by its spelling; a public name or address is taken. (Where a name leads in DNS is
/// not checked: choices.rs says why.)
///
/// Seen red 2026-11-29 with any https host taken: "https://127.0.0.1/{name} was taken"; with the
/// spelling checked: "https://127.1/{name} was taken"; and without the special-purpose ranges:
/// "https://[64:ff9b::a00:1]/{name} was taken".
#[test]
fn a_server_on_this_computer_or_a_private_network_is_refused() {
    let file = |url: &str| format!(r#"{{"mirrors":[{{"id":"x","name":"x","url":"{url}"}}]}}"#);
    for url in [
        "https://127.0.0.1/{name}",
        "https://localhost:8443/{name}",
        "https://10.1.2.3/{name}",
        "https://172.20.0.1/{name}",
        "https://192.168.1.10/{name}",
        "https://169.254.169.254/{name}",
        "https://100.64.0.1/{name}",
        "https://[::1]/{name}",
        "https://[fd00::1]/{name}",
        "https://[fe80::1]/{name}",
        "https://[::ffff:127.0.0.1]/{name}",
        "https://0.0.0.0/{name}",
        "https://nas.local/{name}",
        "https://router.lan/{name}",
        "https://intranet/{name}",
        "https://user@192.168.0.1/{name}",
        // The address the URL parser reads, not its spelling (the critic's fourth look).
        "https://127.1/{name}",
        "https://0x7f.1/{name}",
        "https://0177.0.0.1/{name}",
        "https://10.1/{name}",
        "https://192.168.1/{name}",
        "https://localhost./{name}",
        "https://foo.local./{name}",
        // Special-purpose ranges (the critic's fifth look).
        "https://[64:ff9b::a00:1]/{name}",
        "https://[::127.0.0.1]/{name}",
        "https://[2002:7f00:1::]/{name}",
        "https://[fec0::1]/{name}",
        "https://[ff02::1]/{name}",
        "https://[2001:db8::1]/{name}",
        "https://0.1.2.3/{name}",
        "https://198.18.0.1/{name}",
        "https://240.0.0.1/{name}",
        "https://192.0.0.1/{name}",
        "https://224.0.0.1/{name}",
        "https://192.0.2.7/{name}",
        "https://[::ffff:0:7f00:1]/{name}",
        "https://[100::1]/{name}",
    ] {
        assert!(choices::parse_mirrors(&file(url)).is_err(), "{url} was taken");
    }
    for url in ["https://united-humanity.us/releases/{tag}/{name}", "https://93.184.216.34/{name}", "https://[2606:4700::1111]/{name}"] {
        assert!(choices::parse_mirrors(&file(url)).is_ok(), "{url} was refused");
    }
}

/// THE GAME'S WORLD COMES FROM GITHUB, and from our own server only in an emergency (2027-01-01: 607 MB a
/// person would use up the server's month of traffic after about 5,000 people): after a few tries in a row
/// that brought nothing, and GitHub is still asked first then.
#[test]
fn the_games_world_comes_from_github_and_from_our_server_only_in_an_emergency() {
    let github = "https://github.com/Shaostoul/Humanity/releases/download/v0.1602.0/HumanityOS-linux-x64-whole.zip";
    let after = choices::large_download().own_server_after_tries;
    assert!(after >= 3, "our server is asked after {after} tries");
    for tries in 0..after {
        assert_eq!(world_urls("v0.1602.0", "HumanityOS-linux-x64-whole.zip", github, tries), vec![github.to_string()], "after {tries} tries");
    }
    let urls = world_urls("v0.1602.0", "HumanityOS-linux-x64-whole.zip", github, after);
    assert_eq!(urls[0], github);
    assert_eq!(urls[1], "https://united-humanity.us/releases/v0.1602.0/HumanityOS-linux-x64-whole.zip");
}
