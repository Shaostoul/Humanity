//! The scrubber's proof (2026-12-03): one line per kind of secret, each asserted gone from the copy
//! that is sent, and the ordinary lines a helper needs asserted still there.
//!
//! RED FIRST (2026-12-03). Run against a `scrub` and `scrub_line` that returned their text
//! unchanged, 10 of the 13 tests then written failed; the 3 that passed are the ones that only
//! assert a line is KEPT (`what_a_helper_needs_is_kept`, `this_device_and_versions_are_not_addresses`,
//! `scrubbing_twice_changes_nothing_more`). Among the failures:
//!   server_tokens_are_gone: the scrubbed line still holds "s3cr3tTOKENvalue99"
//!   passphrases_are_gone_to_the_end_of_the_line: the scrubbed line still holds "correct"
//!   keys_are_cut_to_twelve_characters: the scrubbed line still holds "a1b2c3d4e5f60"
//!   recovery_phrase_words_are_gone: the scrubbed line still holds "ability able"
//!   random_looking_text_is_gone: the scrubbed line still holds "RWeJCrze8SNFZ4"
//!   the_persons_folder_name_is_gone: left "log file:  C:\\Users\\Mariana\\AppData..."
//!   every_line_of_a_log_is_scrubbed_and_the_lines_stay_lines: left "one 203.0.113.9\r\ntwo token=abc..."
//! and named_secrets_are_gone, ip_addresses_become_a_placeholder, device_addresses_are_gone.
//! Each failure's first line names the leak, so a regression says what got out.

use super::scrub::{scrub, scrub_line};

/// Every `secret` is gone from `line` once scrubbed.
fn gone(line: &str, secrets: &[&str]) -> String {
    let out = scrub_line(line);
    for s in secrets {
        assert!(!out.contains(s), "the scrubbed line still holds {s:?}:\n  in:  {line}\n  out: {out}");
    }
    out
}

#[test]
fn server_tokens_are_gone() {
    // attach_send.rs `upload_error_words`: ureq 2 wrote the whole address into its error words.
    let out = gone("GET http://h/api/upload?token=s3cr3tTOKENvalue99&share=1: refused", &["s3cr3tTOKENvalue99"]);
    assert!(out.contains("token=(hidden)&share=1"), "{out}");
    gone("media ticket=abcDEF123456 expired", &["abcDEF123456"]);
    gone(r#"sent {"type":"identify","upload_token":"tok_live_998877"}"#, &["tok_live_998877"]);
    gone("Authorization: Bearer eyJhbGciOi.payload.sig", &["eyJhbGciOi", "payload.sig"]);
    gone("header bearer abc123def456 refused", &["abc123def456"]);
    gone("Cookie: session=abc; theme=dark", &["session=abc", "theme=dark"]);
}

#[test]
fn named_secrets_are_gone() {
    gone("api_key=AKIA1234 region=us", &["AKIA1234"]);
    gone("config secret: hunter2, retry", &["hunter2"]);
    gone("private_key = 'k-in-quotes with spaces'", &["k-in-quotes", "with spaces"]);
    gone("turn credential=xyz987 user=1", &["xyz987"]);
    gone("derived seed=00ff00ff00ff00ff", &["00ff00ff"]);
}

#[test]
fn passphrases_are_gone_to_the_end_of_the_line() {
    // A passphrase may be several words: everything after the name goes.
    gone("unlock failed, passphrase: correct horse battery staple", &["correct", "horse", "battery", "staple"]);
    gone("password=opensesame", &["opensesame"]);
    gone("vault_passphrase = \"two words\" attempt=3", &["two words"]);
    gone("PIN: 4821", &["4821"]);
    gone(r#"{"pin":"9031","ok":false}"#, &["9031"]);
    // A word that only CONTAINS "pin" is not a PIN.
    assert_eq!(scrub_line("mapping: ship to plot"), "mapping: ship to plot");
    assert_eq!(scrub_line("ping: 42 ms"), "ping: 42 ms");
}

#[test]
fn recovery_phrase_words_are_gone() {
    let words = "abandon ability able about above absent absorb abstract absurd abuse access accident";
    let out = gone(&format!("restore typed: {words} end"), &["ability able", "absorb", "accident"]);
    assert!(out.starts_with("restore typed: (recovery words hidden)"), "{out}");
    // As a backup screen numbers them, and with commas.
    gone("1. zoo 2. zone 3. youth 4. young 5. yellow 6. year 7. wrong 8. write", &["zoo", "zone", "youth", "young", "yellow", "wrong"]);
    gone("words: legal, winner, thank, year, wave, sausage, worth, useful, legal", &["winner", "thank", "sausage", "useful"]);
    // A log is written in everyday words, and the list is 2,048 of them: seven in a row is a
    // line a helper needs, not a phrase (the shortest phrase is twelve).
    let plain = "call: voice audio output device open error";
    assert_eq!(scrub_line(plain), plain);
}

#[test]
fn keys_are_cut_to_twelve_characters() {
    let key = "a1b2c3d4e5f60718293a4b5c6d7e8f90a1b2c3d4e5f60718293a4b5c6d7e8f90";
    let out = gone(&format!("identified as {key} on relay"), &[&key[..13], &key[20..]]);
    assert!(out.contains("a1b2c3d4e5f6(hidden)"), "{out}");
    // Upper case, a 0x prefix, and a key glued to a word.
    gone("peer DEADBEEF00112233445566778899AABB joined", &["DEADBEEF00112", "8899AABB"]);
    gone("hash 0xdeadbeef00112233445566 ok", &["deadbeef00112", "445566"]);
    gone("dm:feedfacecafebeef0011223344556677", &["feedfacecafeb", "44556677"]);
    // Times and counts are numbers, not keys.
    assert_eq!(scrub_line("at 1733212345678 ms, 16777216 bytes"), "at 1733212345678 ms, 16777216 bytes");
}

#[test]
fn random_looking_text_is_gone() {
    // Base64 (a key, a signature, a file marker's key), base58 (a wallet address) and a UUID.
    gone("sig q83vEjRWeJCrze8SNFZ4kKvN7wEjRWeJq83vEjRWeJA= ok", &["RWeJCrze8SNFZ4", "wEjRWeJq83v"]);
    gone("k=Zm9vYmFyYmF6cXV4MTIzNDU2Nzg5MA", &["YmFyYmF6cXV4", "Nzg5MA"]);
    gone("wallet 7xKXtg2CW87d97TXJSDpbD5jBkheTqA83TZRuJosgAsU", &["CW87d97TXJSD", "TZRuJosgAsU"]);
    gone("session 3f9a1c2e-7b4d-4e8a-9c1f-2d6b8a0e5f37 opened", &["7b4d-4e8a", "2d6b8a0e5f37"]);
}

#[test]
fn what_a_helper_needs_is_kept() {
    for line in [
        "[2026-12-03T10:22:33.123Z INFO  humanity_engine::net::voice] call: microphone opened at 48000 Hz",
        "Loaded assets/models/furniture/Chair01.glb in 12.5 ms",
        "===== HumanityOS v0.1587.0 starting =====",
        "os: android arch: aarch64",
        "wgpu adapter: NVIDIA GeForce RTX 4070, backend Dx12, texture_2d_array_view_dimension_3",
        "data/ships/hulls/long_range_hauler_with_a_very_long_file_name_that_runs_on.ron: not used",
        "surface format DXGI_FORMAT_R8G8B8A8_UNORM_SRGB, target x86_64-pc-windows-msvc",
    ] {
        assert_eq!(scrub_line(line), line);
    }
}

#[test]
fn ip_addresses_become_a_placeholder() {
    let out = gone("ICE candidate 203.0.113.77:54021 typ srflx raddr 192.168.1.23", &["203.0.113.77", "192.168.1.23", "203.0", "168.1"]);
    assert_eq!(out, "ICE candidate (ip address):54021 typ srflx raddr (ip address)");
    gone("peer [2001:db8:85a3::8a2e:370:7334]:443 connected", &["2001:db8", "8a2e:370:7334"]);
    gone("link-local fe80::1c2d:3e4f:5a6b:7c8d%wlan0 up", &["fe80::1c2d", "5a6b:7c8d"]);
    gone("full 2001:0db8:0000:0000:0000:ff00:0042:8329 seen", &["0db8", "0042:8329"]);
    gone("mapped ::ffff:198.51.100.4 seen", &["198.51.100.4", "51.100"]);
}

#[test]
fn this_device_and_versions_are_not_addresses() {
    // The loopback address is every device's own and names nobody; a helper needs to see it.
    assert_eq!(scrub_line("relay bound 127.0.0.1:3210, [::1]:3210"), "relay bound 127.0.0.1:3210, [::1]:3210");
    assert_eq!(scrub_line("v0.1587.0 at 10:22:33.123"), "v0.1587.0 at 10:22:33.123");
    assert_eq!(scrub_line("std::io::Error in core::fmt::Write"), "std::io::Error in core::fmt::Write");
}

#[test]
fn device_addresses_are_gone() {
    gone("wifi 3c:5a:b4:1e:9f:02 up", &["3c:5a:b4", "1e:9f:02"]);
}

#[test]
fn the_persons_folder_name_is_gone() {
    assert_eq!(
        scrub_line(r"log file:  C:\Users\Mariana\AppData\Roaming\HumanityOS\logs\game.log"),
        r"log file:  C:\Users\(you)\AppData\Roaming\HumanityOS\logs\game.log"
    );
    gone(r#"path "C:\\Users\\Mariana\\x.ron" missing"#, &["Mariana"]);
    gone("opened /home/mariana/.local/share/HumanityOS/config.json", &["mariana"]);
    gone("opened /Users/mariana/Library/x", &["mariana"]);
    // A name of two words, and a path that ends at the name.
    gone(r"saves in C:\Users\Ana Maria\AppData\Roaming\HumanityOS\saves", &["Ana", "Maria"]);
    assert_eq!(scrub_line(r"home is C:\Users\Mariana and that is all"), r"home is C:\Users\(you) and that is all");
}

#[test]
fn every_line_of_a_log_is_scrubbed_and_the_lines_stay_lines() {
    let log = "one 203.0.113.9\r\ntwo token=abc\nthree ok\n";
    assert_eq!(scrub(log), "one (ip address)\ntwo token=(hidden)\nthree ok\n");
}

#[test]
fn scrubbing_twice_changes_nothing_more() {
    let line = "x token=abc secret=def 203.0.113.9 a1b2c3d4e5f60718293a4b5c6d7e8f90 passphrase: a b c";
    let once = scrub_line(line);
    assert_eq!(scrub_line(&once), once);
}
