// Child of gui/sealed_file.rs (#[path]): the encrypted file a store keeps on this device. Every test
// works in a folder of its own under the temp directory, never the person's data folder.

use super::*;

#[derive(serde::Serialize, serde::Deserialize, PartialEq, Debug)]
struct Rec {
    v: u32,
    words: String,
}

/// A fresh folder of its own under the temp directory.
fn scratch(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("hum-sealed-{tag}-{nanos}"));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A record written opens again under the same seed, and its bytes hold none of its words.
#[test]
fn a_record_written_opens_again_and_its_words_are_not_in_the_file() {
    let dir = scratch("roundtrip");
    let path = path_in(&dir, "test-store", "abc123", "rec");
    let key = key("hum/test-store/v1", &[7u8; 32]);
    let rec = Rec { v: 1, words: "garage shelf three".into() };
    write(&path, &key, &serde_json::to_vec(&rec).unwrap()).unwrap();
    let raw = std::fs::read(&path).unwrap();
    assert!(!String::from_utf8_lossy(&raw).contains("garage"), "the file holds no words in plain sight");
    let back = read_json::<Rec>(&path, &key, |r| r.v == 1, "test").unwrap();
    assert_eq!(back, Some(rec));
    let _ = std::fs::remove_dir_all(&dir);
}

/// No file is an ordinary empty start.
#[test]
fn no_file_is_an_empty_start() {
    let dir = scratch("none");
    let path = path_in(&dir, "test-store", "abc123", "rec");
    let key = key("hum/test-store/v1", &[7u8; 32]);
    assert_eq!(read_json::<Rec>(&path, &key, |_| true, "test"), Ok(None));
    let _ = std::fs::remove_dir_all(&dir);
}

/// A file sealed under another seed is set aside, kept byte for byte, never written over.
#[test]
fn a_file_another_seed_sealed_is_set_aside_whole() {
    let dir = scratch("aside");
    let path = path_in(&dir, "test-store", "abc123", "rec");
    let theirs = key("hum/test-store/v1", &[1u8; 32]);
    write(&path, &theirs, b"{\"v\":1,\"words\":\"theirs\"}").unwrap();
    let before = std::fs::read(&path).unwrap();
    let mine = key("hum/test-store/v1", &[2u8; 32]);
    match read_json::<Rec>(&path, &mine, |_| true, "test") {
        Err(Problem::KeptAside(aside)) => {
            assert!(!path.exists(), "the file is no longer where a save would write");
            assert_eq!(std::fs::read(&aside).unwrap(), before, "kept as it was");
        }
        other => panic!("expected the file set aside, got {other:?}"),
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// A file that opens but fails the store's own check (another version) is set aside too.
#[test]
fn a_record_that_fails_the_check_is_set_aside() {
    let dir = scratch("check");
    let path = path_in(&dir, "test-store", "abc123", "rec");
    let key = key("hum/test-store/v1", &[7u8; 32]);
    write(&path, &key, b"{\"v\":9,\"words\":\"later\"}").unwrap();
    assert!(matches!(read_json::<Rec>(&path, &key, |r| r.v == 1, "test"), Err(Problem::KeptAside(_))));
    let _ = std::fs::remove_dir_all(&dir);
}

/// Two identities get two files, and the name names neither.
#[test]
fn each_identity_has_its_own_file_and_the_name_holds_no_key() {
    let dir = Path::new("x");
    let a = path_in(dir, "test-store", "aaaa", "rec");
    let b = path_in(dir, "test-store", "bbbb", "rec");
    assert_ne!(a, b);
    let name = a.file_name().unwrap().to_string_lossy().into_owned();
    assert!(!name.contains("aaaa"));
    assert_eq!(name.len(), 24 + ".rec".len());
}
