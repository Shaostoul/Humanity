// Child of config.rs: the files a storage switch carries are every store's beside config.json.
//
// A STORAGE SWITCH CARRIES EVERY FILE OF THE PERSON'S BESIDE CONFIG.JSON (the seam review,
// 2026-12-09, BUG-480). `humanity_core::storage::migrate_to_portable` and `migrate_to_per_user`
// copied config.json and five folders; since 2026-12-01 (BUG-445) the identity lives in
// identity.json beside config.json, and a switch left it, its kept copies, the key file and every
// store beside config.json in the old folder: the app started with no identity. The switch now
// carries `storage::PERSON_FILES`, `PERSON_FILE_PREFIXES` and `PERSON_DIRS` (the core's
// `a_switch_carries_the_identity_and_every_file_of_the_persons_beside_config` holds the copy).
// These tests hold that list to the stores' own code, so a store added or renamed beside
// config.json without the list fails here instead of being left behind by the next switch.
//
// Seen red 2026-12-09 by taking "keybinds.toml" out of PERSON_FILES: "src/config/keybinds_file.rs
// keeps keybinds.toml beside config.json, and a storage switch does not carry it
// (humanity_core::storage::PERSON_FILES)".

use humanity_core::storage::{PERSON_DIRS, PERSON_FILES, PERSON_FILE_PREFIXES};

/// What kind of name a store keeps beside config.json.
#[derive(Clone, Copy)]
enum Kept {
    File,
    Prefix,
    Dir,
}

/// Every store that keeps a file or folder of its own beside config.json: its source file, the
/// words in it that name what it keeps, that name, and which kind.
const STORES: &[(&str, &str, &str, Kept)] = &[
    ("src/config/identity_file.rs", "pub const FILE: &str = \"identity.json\";", "identity.json", Kept::File),
    ("src/config/identity_file.rs", "KEPT_PREFIX: &str = \"identity.kept-\";", "identity.kept-", Kept::Prefix),
    ("src/config/identity_kept.rs", "KEPT_FILE: &str = \"config.identity-kept.json\";", "config.identity-kept.json", Kept::File),
    ("src/config/keybinds_file.rs", "pub const FILE: &str = \"keybinds.toml\";", "keybinds.toml", Kept::File),
    ("src/config/keybinds_file.rs", "KEPT_PREFIX: &str = \"keybinds.kept-\";", "keybinds.kept-", Kept::Prefix),
    ("src/net/protected_store.rs", "FILE_NAME: &str = \"protected_setup.json\";", "protected_setup.json", Kept::File),
    ("src/gui/pages/files/from_here.rs", "FILE_NAME: &str = \"media_from_here.json\";", "media_from_here.json", Kept::File),
    ("src/gui/widgets/file_picker_memory.rs", "FILE_NAME: &str = \"file_picker.json\";", "file_picker.json", Kept::File),
    ("src/gui/pages/crash.rs", "KEPT: &str = \"crash-report.json\";", "crash-report.json", Kept::File),
    ("src/gui/private_profile.rs", "config_path().with_file_name(\"profile\")", "profile", Kept::Dir),
    ("src/gui/orgs_store.rs", "config_path().with_file_name(\"orgs\")", "orgs", Kept::Dir),
    ("src/gui/mine_tasks.rs", "config_path().with_file_name(\"tasks\")", "tasks", Kept::Dir),
    ("src/gui/stuff_store.rs", "config_path().with_file_name(\"stuff\")", "stuff", Kept::Dir),
    ("src/gui/earnings_store.rs", "config_path().with_file_name(\"earnings\")", "earnings", Kept::Dir),
    ("src/gui/calendar_mine.rs", "config_path().with_file_name(\"calendar\")", "calendar", Kept::Dir),
    ("src/gui/notes_store.rs", "config_path().with_file_name(\"notes\")", "notes", Kept::Dir),
    ("src/gui/server_books.rs", "config_path().with_file_name(\"books\")", "books", Kept::Dir),
    ("src/engine/synced_folders.rs", "config_path().with_file_name(\"synced\")", "synced", Kept::Dir),
    ("src/gui/pages/host_node.rs", "dir.join(\"relay\").join(\"relay.db\")", "relay", Kept::Dir),
    ("src/gui/pages/music/mod.rs", ".join(\"music\").join(\"favourites.json\")", "music", Kept::Dir),
];

/// Source files that use `AppConfig::config_path()` and keep no file of their own beside it.
const KEEPS_NOTHING_OF_ITS_OWN: &[(&str, &str)] = &[
    ("src/base/mod.rs", "names the base service's pipe after that folder; the pipe is no file there (on Linux and macOS the socket is in the account's private runtime folder)"),
    ("src/config.rs", "config.json itself, and the path handed to identity_kept and protected_store"),
    ("src/engine/base_line.rs", "the game finds its base service's pipe from that folder (rung 1 piece 1a); the pipe is no file there"),
    ("src/gui/pages/settings.rs", "shows the path"),
    ("src/gui/pages/settings/storage_switch.rs", "hands its folder to the storage switch, the folder the person's files are copied from"),
    ("src/gui/widgets/identity_restore.rs", "reads identity_file's kept copies in that folder"),
    ("src/media/ffmpeg.rs", "deletes a folder an older version kept there"),
    ("src/net/local_pipe.rs", "says in a comment which folder the pipe's address follows; it keeps nothing"),
];

fn repo(rel: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join(rel)
}

#[test]
fn every_store_beside_config_json_is_carried_by_a_storage_switch() {
    for (file, words, name, kind) in STORES {
        let text = std::fs::read_to_string(repo(file)).unwrap_or_else(|e| panic!("{file}: {e}"));
        assert!(text.contains(words), "{file} no longer says {words}: the store moved or was renamed; update this table and storage::PERSON_FILES together");
        let carried = match kind {
            Kept::File => PERSON_FILES.contains(name),
            Kept::Prefix => PERSON_FILE_PREFIXES.contains(name),
            Kept::Dir => PERSON_DIRS.contains(name),
        };
        assert!(carried, "{file} keeps {name} beside config.json, and a storage switch does not carry it (humanity_core::storage::PERSON_FILES)");
    }
}

#[test]
fn every_source_file_using_config_path_is_in_the_table() {
    fn walk(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|x| x == "rs") && !p.to_string_lossy().ends_with("_tests.rs") {
                out.push(p);
            }
        }
    }
    let root = repo("");
    let mut files = Vec::new();
    walk(&repo("src"), &mut files);
    let mut unknown = Vec::new();
    for p in files {
        let text = std::fs::read_to_string(&p).unwrap_or_default();
        if !(text.contains("AppConfig::config_path()") || text.contains("Self::config_path()")) {
            continue;
        }
        let rel = p.strip_prefix(&root).unwrap_or(&p).to_string_lossy().replace('\\', "/");
        let known = STORES.iter().any(|(f, ..)| *f == rel) || KEEPS_NOTHING_OF_ITS_OWN.iter().any(|(f, _)| *f == rel);
        if !known {
            unknown.push(rel);
        }
    }
    assert!(
        unknown.is_empty(),
        "these files find a path from AppConfig::config_path() and are in neither table of src/config/person_files_tests.rs: {unknown:?}. A store beside config.json goes in STORES and in humanity_core::storage::PERSON_FILES (or PERSON_DIRS), so a storage switch carries it (BUG-480)"
    );
}
