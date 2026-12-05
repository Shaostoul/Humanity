//! The phone app's own updates (src/updater/phone.rs, 2026-11-27): which release it offers, the
//! checksum it holds the download to, what a start clears, and that the Java, the manifest and the
//! release workflow agree with the Rust about names.

use super::*;
use crate::updater::{parse_feed, UpdateState, UpdateTarget, Updater};
use std::io::Write;

/// GitHub's release feed as it answers, newest first, cut to the fields the updater reads: a
/// release whose APK is not attached yet (desktop binaries and the signed manifest only), an asset
/// release (instrument packs, with checksums of their own), a release with an APK but no checksum
/// beside it, then two complete phone releases.
fn feed() -> String {
    let asset = |tag: &str, name: &str, size: u64| {
        format!(r#"{{"name":"{name}","browser_download_url":"https://example.invalid/{tag}/{name}","size":{size}}}"#)
    };
    let release = |tag: &str, assets: &[String]| {
        format!(r#"{{"tag_name":"{tag}","name":null,"body":"notes for {tag}","published_at":"2026-11-27T00:00:00Z","prerelease":false,"draft":false,"assets":[{}]}}"#, assets.join(","))
    };
    let desktop = |tag: &str| vec![asset(tag, "HumanityOS-windows-x64.exe", 60_000_000), asset(tag, "HumanityOS-linux-x64", 60_000_000), asset(tag, "release-manifest.json", 900)];
    let phone = |tag: &str| vec![asset(tag, APK_NAME, 91_234_567), asset(tag, APK_SUM_NAME, 95)];
    let releases = [
        release("v0.1581.0", &desktop("v0.1581.0")),
        release("assets-instruments-1", &[asset("assets-instruments-1", "choir.tar", 40_000_000), asset("assets-instruments-1", "choir.tar.sha256", 75)]),
        release("v0.1580.0", &[desktop("v0.1580.0"), vec![asset("v0.1580.0", APK_NAME, 91_000_000)]].concat()),
        release("v0.1579.0", &[desktop("v0.1579.0"), phone("v0.1579.0")].concat()),
        release("v0.1578.0", &phone("v0.1578.0")),
    ];
    format!("[{}]", releases.join(","))
}

/// A phone updater at `current`, holding the feed above as a check would have left it.
fn phone_at(current: &str) -> Updater {
    let mut u = Updater::new(current);
    u.target = UpdateTarget::Phone;
    u.available_releases = parse_feed(&feed()).expect("the feed parses");
    u
}

/// THE FEED PARSER PICKS THE APK and passes over every release without one: the release whose APK
/// is not attached yet, the asset release, and the release whose APK has no checksum beside it.
/// The newest complete phone release is offered, by its APK's address and size.
///
/// Seen red 2026-11-27 with `apk_assets` returning the APK alone (its checksum not asked for):
/// "an APK without its checksum is not an update the phone can check".
#[test]
fn the_feed_parser_picks_the_apk_and_passes_over_releases_without_one() {
    let releases = parse_feed(&feed()).expect("the feed parses");
    assert!(apk_assets(&releases[0].assets).is_none(), "a release whose APK is not attached yet has no phone update");
    assert!(apk_assets(&releases[1].assets).is_none(), "an asset release has no phone update");
    assert!(apk_assets(&releases[2].assets).is_none(), "an APK without its checksum is not an update the phone can check");
    let mut u = phone_at("0.1577.0");
    u.evaluate_update();
    match &u.state {
        UpdateState::Available { version, download_url, asset_size, .. } => {
            assert_eq!(version, "v0.1579.0", "offered {version}, the release whose APK has no checksum: {:?}", u.state);
            assert_eq!(download_url, &format!("https://example.invalid/v0.1579.0/{APK_NAME}"), "the phone downloads the APK, nothing else");
            assert_eq!(*asset_size, 91_234_567, "the line shows the APK's own size");
        }
        other => panic!("the newest complete phone release was not offered: {other:?}"),
    }
}

/// A NEWER RELEASE IS OFFERED; AN EQUAL OR OLDER ONE IS NOT (Android would refuse to put an older
/// version over a newer one anyway, and the same version is no update). The two complete phone
/// releases only, so this asks about versions and nothing else.
///
/// Seen red 2026-11-27 with the version comparison skipped for the phone: "a phone at 0.1579.0 was
/// offered an update that is not newer: Available { version: \"v0.1579.0\", ...".
#[test]
fn a_newer_release_is_offered_and_an_equal_or_older_one_is_not() {
    let at = |current: &str| {
        let mut u = phone_at(current);
        u.available_releases.retain(|r| r.tag_name == "v0.1579.0" || r.tag_name == "v0.1578.0");
        u.evaluate_update();
        u
    };
    let u = at("0.1578.5");
    assert!(
        matches!(&u.state, UpdateState::Available { version, .. } if version == "v0.1579.0"),
        "a phone at 0.1578.5 was not offered v0.1579.0: {:?}",
        u.state
    );
    for current in ["0.1579.0", "0.1579.1", "0.1580.0", "0.1600.0"] {
        let u = at(current);
        assert_eq!(u.state, UpdateState::UpToDate, "a phone at {current} was offered an update that is not newer: {:?}", u.state);
    }
}

/// A one-file web server on 127.0.0.1 (no firewall prompt), answering each path with its bytes and
/// anything else with 404, until the test process ends. Returns its address.
fn serve(files: Vec<(&'static str, Vec<u8>)>) -> String {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind a loopback port");
    let addr = listener.local_addr().expect("its address");
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut s) = stream else { continue };
            let mut buf = [0u8; 4096];
            let n = std::io::Read::read(&mut s, &mut buf).unwrap_or(0);
            let request = String::from_utf8_lossy(&buf[..n]).to_string();
            let path = request.split_whitespace().nth(1).unwrap_or("").to_string();
            match files.iter().find(|(p, _)| *p == path) {
                Some((_, body)) => {
                    let _ = write!(s, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
                    let _ = s.write_all(body);
                }
                None => {
                    let _ = s.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
                }
            }
        }
    });
    format!("http://{addr}")
}

fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    hex::encode(Sha256::digest(bytes))
}

/// The files the download left in `dir`.
fn left_in(dir: &Path) -> Vec<String> {
    std::fs::read_dir(dir).map(|it| it.flatten().filter_map(|e| e.file_name().into_string().ok()).collect()).unwrap_or_default()
}

/// A CHECKSUM MISMATCH REFUSES, and leaves nothing behind for the installer: the APK is downloaded
/// (through the same streaming the desktop uses), hashed, found different from the published
/// checksum, and deleted. With the right checksum the same download is kept under its final name.
/// A checksum file that is not a checksum (a web page, say) stops it before the APK is fetched.
///
/// Seen red 2026-11-27 with the comparison in download_apk skipped: "a download that does not match
/// its checksum was kept: Ok(\"...HumanityOS-0.1580.0.apk\")".
#[test]
fn a_checksum_mismatch_refuses_and_leaves_nothing() {
    let apk: Vec<u8> = (0..300_000u32).map(|i| (i % 251) as u8).collect();
    let right = format!("{}  {APK_NAME}\n", sha256_hex(&apk));
    let wrong = format!("{}  {APK_NAME}\n", sha256_hex(b"some other file"));
    let base = serve(vec![
        ("/apk", apk.clone()),
        ("/right.sha256", right.into_bytes()),
        ("/wrong.sha256", wrong.into_bytes()),
        ("/page.sha256", b"<!doctype html><title>Not Found</title>".to_vec()),
    ]);
    let apk_url = format!("{base}/apk");

    let dir = humanity_core::test_temp::dir("phone_update_mismatch");
    let got = download_apk(&[apk_url.clone()], &format!("{base}/wrong.sha256"), dir.path(), "v0.1580.0", 0, &mut |_| true);
    assert!(matches!(got, Err(Refusal::Mismatch { .. })), "a download that does not match its checksum was kept: {got:?}");
    assert!(left_in(dir.path()).is_empty(), "a refused download left files for the installer: {:?}", left_in(dir.path()));

    let got = download_apk(&[apk_url.clone()], &format!("{base}/page.sha256"), dir.path(), "v0.1580.0", 0, &mut |_| true);
    assert!(matches!(got, Err(Refusal::NoChecksum(_))), "a checksum file that is not a checksum was taken: {got:?}");
    assert!(left_in(dir.path()).is_empty(), "the APK was fetched although its checksum was unreadable: {:?}", left_in(dir.path()));

    let mut last = 0.0f32;
    let got = download_apk(&[apk_url.clone()], &format!("{base}/right.sha256"), dir.path(), "v0.1580.0", 0, &mut |p| {
        last = p;
        true
    });
    let path = got.expect("the download that matches its checksum is kept");
    assert_eq!(path, dir.path().join("HumanityOS-0.1580.0.apk"));
    assert_eq!(std::fs::read(&path).expect("read it back"), apk, "the kept file is the APK served");
    assert_eq!(left_in(dir.path()), vec!["HumanityOS-0.1580.0.apk".to_string()], "only the checked file stays (no .part)");
    assert!((last - 1.0).abs() < 1e-6, "the progress reached the end: {last}");
}

/// The checksum file reads the way `sha256sum` writes it (android/build-apk.sh), and nothing else
/// passes for it.
#[test]
fn the_checksum_file_reads_as_sha256sum_writes_it() {
    let hex = "ab".repeat(32);
    assert_eq!(parse_checksum(&format!("{hex}  {APK_NAME}\n")), Some(hex.clone()));
    assert_eq!(parse_checksum(&format!("{hex} *{APK_NAME}\r\n")), Some(hex.clone()), "binary mode's star");
    assert_eq!(parse_checksum(&hex.to_uppercase()), Some(hex.clone()), "the digest alone, in capitals");
    assert_eq!(parse_checksum(&format!("{hex}  HumanityOS-android-arm64-test-signed.apk")), None, "another file's checksum");
    // text-cut-ok: the digest is ASCII hex digits, one byte each
    assert_eq!(parse_checksum(&format!("{}  {APK_NAME}", &hex[..62])), None, "a short digest");
    // text-cut-ok: the digest is ASCII hex digits, one byte each
    assert_eq!(parse_checksum(&format!("{}zz  {APK_NAME}", &hex[..62])), None, "not hex");
    assert_eq!(parse_checksum(&format!("{hex}  {APK_NAME}\n{hex}  other.apk\n")), None, "more than the one line");
    assert_eq!(parse_checksum(""), None);
}

/// A start clears every update, and every half-downloaded one, not newer than the version running (it
/// was installed, or it is older); a newer one waits for Install, and a newer half-downloaded one stays
/// to continue where it stopped (2026-11-28; before, every `.part` went at each start).
///
/// Seen red 2026-11-28 against the stale() of the day before: it deleted the newer part too,
/// "[..., \"HumanityOS-0.1582.0.apk.part\"]".
#[test]
fn a_start_clears_half_downloads_and_installed_updates() {
    let names: Vec<String> = [
        "HumanityOS-0.1579.0.apk",
        "HumanityOS-0.1580.0.apk",
        "HumanityOS-0.1581.0.apk",
        "HumanityOS-0.1582.0.apk.part",
        "HumanityOS-0.1579.0.apk.part",
        "something.part",
        "notes.txt",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let gone = stale(&names, "0.1580.0");
    assert_eq!(gone, vec!["HumanityOS-0.1579.0.apk", "HumanityOS-0.1580.0.apk", "HumanityOS-0.1579.0.apk.part", "something.part"]);
}

/// Every reason the update stops says a sentence of its own from data/i18n/en.json.
#[test]
fn every_refusal_says_a_sentence_of_its_own() {
    let all = [
        Refusal::NoChecksum(String::new()),
        Refusal::Download(String::new()),
        Refusal::Mismatch { expected: String::new(), got: String::new() },
        Refusal::NotAPhone,
        Refusal::Missing(String::new()),
        Refusal::Installer(String::new()),
        Refusal::NotSigned(String::new()),
        Refusal::RecordInvalid(String::new()),
        Refusal::OnMobileData,
        Refusal::FileMismatch(String::new()),
        Refusal::Held,
        Refusal::HoldUnreadable(String::new()),
    ];
    for r in all {
        assert!(humanity_core::i18n::has(r.words_key()), "{r:?} names {}, which data/i18n/en.json lacks", r.words_key());
    }
}

/// The Java reads the folder the Rust writes into, by the names the Rust gives its files; the
/// manifest declares the permissions and the receiver (tests/android_manifest_lint.rs holds those).
#[test]
fn the_java_serves_the_folder_and_names_the_rust_writes() {
    let root = std::path::Path::new(env!("HUMANITY_REPO_ROOT"));
    let java = std::fs::read_to_string(root.join("android/java/us/united_humanity/humanityos/UpdateInstall.java")).expect("UpdateInstall.java");
    assert!(java.contains(&format!("FOLDER = \"{UPDATE_FOLDER}\";")), "UpdateInstall.java serves another folder than {UPDATE_FOLDER:?}");
    assert!(java.contains(r#"name.matches("HumanityOS-[0-9A-Za-z.\\-]+\\.apk")"#), "UpdateInstall.java's safeName changed: check file_name still makes names it serves");
    for version in ["v0.1580.0", "0.1580.0", "v1.0.0-rc.1"] {
        let name = file_name(version);
        let middle = name.strip_prefix("HumanityOS-").and_then(|m| m.strip_suffix(".apk")).expect("the name's shape");
        assert!(!middle.is_empty() && middle.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-') && !name.contains(".."), "{name} is not a name the Java serves");
    }
    assert_eq!(file_name("v0.1580.0/../../x"), "HumanityOS-0.1580.0....x.apk", "a slash never reaches the name");
    // The update APK's name (2026-11-28, data_sync.rs) is one the Java serves too, and reads back as
    // its version for the start's clean-up.
    let update = update_file_name("v0.1580.0");
    assert_eq!(update, "HumanityOS-0.1580.0.update.apk");
    let middle = update.strip_prefix("HumanityOS-").and_then(|m| m.strip_suffix(".apk")).expect("the name's shape");
    assert!(middle.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-'), "{update} is not a name the Java serves");
    assert_eq!(stale(&[update.clone(), format!("{update}.part")], "0.1580.0"), vec![update.clone(), format!("{update}.part")], "an installed update APK is cleared");
    assert!(stale(&[update.clone(), format!("{update}.part")], "0.1579.0").is_empty(), "a newer update APK, or its part, was cleared");
}

/// The release workflow publishes the checksum the phone reads, beside the APK, and checks it
/// matches before publishing (.github/workflows/build-android.yml, android/build-apk.sh). Since
/// 2026-11-28 the same for the update APK (the program alone, super::super::data_sync), which the
/// build makes from the APK by taking its page files out.
///
/// The update APK's lines seen red 2026-11-28 against the workflow before the change: "the release
/// workflow does not publish HumanityOS-android-arm64-update.apk".
#[test]
fn the_release_workflow_publishes_the_checksum_the_phone_reads() {
    let root = std::path::Path::new(env!("HUMANITY_REPO_ROOT"));
    let workflow = std::fs::read_to_string(root.join(".github/workflows/build-android.yml")).expect("build-android.yml");
    let update = crate::updater::data_sync::UPDATE_APK_NAME;
    for name in [APK_NAME.to_string(), APK_SUM_NAME.to_string(), update.to_string(), format!("{update}.sha256")] {
        assert!(workflow.contains(&format!("dist/{name}")), "the release workflow does not publish {name}");
    }
    assert!(workflow.contains("sha256sum -c"), "the release workflow must check the checksum against the APK before publishing it");
    assert!(workflow.contains(&format!("sha256sum -c {update}.sha256")), "the release workflow must check the update APK's checksum too");
    let build = std::fs::read_to_string(root.join("android/build-apk.sh")).expect("build-apk.sh");
    assert!(build.contains("sha256sum") && build.contains(".sha256"), "android/build-apk.sh no longer writes the APK's checksum");
    assert!(build.contains("zip -q -d \"$WORK/unaligned-update.apk\" 'assets/*'"), "android/build-apk.sh no longer makes the update APK without the page files");
}

fn update_install_java() -> String {
    let root = std::path::Path::new(env!("HUMANITY_REPO_ROOT"));
    std::fs::read_to_string(root.join("android/java/us/united_humanity/humanityos/UpdateInstall.java")).expect("UpdateInstall.java")
}

/// The text of the Java method that starts with `head`, up to its closing brace at the method's own
/// indentation, with `//` comments taken out (their words mention the calls).
fn java_method(src: &str, head: &str) -> String {
    let start = src.find(head).unwrap_or_else(|| panic!("UpdateInstall.java has no method {head:?}"));
    let indent = src[..start].rsplit('\n').next().unwrap_or("").len();
    let close = format!("\n{}}}", " ".repeat(indent));
    let text = src[start..].replace("\r\n", "\n");
    let end = text.find(&close).map(|e| e + close.len()).unwrap_or(text.len());
    text[..end].lines().map(|l| l.split("//").next().unwrap_or("")).collect::<Vec<_>>().join("\n")
}

/// UpdateInstall.java ANSWERS IN THE WORDS THE RUST READS (2026-11-28, the session hand-off): the
/// two "needs the person" answers of `install`, the three answers `take` hands over, and each word
/// `failureWord` writes; and each of those says a sentence of its own from data/i18n/en.json. javac
/// checks the Java against Android, never against this file, so a renamed word would only show on a
/// phone, as an answer the line silently ignores.
///
/// Seen red 2026-11-28 against the ACTION_VIEW UpdateInstall.java of the day before: "UpdateInstall.java
/// does not answer \"needs-person:allow\""; and, once the stage step's signed-bytes answer was added,
/// against the first session UpdateInstall.java: "UpdateInstall.java does not answer
/// \"needs-person:unsigned:\""; and, once that answer became a refusal in both modes (renamed), against
/// the previous one: "UpdateInstall.java does not answer \"refused:not-signed:\"".
#[test]
fn the_java_answers_in_the_words_the_rust_reads() {
    let java = update_install_java();
    for (name, word) in [("NEEDS_ALLOW", NEEDS_ALLOW), ("NEEDS_NEWER_ANDROID", NEEDS_NEWER_ANDROID), ("NOT_SIGNED", NOT_SIGNED)] {
        assert!(java.contains(&format!("{name} = \"{word}\";")), "UpdateInstall.java does not answer {word:?}");
    }
    let words = java_method(&java, "static String failureWord(int status)");
    for (word, key) in FAILURE_WORDS {
        assert!(words.contains(&format!("return \"{word}\";")), "UpdateInstall.java's failureWord no longer writes {word:?}:\n{words}");
        assert!(humanity_core::i18n::has(key), "the failure {word:?} names {key}, which data/i18n/en.json lacks");
        let parts = vec!["failed".to_string(), word.to_string(), "Android's message".to_string()];
        assert_eq!(parse_answer(&parts), Some(Answer::Failed { key, detail: "Android's message".into() }));
    }
    for answer in ["confirm", "declined", "failed"] {
        assert!(java.contains(&format!("new String[] {{ \"{answer}\"")), "UpdateInstall.java no longer answers {answer:?}");
    }
    assert_eq!(parse_answer(&["confirm".into()]), Some(Answer::Confirm));
    assert_eq!(parse_answer(&["declined".into()]), Some(Answer::Declined));
    assert_eq!(parse_answer(&["something new".into()]), None, "an answer the app does not know says nothing");
    for (java_word, key) in [(NEEDS_ALLOW, "app_update.fallback_allow"), (NEEDS_NEWER_ANDROID, "app_update.fallback_android")] {
        assert_eq!(parse_handoff(java_word), Ok(Handoff::NeedsPerson { key, detail: String::new() }));
        assert!(humanity_core::i18n::has(key), "{key} is missing from data/i18n/en.json");
    }
    let other = "ab".repeat(32);
    match parse_handoff(&format!("{NOT_SIGNED}{other}")) {
        Err(Refusal::NotSigned(detail)) => assert!(detail.contains(&other), "the detail does not name the file's hash: {detail}"),
        got => panic!("bytes the signed manifest contradicts must be refused, never asked about: {got:?}"),
    }
    assert_eq!(parse_handoff(""), Ok(Handoff::Staged));
    assert!(matches!(parse_handoff("java.lang.SecurityException: no"), Err(Refusal::Installer(_))));
}

/// UpdateInstall.java CHECKS THE UPDATE APK'S CERTIFICATE BEFORE ITS MANIFEST IS READ, IN THE WORDS
/// THE RUST READS (2026-12-04, BUG-460; data_sync.rs `Vouch::UpdateApk`): `inspect` asks Android's own
/// APK verifier for the update APK's signing certificates (`getPackageArchiveInfo`, which verifies the
/// signature it reads), compares them with the installed app's (`getPackageInfo` of its own package)
/// and the package names, and only then reads the data manifest out of it, from the entry the build puts
/// it in. javac checks none of this against the Rust.
///
/// Seen red 2026-12-04 before `inspect` existed: "UpdateInstall.java has no method \"public static
/// String[] inspect(\"".
#[test]
fn the_java_checks_the_update_apks_certificate_before_reading_its_manifest() {
    let java = update_install_java();
    assert!(java.contains(&format!("SAME_KEY = \"{SAME_KEY}\";")), "UpdateInstall.java does not answer {SAME_KEY:?}");
    assert!(java.contains(&format!("OTHER_KEY = \"{OTHER_KEY}\";")), "UpdateInstall.java does not answer {OTHER_KEY:?}");
    let entry = crate::updater::data_sync::DATA_MANIFEST_IN_APK;
    assert!(java.contains(&format!("MANIFEST_ENTRY = \"{entry}\";")), "UpdateInstall.java reads the data manifest from another entry than {entry:?}");
    let inspect = java_method(&java, "public static String[] inspect(");
    let at = |what: &str| inspect.find(what).unwrap_or_else(|| panic!("inspect does not call {what}:\n{inspect}"));
    let (archive, installed, signing) = (at("getPackageArchiveInfo("), at("getPackageInfo(context.getPackageName()"), at("GET_SIGNING_CERTIFICATES"));
    let (compare, package, read) = (at(".equals(new HashSet<Signature>"), at("context.getPackageName().equals(update.packageName)"), at("zip.getEntry(MANIFEST_ENTRY)"));
    assert!(signing < archive && archive < compare && installed < compare, "inspect compares certificates before it has both:\n{inspect}");
    assert!(compare < read && package < read, "inspect reads the manifest before the certificate and the package are checked:\n{inspect}");
    assert!(java.contains("getApkContentsSigners()"), "the certificates compared are not the APK's current signers");
    // Every answer `inspect` gives is one the Rust reads.
    assert!(inspect.contains("new String[] { SAME_KEY, version,") && inspect.contains("new String[] { OTHER_KEY,") && inspect.contains("new String[] { \"failed\","));
    assert!(matches!(parse_inspect(&[OTHER_KEY.into(), "AB".into()], "0.1.0"), Err(Refusal::UpdateApkRefused(_))));
    assert!(humanity_core::i18n::has(UPDATE_APK_REFUSED_KEY), "{UPDATE_APK_REFUSED_KEY} is missing from data/i18n/en.json");
    // The build puts the data manifest into the update APK, from the same generator as the release's.
    let root = std::path::Path::new(env!("HUMANITY_REPO_ROOT"));
    let build = std::fs::read_to_string(root.join("android/build-apk.sh")).expect("build-apk.sh");
    assert!(build.contains("gen-data-manifest.js") && build.contains(entry), "android/build-apk.sh does not put {entry} into the update APK");
}

/// ONLY AN INSTALL BY ITSELF ASKS ANDROID FOR NO QUESTION, AND IT NEVER POPS ANDROID'S WINDOW UP OVER
/// THE PERSON (2026-11-28; docs/reference/findings/2026-11-28-android-self-update.md): `stage`
/// asks for USER_ACTION_NOT_REQUIRED only when by itself, and before that answers "needs the person"
/// on Android 11 and older (no such request there) and while "Install unknown apps" is off for
/// HumanityOS (Android would block it and show its own dialog). When Android wants the person for
/// an install by itself, which starts while they are away, `onReceive` drops the session (the app
/// asks on its line) instead of starting Android's window from the background; an install the
/// person asked for starts it, as before.
///
/// Seen red 2026-11-28 against the ACTION_VIEW UpdateInstall.java of the day before: "UpdateInstall.java
/// never asks Android for USER_ACTION_NOT_REQUIRED".
#[test]
fn only_an_install_by_itself_asks_android_for_no_question() {
    let java = update_install_java();
    let install = java_method(&java, "public static String stage(");
    let asks_none = install.find("USER_ACTION_NOT_REQUIRED").expect("UpdateInstall.java never asks Android for USER_ACTION_NOT_REQUIRED");
    let code: String = java.lines().map(|l| l.split("//").next().unwrap_or("")).collect::<Vec<_>>().join("\n");
    assert_eq!(code.matches("USER_ACTION_NOT_REQUIRED").count(), 1, "USER_ACTION_NOT_REQUIRED is asked for in more than one place");
    let guard = install[..asks_none].rfind("if (byItself) {").expect("USER_ACTION_NOT_REQUIRED outside an `if (byItself)`");
    assert!(!install[guard..asks_none].contains('}'), "USER_ACTION_NOT_REQUIRED is not inside the `if (byItself)` block:\n{install}");
    let session = install.find("createSession(").expect("install makes a session");
    for check in ["SDK_INT < 31", "canRequestPackageInstalls()"] {
        let at = install.find(check).unwrap_or_else(|| panic!("install does not check {check}"));
        assert!(at < session, "install checks {check} only after making the session:\n{install}");
    }
    let receive = java_method(&java, "public void onReceive(");
    let pending = receive.find("STATUS_PENDING_USER_ACTION").expect("onReceive handles STATUS_PENDING_USER_ACTION");
    let by_itself = &receive[pending..];
    let open = by_itself.find("if (byItself) {").expect("onReceive tells an install by itself apart when Android wants the person");
    let branch = &by_itself[open..open + by_itself[open..].find("return;").expect("the branch returns")];
    assert!(branch.contains("abandonSession(") && branch.contains("\"confirm\""), "an install by itself that Android wants the person for must be dropped and asked on the line:\n{branch}");
    assert!(!branch.contains("startActivity"), "Android's window must not be started from the background for an install by itself:\n{branch}");
    assert!(by_itself.contains("startActivity(confirm)"), "an install the person asked for starts Android's question");
}

/// STAGING TAKES ONLY THE SIGNED BYTES AND HANDS NOTHING OVER (2026-11-28, the batch critic's
/// findings 1 and 3): `stage` streams the APK into a session, hashing it on the way, and for an
/// install by itself refuses bytes whose SHA-256 is not the one the signed release manifest names
/// (handed in by the Rust side), so what Android installs without asking is exactly what the manifest
/// lists, whatever happened to the file on the phone after the download; and it does not commit.
/// `commit` hands the session to Android only when the app, having asked again whether the person is
/// still away, says so; `abandon` drops it.
///
/// Seen red 2026-11-28 against the UpdateInstall.java that streamed and committed in one call:
/// "UpdateInstall.java has no method \"public static String stage(\""; and, once the batch critic's
/// second review asked for the signed hash in both modes, a failed hand-off dropped and leftovers
/// cleared at start, against the first two-step UpdateInstall.java: "stage does not compare the
/// streamed bytes' hash with the signed one in both modes"; and, once the third look asked that a
/// committed session waiting for the person be left alone, against the clear() that dropped every
/// session: "clear must leave committed sessions alone (SessionInfo.isCommitted, API 29)".
#[test]
fn staging_takes_only_the_signed_bytes_and_hands_nothing_over() {
    let java = update_install_java();
    let stage = java_method(&java, "public static String stage(");
    let copy = java_method(&java, "private static String copy(");
    assert!(copy.contains("MessageDigest.getInstance(\"SHA-256\")") && copy.contains("digest.update(buf, 0, n)"), "the stream into the session is not hashed:\n{copy}");
    let refuse = stage
        .find("if ((byItself || !sha256.isEmpty()) && !got.equalsIgnoreCase(sha256))")
        .expect("stage does not compare the streamed bytes' hash with the signed one in both modes (by itself always, asking whenever a signed hash is given)");
    let staged = stage.find("staged = id;").expect("stage keeps the session it streamed");
    assert!(refuse < staged, "stage keeps the session before checking its bytes:\n{stage}");
    assert!(stage[refuse..staged].contains("return NOT_SIGNED"), "bytes that are not the signed ones must be refused:\n{stage}");
    assert!(!stage.contains(".commit("), "stage must not hand the session to Android; commit does, once the app checked again:\n{stage}");
    assert!(java_method(&java, "public static String commit(").contains("session.commit("), "commit does not hand the session over");
    assert!(java_method(&java, "public static void abandon(").contains("abandonSession("), "abandon does not drop the staged session");
    let commit = java_method(&java, "public static String commit(");
    let caught = commit.find("catch (IOException | RuntimeException e)").expect("commit catches a failed hand-off");
    // text-cut-ok: `caught` is where `find` matched ASCII, so on a character boundary
    assert!(commit[caught..].contains("abandonSession(id)"), "a failed hand-off must drop its session, not leave it holding the APK:\n{commit}");
    let clear = java_method(&java, "public static void clear(");
    assert!(clear.contains("getMySessions()") && clear.contains("abandonSession("), "clear must drop the sessions left from an earlier run:\n{clear}");
    // Only sessions streamed and never handed over: a committed one may be waiting for the person's
    // confirmation (the batch critic's third look); before API 29 a committed one cannot be told
    // apart, so none is touched then.
    let committed = clear.find("isCommitted()").expect("clear must leave committed sessions alone (SessionInfo.isCommitted, API 29)");
    let dropped = clear.find("abandonSession(").expect("clear drops sessions");
    assert!(committed < dropped, "clear must ask isCommitted() before it drops a session:\n{clear}");
    assert!(clear.contains("SDK_INT < 29"), "before API 29 clear cannot tell a committed session and must leave all alone:\n{clear}");
}

/// THE SIGNED RELEASE MANIFEST LISTS THE APK (2026-11-28): an install without asking needs the APK's
/// hash in the release's signed manifest ([`vet`]), so the script that writes the manifest
/// (scripts/make-release-manifest.js) lists the APK beside the desktop binaries, and the recipe that
/// signs a release (`just sign-release`) downloads it to hash. Without both, no release could ever
/// install by itself: every one would fall back to asking.
///
/// Seen red 2026-11-28 against the script and recipe before the change: "scripts/make-release-manifest.js
/// does not list HumanityOS-android-arm64.apk".
#[test]
fn the_signed_release_manifest_lists_the_apk() {
    let root = std::path::Path::new(env!("HUMANITY_REPO_ROOT"));
    let script = std::fs::read_to_string(root.join("scripts/make-release-manifest.js")).expect("make-release-manifest.js");
    assert!(script.contains(&format!("'{APK_NAME}'")), "scripts/make-release-manifest.js does not list {APK_NAME}");
    let just = std::fs::read_to_string(root.join("Justfile")).expect("Justfile").replace("\r\n", "\n");
    let start = just.find("\nsign-release version").expect("the Justfile's sign-release recipe");
    // text-cut-ok: both ends are where `find` matched ASCII ("\n" and "\n\n"), so on character boundaries
    let recipe = &just[start..start + just[start + 1..].find("\n\n").map_or(just.len() - start, |e| e + 1)];
    assert!(recipe.contains(&format!("--pattern '{APK_NAME}'")), "`just sign-release` does not download {APK_NAME} to hash it:\n{recipe}");
    // The smaller update's parts (2026-11-28, data_sync.rs): the update APK and the data manifest, so
    // every file the phone fetches on its own is vouched for by the signed manifest; and the program
    // fingerprint. Seen red that day against the script and recipe before: "scripts/make-release-
    // manifest.js does not list HumanityOS-android-arm64-update.apk".
    let update = crate::updater::data_sync::UPDATE_APK_NAME;
    assert!(script.contains(&format!("'{update}'")), "scripts/make-release-manifest.js does not list {update}");
    assert!(script.contains("`data-manifest-v${version}.json`"), "scripts/make-release-manifest.js does not list the data manifest");
    assert!(script.contains("programFingerprint("), "scripts/make-release-manifest.js does not write the program fingerprint");
    assert!(recipe.contains(&format!("--pattern '{update}'")) && recipe.contains("--pattern 'data-manifest-{{version}}.json'"), "`just sign-release` does not download the update APK and the data manifest:\n{recipe}");
}

/// WHAT A RELEASE'S SIGNED MANIFEST SAYS ABOUT THE APK (2026-11-28, [`vet_with`], the desktop's own
/// verification reused): signed, listing this APK for this version, it names the APK's hash (the only
/// bytes UpdateInstall.java takes then, in either mode); signed but not listing it, the update can only
/// be installed by asking; a manifest that does not check out (another version, changed after
/// signing, a build without keys) is refused. The real signed pair of v0.1547.0 (tests/fixtures/release/,
/// signed by the project's keys, compiled into every build) lists the desktop binaries only.
///
/// Seen red 2026-11-28, first with check_release_with answering Ok(()) without verifying: "a release
/// whose signed manifest does not list the APK passed: Ok(())"; then, naming the hash, with the
/// signatures not verified: "the manifest of another version passed"; and in this form, with the
/// signatures not verified before reading what the manifest lists: "an unverified manifest was trusted
/// to say what it lists"; and against the vet_with that read the listing before the version (the batch
/// critic's third look): "another version's signed manifest, APK not listed, was read as this
/// release's: NotListed".
#[test]
fn what_a_releases_signed_manifest_says_about_the_apk() {
    use base64::Engine;
    use humanity_protocol::release_signature::{ManifestSignature, SigningPubkeys, HYBRID_ALG};
    let fixture = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("tests/fixtures/release/v0.1547.0");
    let manifest = std::fs::read(fixture.join("release-manifest.json")).expect("the manifest fixture");
    let signature = std::fs::read(fixture.join("release-manifest.json.sig.json")).expect("the signature fixture");
    assert_eq!(vet_bytes(&manifest, &signature, "v0.1547.0"), Vetted::NotListed, "the real v0.1547.0 manifest is signed and lists no APK");

    // Signed with test keys, as humanity-protocol's own tests sign.
    let apk_sha = sha256_hex(b"the phone app");
    let manifest = format!(r#"{{"version":"0.1580.0","artifacts":[{{"name":"{APK_NAME}","sha256":"{apk_sha}","size":13}}]}}"#).into_bytes();
    let ed = ed25519_dalek::SigningKey::from_bytes(&[7u8; 32]);
    let dil = humanity_protocol::pq_crypto::DilithiumKeypair::from_seed(&[9u8; 32]);
    let sign = |bytes: &[u8]| {
        let sig = ManifestSignature {
            alg: HYBRID_ALG.to_string(),
            ed25519: base64::engine::general_purpose::STANDARD.encode(ed25519_dalek::Signer::sign(&ed, bytes).to_bytes()),
            dilithium: base64::engine::general_purpose::STANDARD.encode(dil.sign(bytes)),
        };
        serde_json::to_vec(&sig).expect("the signature file")
    };
    let sig = sign(&manifest);
    let keys = SigningPubkeys { ed25519: hex::encode(ed.verifying_key().as_bytes()), dilithium: hex::encode(dil.public_key()) };
    assert_eq!(vet_with(&manifest, &sig, "v0.1580.0", &keys), Vetted::Signed(apk_sha.clone().into()), "a signed manifest listing this APK must name its hash");
    assert!(matches!(vet_with(&manifest, &sig, "v0.1581.0", &keys), Vetted::Refused(_)), "the manifest of another version passed");
    let mut tampered = manifest.clone();
    tampered[12] ^= 1;
    let got = vet_with(&tampered, &sig, "v0.1580.0", &keys);
    assert!(matches!(got, Vetted::Refused(_)), "a manifest changed after signing was taken for one that does not list the APK: {got:?}");
    assert!(matches!(vet_with(&manifest, &sig, "v0.1580.0", &SigningPubkeys::default()), Vetted::Refused(_)), "a build with no release keys passed a release");
    let desktop_only = br#"{"version":"0.1580.0","artifacts":[{"name":"HumanityOS-windows-x64.exe","sha256":"00","size":1}]}"#.to_vec();
    let desktop_sig = sign(&desktop_only);
    assert_eq!(vet_with(&desktop_only, &desktop_sig, "v0.1580.0", &keys), Vetted::NotListed, "a signed manifest without the APK must say so");
    // Another release's real signed pair copied onto a newer release says nothing about that release
    // (the batch critic's third look): refused, not "does not list the APK".
    let got = vet_with(&desktop_only, &desktop_sig, "v0.1581.0", &keys);
    assert!(matches!(got, Vetted::Refused(ref why) if why.contains("0.1580.0")), "another version's signed manifest, APK not listed, was read as this release's: {got:?}");
    // An unsigned manifest that does not list the APK is not "not listed": it is not the project's.
    assert!(matches!(vet_with(&desktop_only, &sig, "v0.1580.0", &keys), Vetted::Refused(_)), "an unverified manifest was trusted to say what it lists");
    assert_eq!(vet("v0.1580.0", None, None), Vetted::NoManifest, "a release without a manifest must say so");
}

/// A DOWNLOAD TOLD TO STOP CONTINUES WHERE IT STOPPED (2026-11-28, super::fetch; until then a stop
/// left nothing and the download began again from nothing): a download by itself that the phone moved
/// onto mobile data stops cleanly, saying so ([`Refusal::OnMobileData`]), keeps its `.part` and leaves
/// no file under the final name (only a checked file ever has that); the next download of the version
/// asks only for the rest, with a Range request, and the file it keeps is the APK served.
///
/// Seen red 2026-11-28 against download_apk before the change, which deleted the part on a stop: "the
/// stopped download kept no part to continue: []".
#[test]
fn a_download_told_to_stop_continues_where_it_stopped() {
    use crate::updater::test_server::{sample, serve as serve_ranges, Mode};
    let apk = sample(600_000);
    let right = format!("{}  {APK_NAME}\n", sha256_hex(&apk));
    let server = serve_ranges(vec![("/apk", apk.clone()), ("/right.sha256", right.into_bytes())], Mode::Ranges);
    let dir = humanity_core::test_temp::dir("phone_update_stopped");
    let (apk_url, sum_url) = (format!("{}/apk", server.base), format!("{}/right.sha256", server.base));
    // Stop once a third has arrived, as a phone moved onto mobile data would.
    let got = download_apk(&[apk_url.clone()], &sum_url, dir.path(), "v0.1580.0", apk.len() as u64, &mut |p| p < 0.33);
    assert!(matches!(got, Err(Refusal::OnMobileData)), "a download told to stop ran to the end: {got:?}");
    assert_eq!(left_in(dir.path()), vec!["HumanityOS-0.1580.0.apk.part".to_string()], "the stopped download kept no part to continue: {:?}", left_in(dir.path()));
    let held = std::fs::metadata(dir.path().join("HumanityOS-0.1580.0.apk.part")).expect("the part").len();
    let got = download_apk(&[apk_url.clone()], &sum_url, dir.path(), "v0.1580.0", apk.len() as u64, &mut |_| true).expect("the continued download matches its checksum");
    assert_eq!(server.ranges_for("/apk"), vec![None, Some(format!("bytes={held}-"))], "the second download did not ask only for the rest");
    assert_eq!(std::fs::read(&got).expect("the kept file"), apk, "the continued file is the APK served");
    assert_eq!(left_in(dir.path()), vec!["HumanityOS-0.1580.0.apk".to_string()], "only the checked file stays");
}

/// A CONTINUED DOWNLOAD THAT DOES NOT MATCH IS FETCHED WHOLE ONCE (2026-11-28): a part whose bytes are
/// not the start of this APK (another file's, or the release's APK replaced meanwhile) is continued,
/// found not to match the checksum, deleted, and the APK fetched whole once, which matches. A whole
/// download that does not match is refused at once (a_checksum_mismatch_refuses_and_leaves_nothing),
/// so a bad part costs one extra download and can never be installed.
///
/// Seen red 2026-11-28 with the second, whole fetch left out: "a continued download that did not
/// match was refused instead of fetched whole once: Err(Mismatch { ... })".
#[test]
fn a_continued_download_that_does_not_match_is_fetched_whole_once() {
    use crate::updater::test_server::{sample, serve as serve_ranges, Mode};
    let apk = sample(300_000);
    let right = format!("{}  {APK_NAME}\n", sha256_hex(&apk));
    let server = serve_ranges(vec![("/apk", apk.clone()), ("/right.sha256", right.into_bytes())], Mode::Ranges);
    let dir = humanity_core::test_temp::dir("phone_update_bad_part");
    std::fs::write(dir.path().join("HumanityOS-0.1580.0.apk.part"), vec![0x5au8; 120_000]).expect("plant a part of other bytes");
    let got = download_apk(&[format!("{}/apk", server.base)], &format!("{}/right.sha256", server.base), dir.path(), "v0.1580.0", apk.len() as u64, &mut |_| true);
    let path = got.unwrap_or_else(|e| panic!("a continued download that did not match was refused instead of fetched whole once: Err({e:?})"));
    assert_eq!(server.ranges_for("/apk"), vec![Some("bytes=120000-".to_string()), None], "the part was continued, then the APK fetched whole");
    assert_eq!(std::fs::read(path).expect("the kept file"), apk);
}

/// "Updated to" names the version a hand-off installed, once: the note left before the hand-off
/// names the version running (not an older one that did not install, not a newer one installed by
/// hand meanwhile).
#[test]
fn updated_to_names_only_the_version_the_hand_off_installed() {
    assert_eq!(updated_to("0.1580.0", "0.1580.0"), Some("0.1580.0".into()));
    assert_eq!(updated_to("v0.1580.0\r\n", "0.1580.0"), Some("0.1580.0".into()));
    assert_eq!(updated_to("0.1580.0", "0.1579.0"), None, "the hand-off did not install");
    assert_eq!(updated_to("0.1580.0", "0.1581.0"), None, "a newer version was installed by hand meanwhile");
    assert_eq!(updated_to("", "0.1580.0"), None);
}

/// A RELEASE'S MANIFEST OR SIGNATURE IS READ ONLY UP TO A MEBIBYTE (2026-11-28, the batch critic's
/// third look): both are a few kilobytes (protocol `MANIFEST_MAX_BYTES` 64 KiB, `SIGNATURE_MAX_BYTES`
/// 16 KiB), so an answer larger than 1 MiB is not a manifest and is refused rather than read whole
/// into memory, as the checksum file is capped (`SUM_MAX_BYTES`).
///
/// Seen red 2026-11-28 against the http_get_bytes with no cap: "a 2 MiB answer was read whole for a
/// manifest: 2097152 bytes".
#[test]
fn a_manifest_larger_than_a_mebibyte_is_not_read() {
    let base = serve(vec![("/big", vec![b'x'; 2 * 1024 * 1024]), ("/small", b"{}".to_vec())]);
    let got = crate::updater::http_get_bytes(&format!("{base}/big"));
    assert!(got.is_err(), "a 2 MiB answer was read whole for a manifest: {} bytes", got.as_ref().map(|b| b.len()).unwrap_or(0));
    assert_eq!(crate::updater::http_get_bytes(&format!("{base}/small")).expect("a small answer is read"), b"{}".to_vec());
}

/// THE WORDS FOR A RELEASE WITHOUT A SIGNED RECORD SAY WHAT PROTECTS IT (2026-11-28, the batch
/// critic's third look): only Android's same-key check, said plainly, not as routine; and Settings'
/// note promises nothing its next clause takes back.
///
/// Seen red 2026-11-28 against the words before: "app_update.offer_unverified does not say only
/// Android's same-key check protects it".
#[test]
fn the_unsigned_words_say_only_the_same_key_check_protects_it() {
    for key in ["app_update.offer_unverified", "app_update.fallback_unverified", "app_update.suspect_unsigned"] {
        let words = humanity_core::i18n::t_dyn(key);
        assert!(words.contains("same key") || words.contains("same-key"), "{key} does not say only Android's same-key check protects it: {words}");
    }
    let note = humanity_core::i18n::t("app_update.install_note");
    assert!(!note.contains("only ever handed the version the project signed"), "install_note promises what its next clause takes back: {note}");
}
