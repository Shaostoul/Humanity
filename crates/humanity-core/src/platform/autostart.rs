//! Opening HumanityOS when the person signs in to their computer (2026-12-09). The operator asked
//! for a laptop that opens straight to HumanityOS once it is switched on, on the page chosen under
//! Settings > Account > Boot page: "When I first open the laptop after powering it on I want to
//! open to the chat page or whatever is configured." This is the switch for that: the first rung
//! of HumanityOS as the thing a computer opens to (docs/ai/linux-dev-box.md, "The computer opens to
//! HumanityOS").
//!
//! The truth is the computer's own start-up list, never a setting of ours. The switch reads the
//! entry each time Settings draws it, so an entry the person removed or disabled with the
//! computer's own tools reads as off, and there is no copy of the answer to go stale. One entry per
//! platform, each in the place that platform's own tools show it:
//!
//! - Linux and the other free desktops: `~/.config/autostart/humanityos.desktop`, the XDG Autostart
//!   specification that Cinnamon (Linux Mint), GNOME, KDE, XFCE and MATE all read
//!   (`$XDG_CONFIG_HOME` moves `~/.config` when it is set). Mint's Startup Applications lists it,
//!   and switching it off there writes `X-GNOME-Autostart-enabled=false` into the file, which reads
//!   as off here.
//! - Windows: the value `HumanityOS` under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`,
//!   the list Task Manager's Startup tab shows. Disabling it in Task Manager writes a mark under
//!   `...\Explorer\StartupApproved\Run`, which reads as off here, and turning it on here clears that
//!   mark. These two values are the only registry WRITES HumanityOS makes: `registry` stays
//!   read-only, and the writes live in this file.
//! - macOS: `~/Library/LaunchAgents/us.united-humanity.humanityos.plist`, with RunAtLoad.
//!
//! The entry starts the program file that turned it on (`std::env::current_exe`) with the words the
//! person's choice needs (base service piece 1e, step 3, 2026-12-15; Settings > Account, "When I sign
//! in to this computer"): none, a plain launch, which opens HumanityOS on the Boot page (the base
//! service and the game), or `--background`, the base service alone beside the clock. Each word is
//! one plain word (no space, quote or line break), which every format below carries the same way, so
//! reading the entry back says which choice it holds ([`Entry`]). A launch at sign-in is the person's own:
//! Windows starts its Run list from explorer.exe, which `engine::launch_focus` reads as a human
//! launch, and elsewhere a launch without HUMANITY_NO_FOCUS opens in the foreground already.
//!
//! The text formats (the desktop entry, the launch agent, the Run value) are public submodules
//! compiled on every platform, so their tests run on every machine and in CI.

use std::path::{Path, PathBuf};

/// The file name of the Linux entry and the label of the macOS one.
pub const DESKTOP_FILE: &str = "humanityos.desktop";
pub const LAUNCH_AGENT_LABEL: &str = "us.united-humanity.humanityos";
/// The name of the Windows Run value.
pub const RUN_VALUE: &str = "HumanityOS";

/// Can this device start HumanityOS at sign-in? A phone starts apps its own way.
pub fn supported() -> bool {
    imp::SUPPORTED
}

/// Where the entry is kept, written so a person can find it with their computer's own tools.
pub fn location() -> Option<String> {
    imp::location()
}

/// What the start-up entry starts: the program file and the words after it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub program: PathBuf,
    pub args: Vec<String>,
}

/// Is HumanityOS set to open at sign-in (an entry exists and the computer has not disabled it)?
pub fn is_on() -> bool {
    imp::launches().is_some()
}

/// What the entry starts, when it is on. Its program may be another copy than the one running.
pub fn launches() -> Option<Entry> {
    imp::launches()
}

/// Turn it on, starting `exe` with `args` (plain words). Replaces an entry that started another copy
/// or other words.
pub fn turn_on(exe: &Path, args: &[&str]) -> Result<(), String> {
    for a in args {
        word_text(a)?;
    }
    imp::turn_on(exe, args)
}

/// Turn it off. Being off already is not an error.
pub fn turn_off() -> Result<(), String> {
    imp::turn_off()
}

// The three helpers below serve the platforms that keep the entry in a file (Linux, macOS) and the
// tests; Windows keeps it in the registry and a phone has none, so there they go unused.

/// Write `text` to `file` whole or not at all: a temporary file beside it, then a rename over it,
/// so a crash halfway never leaves a cut-off entry the desktop would try to read.
#[allow(dead_code)]
fn write_whole(file: &Path, text: &str) -> Result<(), String> {
    let dir = file.parent().ok_or_else(|| format!("{} has no folder", file.display()))?;
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let tmp = file.with_extension("tmp");
    std::fs::write(&tmp, text).map_err(|e| format!("{}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, file).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        format!("{}: {e}", file.display())
    })
}

/// Remove `file`; a file that is not there is already off.
#[allow(dead_code)]
fn remove_if_there(file: &Path) -> Result<(), String> {
    match std::fs::remove_file(file) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("{}: {e}", file.display())),
    }
}

/// A word after the program, refused unless it is one plain word, which every format carries alike:
/// no space, quote or backslash (each format escapes those its own way), and no leading `%` (a
/// desktop entry's field code).
fn word_text(arg: &str) -> Result<&str, String> {
    if arg.is_empty() || arg.contains(|c: char| c.is_whitespace() || matches!(c, '"' | '\'' | '\\')) || arg.starts_with('%') {
        return Err(format!("{arg:?} is not one plain word"));
    }
    Ok(arg)
}

/// The program as text, refused when the formats below cannot carry it (not UTF-8, or a line break).
#[allow(dead_code)]
fn program_text(exe: &Path) -> Result<&str, String> {
    let s = exe.to_str().ok_or_else(|| format!("{} is not a UTF-8 path", exe.display()))?;
    if s.contains(['\n', '\r']) {
        return Err(format!("{s:?} holds a line break"));
    }
    Ok(s)
}

/// The XDG desktop entry (freedesktop.org Desktop Entry Specification 1.5, "The Exec key").
pub mod xdg {
    use std::ffi::OsString;
    use std::path::{Path, PathBuf};

    /// `$XDG_CONFIG_HOME/autostart`, or `$HOME/.config/autostart` when it is unset or empty (the
    /// XDG Base Directory specification's default); `None` with neither.
    pub fn autostart_dir(xdg_config_home: Option<OsString>, home: Option<OsString>) -> Option<PathBuf> {
        let config = match xdg_config_home.filter(|v| !v.is_empty()) {
            Some(dir) => PathBuf::from(dir),
            None => PathBuf::from(home.filter(|v| !v.is_empty())?).join(".config"),
        };
        Some(config.join("autostart"))
    }

    /// The Exec value for `program`, quoted whole. Two escape layers apply, in this order when
    /// read: the string value's own (`\\` is one backslash), then the Exec quoting (inside double
    /// quotes, `"`, `` ` ``, `$` and `\` take a backslash). So a literal backslash is written as
    /// four and a dollar sign as `\\$`, as the specification itself spells out. A `%` is written
    /// `%%`, since a lone one starts a field code.
    pub fn exec_value(program: &str) -> String {
        let mut out = String::with_capacity(program.len() + 2);
        out.push('"');
        for c in program.chars() {
            match c {
                '"' | '`' | '$' => {
                    out.push_str("\\\\");
                    out.push(c);
                }
                '\\' => out.push_str("\\\\\\\\"),
                '%' => out.push_str("%%"),
                _ => out.push(c),
            }
        }
        out.push('"');
        out
    }

    /// The Exec value for `program` and the plain words after it, each quoted the same way.
    pub fn exec_line(program: &str, args: &[&str]) -> String {
        let mut out = exec_value(program);
        for a in args {
            out.push(' ');
            out.push_str(&exec_value(a));
        }
        out
    }

    /// The words an Exec value holds, the program first: [`exec_line`] read back, and an entry
    /// written by hand (unquoted words; its field codes, such as `%U`, left out). `None` for an
    /// empty or broken value.
    pub fn exec_words(value: &str) -> Option<Vec<String>> {
        // Layer 1: the string value's escapes.
        let mut s = String::with_capacity(value.len());
        let mut chars = value.chars();
        while let Some(c) = chars.next() {
            if c != '\\' {
                s.push(c);
                continue;
            }
            match chars.next()? {
                's' => s.push(' '),
                'n' => s.push('\n'),
                't' => s.push('\t'),
                'r' => s.push('\r'),
                '\\' => s.push('\\'),
                // Any other pair (`\"`, `\$`) is the quoting layer's: kept for it.
                other => {
                    s.push('\\');
                    s.push(other);
                }
            }
        }
        // Layer 2: the quoting, word by word, then the field codes: `%%` is one `%`, and a word that
        // is only a field code (`%U`, `%f`) is the desktop's to fill, not a word of ours.
        let mut words = Vec::new();
        let mut it = s.chars().peekable();
        loop {
            while it.peek().is_some_and(|c| c.is_whitespace()) {
                it.next();
            }
            let Some(&first) = it.peek() else { break };
            let mut word = String::new();
            if first == '"' {
                it.next();
                loop {
                    match it.next()? {
                        '"' => break,
                        '\\' => word.push(it.next()?),
                        c => word.push(c),
                    }
                }
            } else {
                while let Some(&c) = it.peek() {
                    if c.is_whitespace() {
                        break;
                    }
                    word.push(c);
                    it.next();
                }
                if word.len() == 2 && word.starts_with('%') && word != "%%" {
                    continue;
                }
            }
            words.push(word.replace("%%", "%"));
        }
        (words.first().is_some_and(|p| !p.is_empty())).then_some(words)
    }

    /// The whole entry: what the desktop runs, with `name` and `comment` for its own list
    /// (Mint's Startup Applications shows both).
    pub fn entry(program: &str, args: &[&str], name: &str, comment: &str) -> String {
        let one_line = |s: &str| s.replace(['\n', '\r'], " ");
        format!(
            "[Desktop Entry]\nType=Application\nName={}\nComment={}\nExec={}\nTerminal=false\nX-GNOME-Autostart-enabled=true\n",
            one_line(name),
            one_line(comment),
            exec_line(program, args)
        )
    }

    /// What an entry starts, or `None` when it starts nothing or is switched off (`Hidden=true`,
    /// which the specification gives for "deleted", or `X-GNOME-Autostart-enabled=false`, which
    /// Cinnamon's and GNOME's start-up lists write).
    pub fn parse(text: &str) -> Option<super::Entry> {
        let mut exec = None;
        for line in text.lines() {
            let line = line.trim();
            let Some((key, value)) = line.split_once('=') else { continue };
            match (key.trim(), value.trim()) {
                ("Hidden", v) if v.eq_ignore_ascii_case("true") => return None,
                ("X-GNOME-Autostart-enabled", v) if v.eq_ignore_ascii_case("false") => return None,
                ("Exec", v) => exec = Some(v.to_string()),
                _ => {}
            }
        }
        let mut words = exec_words(&exec?)?.into_iter();
        Some(super::Entry { program: PathBuf::from(words.next()?), args: words.collect() })
    }

    /// Read the entry at `file`: what it starts, when it is there and on.
    pub fn read(file: &Path) -> Option<super::Entry> {
        parse(&std::fs::read_to_string(file).ok()?)
    }
}

/// The macOS launch agent (launchd.plist(5): Label, ProgramArguments, RunAtLoad).
pub mod launch_agent {
    /// `s` escaped for XML text.
    fn escape(s: &str) -> String {
        s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&apos;")
    }

    fn unescape(s: &str) -> String {
        s.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&amp;", "&")
    }

    /// The whole property list for `program` and the words after it.
    pub fn plist(program: &str, args: &[&str]) -> String {
        let strings: String = std::iter::once(program).chain(args.iter().copied()).map(|s| format!("\t\t<string>{}</string>\n", escape(s))).collect();
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
             <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
             <plist version=\"1.0\">\n<dict>\n\
             \t<key>Label</key>\n\t<string>{}</string>\n\
             \t<key>ProgramArguments</key>\n\t<array>\n{}\t</array>\n\
             \t<key>RunAtLoad</key>\n\t<true/>\n\
             </dict>\n</plist>\n",
            super::LAUNCH_AGENT_LABEL,
            strings
        )
    }

    /// What a property list starts: the strings of the array after ProgramArguments, the program
    /// first.
    pub fn parse(text: &str) -> Option<super::Entry> {
        let after = &text[text.find("<key>ProgramArguments</key>")?..];
        let array = &after[after.find("<array>")?..];
        let array = &array[..array.find("</array>")?];
        let mut words = Vec::new();
        let mut rest = array;
        while let Some(at) = rest.find("<string>") {
            let start = at + "<string>".len();
            let end = start + rest[start..].find("</string>")?;
            words.push(unescape(rest[start..end].trim()));
            rest = &rest[end..];
        }
        let mut words = words.into_iter();
        let program = words.next().filter(|p| !p.is_empty())?;
        Some(super::Entry { program: program.into(), args: words.collect() })
    }
}

/// The Windows Run value: the program's path in double quotes (a Windows path cannot hold one), then
/// the plain words after it.
pub mod run_key {
    pub fn value(program: &str, args: &[&str]) -> Result<String, String> {
        if program.contains('"') {
            return Err(format!("{program:?} holds a double quote"));
        }
        let mut out = format!("\"{program}\"");
        for a in args {
            out.push(' ');
            out.push_str(a);
        }
        Ok(out)
    }

    /// What a Run value starts: the quoted path, or an unquoted value up to its first space after
    /// `.exe` (a value written by another tool), then the words after it.
    pub fn parse(value: &str) -> Option<super::Entry> {
        let v = value.trim();
        let (program, rest) = if let Some(after) = v.strip_prefix('"') {
            let end = after.find('"')?;
            (after[..end].to_string(), &after[end + 1..])
        } else {
            let lower = v.to_ascii_lowercase();
            let end = match lower.find(".exe") {
                Some(i) => i + 4,
                None => v.find(char::is_whitespace).unwrap_or(v.len()),
            };
            (v[..end].to_string(), &v[end..])
        };
        if program.is_empty() {
            return None;
        }
        Some(super::Entry { program: program.into(), args: rest.split_whitespace().map(str::to_string).collect() })
    }

    /// Task Manager's StartupApproved mark: its first byte is even while the entry may run and odd
    /// once the person disabled it (0x02 enabled, 0x03 disabled, the values Windows writes).
    pub fn approved(mark: Option<&[u8]>) -> bool {
        mark.and_then(|m| m.first()).map_or(true, |b| b & 1 == 0)
    }
}

// ── Linux and the other free desktops ──
#[cfg(any(target_os = "linux", target_os = "freebsd", target_os = "openbsd", target_os = "netbsd", target_os = "dragonfly"))]
mod imp {
    use std::path::{Path, PathBuf};

    pub const SUPPORTED: bool = true;

    fn file() -> Option<PathBuf> {
        super::xdg::autostart_dir(std::env::var_os("XDG_CONFIG_HOME"), std::env::var_os("HOME")).map(|d| d.join(super::DESKTOP_FILE))
    }

    pub fn location() -> Option<String> {
        file().map(|f| f.display().to_string())
    }

    pub fn launches() -> Option<super::Entry> {
        super::xdg::read(&file()?)
    }

    pub fn turn_on(exe: &Path, args: &[&str]) -> Result<(), String> {
        let file = file().ok_or("neither XDG_CONFIG_HOME nor HOME is set")?;
        let program = super::program_text(exe)?;
        let text = super::xdg::entry(program, args, "HumanityOS", crate::i18n::t("settings.start_at_sign_in_entry_comment"));
        super::write_whole(&file, &text)
    }

    pub fn turn_off() -> Result<(), String> {
        match file() {
            Some(f) => super::remove_if_there(&f),
            None => Ok(()),
        }
    }
}

// ── macOS ──
#[cfg(target_os = "macos")]
mod imp {
    use std::path::{Path, PathBuf};

    pub const SUPPORTED: bool = true;

    fn file() -> Option<PathBuf> {
        let home = std::env::var_os("HOME").filter(|h| !h.is_empty())?;
        Some(PathBuf::from(home).join("Library").join("LaunchAgents").join(format!("{}.plist", super::LAUNCH_AGENT_LABEL)))
    }

    pub fn location() -> Option<String> {
        file().map(|f| f.display().to_string())
    }

    pub fn launches() -> Option<super::Entry> {
        super::launch_agent::parse(&std::fs::read_to_string(file()?).ok()?)
    }

    pub fn turn_on(exe: &Path, args: &[&str]) -> Result<(), String> {
        let file = file().ok_or("HOME is not set")?;
        super::write_whole(&file, &super::launch_agent::plist(super::program_text(exe)?, args))
    }

    pub fn turn_off() -> Result<(), String> {
        match file() {
            Some(f) => super::remove_if_there(&f),
            None => Ok(()),
        }
    }
}

// ── Windows ──
#[cfg(windows)]
mod imp {
    use crate::platform::registry::{self, Root};
    use std::path::Path;
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, WIN32_ERROR};
    use windows::Win32::System::Registry::{RegDeleteKeyValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ};

    pub const SUPPORTED: bool = true;

    /// The per-user start-up list.
    pub const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    /// Where Task Manager marks a Run entry enabled or disabled.
    pub const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn failed(what: &str, r: WIN32_ERROR) -> String {
        format!("{what}: {}", windows::core::Error::from_hresult(r.to_hresult()).message())
    }

    /// Set the text value `name` under `HKCU\<subkey>`, creating the key when it is missing.
    pub fn set_value(subkey: &str, name: &str, data: &str) -> Result<(), String> {
        let (k, n, d) = (wide(subkey), wide(name), wide(data));
        // SAFETY: every pointer is NUL-ended UTF-16 that outlives the call; the size is in bytes,
        // the closing NUL included, as REG_SZ asks.
        let r = unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, PCWSTR(k.as_ptr()), PCWSTR(n.as_ptr()), REG_SZ.0, Some(d.as_ptr() as *const _), (d.len() * 2) as u32) };
        if r == ERROR_SUCCESS { Ok(()) } else { Err(failed(&format!(r"HKEY_CURRENT_USER\{subkey}\{name}"), r)) }
    }

    /// Delete the value `name` under `HKCU\<subkey>`; one that is not there is already gone.
    pub fn delete_value(subkey: &str, name: &str) -> Result<(), String> {
        let (k, n) = (wide(subkey), wide(name));
        // SAFETY: both pointers are NUL-ended UTF-16 that outlive the call.
        let r = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, PCWSTR(k.as_ptr()), PCWSTR(n.as_ptr())) };
        if r == ERROR_SUCCESS || r == ERROR_FILE_NOT_FOUND { Ok(()) } else { Err(failed(&format!(r"HKEY_CURRENT_USER\{subkey}\{name}"), r)) }
    }

    pub fn location() -> Option<String> {
        Some(format!(r"HKEY_CURRENT_USER\{RUN} ({})", super::RUN_VALUE))
    }

    pub fn launches() -> Option<super::Entry> {
        let value = registry::open(Root::CurrentUser, RUN)?.string(super::RUN_VALUE)?;
        let mark = registry::open(Root::CurrentUser, APPROVED).and_then(|k| k.bytes(super::RUN_VALUE));
        if !super::run_key::approved(mark.as_deref()) {
            return None;
        }
        super::run_key::parse(&value)
    }

    pub fn turn_on(exe: &Path, args: &[&str]) -> Result<(), String> {
        let value = super::run_key::value(super::program_text(exe)?, args)?;
        set_value(RUN, super::RUN_VALUE, &value)?;
        // A "disabled" mark from Task Manager would keep the new entry from running.
        delete_value(APPROVED, super::RUN_VALUE)
    }

    pub fn turn_off() -> Result<(), String> {
        delete_value(RUN, super::RUN_VALUE)?;
        delete_value(APPROVED, super::RUN_VALUE)
    }
}

// ── Everything else (a phone, the browser build) ──
#[cfg(not(any(windows, target_os = "macos", target_os = "linux", target_os = "freebsd", target_os = "openbsd", target_os = "netbsd", target_os = "dragonfly")))]
mod imp {
    use std::path::Path;

    pub const SUPPORTED: bool = false;

    pub fn location() -> Option<String> {
        None
    }

    pub fn launches() -> Option<super::Entry> {
        None
    }

    pub fn turn_on(_exe: &Path, _args: &[&str]) -> Result<(), String> {
        Err("this device starts apps its own way".into())
    }

    pub fn turn_off() -> Result<(), String> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh scratch folder of this test's own; never the person's real start-up folder.
    fn scratch(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("hos-autostart-{tag}-{}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn the_autostart_folder_follows_the_xdg_rules() {
        assert_eq!(xdg::autostart_dir(Some("/cfg".into()), Some("/home/a".into())), Some(PathBuf::from("/cfg").join("autostart")));
        assert_eq!(xdg::autostart_dir(Some("".into()), Some("/home/a".into())), Some(PathBuf::from("/home/a").join(".config").join("autostart")));
        assert_eq!(xdg::autostart_dir(None, Some("/home/a".into())), Some(PathBuf::from("/home/a").join(".config").join("autostart")));
        assert_eq!(xdg::autostart_dir(None, None), None);
    }

    #[test]
    fn a_plain_path_is_quoted_whole() {
        assert_eq!(xdg::exec_value("/home/a/Humanity/HumanityOS"), "\"/home/a/Humanity/HumanityOS\"");
    }

    #[test]
    fn the_reserved_characters_take_both_escape_layers() {
        // The specification's own examples: a literal backslash is four, a dollar sign is \\$.
        assert_eq!(xdg::exec_value(r"/a\b"), "\"/a\\\\\\\\b\"");
        assert_eq!(xdg::exec_value("/a$b"), "\"/a\\\\$b\"");
        assert_eq!(xdg::exec_value("/a\"b"), "\"/a\\\\\"b\"");
        assert_eq!(xdg::exec_value("/a`b"), "\"/a\\\\`b\"");
        assert_eq!(xdg::exec_value("/100%/x"), "\"/100%%/x\"");
    }

    /// An entry for `program` and `args`, as the readers give it back.
    fn entry(program: &str, args: &[&str]) -> Entry {
        Entry { program: PathBuf::from(program), args: args.iter().map(|a| a.to_string()).collect() }
    }

    #[test]
    fn every_awkward_path_reads_back_as_written() {
        for p in ["/home/a/Humanity/HumanityOS", "/home/a b/My Apps/HumanityOS", r"/odd\path", "/cost$5/x", "/say\"hi\"/x", "/tick`/x", "/100%/x", "/all \\ $ \" ` % of them"] {
            assert_eq!(xdg::exec_words(&xdg::exec_value(p)), Some(vec![p.to_string()]), "{p}");
            assert_eq!(xdg::exec_words(&xdg::exec_line(p, &["--background"])), Some(vec![p.to_string(), "--background".to_string()]), "{p} --background");
        }
    }

    #[test]
    fn a_hand_written_unquoted_exec_reads_its_words_without_field_codes() {
        assert_eq!(xdg::exec_words("/usr/bin/humanityos --flag %U"), Some(vec!["/usr/bin/humanityos".to_string(), "--flag".to_string()]));
        assert_eq!(xdg::exec_words(""), None);
        assert_eq!(xdg::exec_words("\"/never/closed"), None);
    }

    #[test]
    fn a_switched_off_entry_reads_as_off() {
        let on = xdg::entry("/x/HumanityOS", &[], "HumanityOS", "c");
        assert_eq!(xdg::parse(&on), Some(entry("/x/HumanityOS", &[])));
        let start_up_list_off = on.replace("X-GNOME-Autostart-enabled=true", "X-GNOME-Autostart-enabled=false");
        assert_eq!(xdg::parse(&start_up_list_off), None);
        let hidden = format!("{on}Hidden=true\n");
        assert_eq!(xdg::parse(&hidden), None);
        assert_eq!(xdg::parse("[Desktop Entry]\nName=no exec\n"), None);
    }

    /// The sign-in choice is read back from the entry's words (base service piece 1e, step 3): an
    /// entry with `--background` and one without differ in every format. Seen red 2026-12-15 with
    /// the readers dropping every word after the program (the readers as they were): "the Run value
    /// keeps --background", left `[]`, right `["--background"]`.
    #[test]
    fn the_words_after_the_program_survive_every_format() {
        let bg = ["--background"];
        assert_eq!(xdg::parse(&xdg::entry("/home/a b/HumanityOS", &bg, "HumanityOS", "c")), Some(entry("/home/a b/HumanityOS", &bg)), "the desktop entry keeps --background");
        let plist = launch_agent::plist("/Users/a/HumanityOS.app/Contents/MacOS/HumanityOS", &bg);
        assert_eq!(launch_agent::parse(&plist), Some(entry("/Users/a/HumanityOS.app/Contents/MacOS/HumanityOS", &bg)), "the launch agent keeps --background");
        let value = run_key::value(r"C:\Program Files\HumanityOS\HumanityOS.exe", &bg).unwrap();
        assert_eq!(value, r#""C:\Program Files\HumanityOS\HumanityOS.exe" --background"#);
        assert_eq!(run_key::parse(&value), Some(entry(r"C:\Program Files\HumanityOS\HumanityOS.exe", &bg)), "the Run value keeps --background");
        // A word the formats cannot all carry is refused before anything is written.
        for bad in ["two words", "say\"hi", "", "%U", "back\\slash"] {
            assert!(word_text(bad).is_err(), "{bad:?}");
        }
        assert!(word_text("--background").is_ok());
    }

    #[test]
    fn the_entry_is_one_group_with_the_keys_the_desktop_needs() {
        let e = xdg::entry("/x/HumanityOS", &[], "HumanityOS", "two\nlines");
        assert!(e.starts_with("[Desktop Entry]\n"));
        for key in ["Type=Application\n", "Name=HumanityOS\n", "Exec=\"/x/HumanityOS\"\n", "Terminal=false\n", "Comment=two lines\n"] {
            assert!(e.contains(key), "{key} missing from:\n{e}");
        }
    }

    #[test]
    fn writing_reading_and_removing_an_entry_in_a_scratch_folder() {
        let dir = scratch("xdg");
        let file = dir.join("autostart").join(DESKTOP_FILE);
        assert_eq!(xdg::read(&file), None);
        write_whole(&file, &xdg::entry("/home/a b/HumanityOS", &[], "HumanityOS", "c")).unwrap();
        assert_eq!(xdg::read(&file), Some(entry("/home/a b/HumanityOS", &[])));
        assert!(!file.with_extension("tmp").exists(), "the temporary file is renamed away");
        // Replacing it points it at another copy, with other words.
        write_whole(&file, &xdg::entry("/other/HumanityOS", &["--background"], "HumanityOS", "c")).unwrap();
        assert_eq!(xdg::read(&file), Some(entry("/other/HumanityOS", &["--background"])));
        remove_if_there(&file).unwrap();
        assert_eq!(xdg::read(&file), None);
        remove_if_there(&file).unwrap(); // off already is not an error
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_launch_agent_round_trips_and_escapes_xml() {
        let p = "/Users/a/Apps & Things/<HumanityOS>.app/Contents/MacOS/HumanityOS";
        let plist = launch_agent::plist(p, &[]);
        assert!(plist.contains("<key>RunAtLoad</key>\n\t<true/>"));
        assert!(plist.contains(LAUNCH_AGENT_LABEL));
        assert!(!plist.contains("& Things"), "the ampersand is escaped");
        assert_eq!(launch_agent::parse(&plist), Some(entry(p, &[])));
        assert_eq!(launch_agent::parse("<plist></plist>"), None);
    }

    #[test]
    fn the_run_value_is_the_quoted_path() {
        assert_eq!(run_key::value(r"C:\Humanity\HumanityOS.exe", &[]).unwrap(), r#""C:\Humanity\HumanityOS.exe""#);
        assert!(run_key::value("C:\\a\"b.exe", &[]).is_err());
        assert_eq!(run_key::parse(r#""C:\Program Files\HumanityOS\HumanityOS.exe""#), Some(entry(r"C:\Program Files\HumanityOS\HumanityOS.exe", &[])));
        assert_eq!(run_key::parse(r"C:\Program Files\HumanityOS\HumanityOS.exe --quiet"), Some(entry(r"C:\Program Files\HumanityOS\HumanityOS.exe", &["--quiet"])));
        assert_eq!(run_key::parse(""), None);
    }

    #[test]
    fn task_managers_mark_reads_enabled_on_even_and_disabled_on_odd() {
        assert!(run_key::approved(None));
        assert!(run_key::approved(Some(&[0x02, 0, 0, 0])));
        assert!(run_key::approved(Some(&[0x06, 0, 0, 0])));
        assert!(!run_key::approved(Some(&[0x03, 0, 0, 0])));
        assert!(run_key::approved(Some(&[])));
    }

    #[test]
    fn a_path_with_a_line_break_is_refused() {
        assert!(program_text(Path::new("/a\nb")).is_err());
        assert!(program_text(Path::new("/a b")).is_ok());
    }

    /// The real registry calls, against a scratch key of this test's own that it removes: never
    /// the person's Run list.
    #[cfg(windows)]
    #[test]
    fn the_registry_write_and_delete_work_on_a_scratch_key() {
        use crate::platform::registry::{self, Root};
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
        let key = format!(r"Software\HumanityOS-test-autostart-{}-{nanos}", std::process::id());
        let value = run_key::value(r"C:\Some Folder\HumanityOS.exe", &["--background"]).unwrap();
        imp::set_value(&key, RUN_VALUE, &value).unwrap();
        let read = registry::open(Root::CurrentUser, &key).and_then(|k| k.string(RUN_VALUE));
        assert_eq!(read.as_deref(), Some(value.as_str()));
        imp::delete_value(&key, RUN_VALUE).unwrap();
        imp::delete_value(&key, RUN_VALUE).unwrap(); // gone already is not an error
        assert_eq!(registry::open(Root::CurrentUser, &key).and_then(|k| k.string(RUN_VALUE)), None);
        // The scratch key itself, now empty.
        let k: Vec<u16> = key.encode_utf16().chain(std::iter::once(0)).collect();
        // SAFETY: a NUL-ended UTF-16 name that outlives the call.
        let r = unsafe { windows::Win32::System::Registry::RegDeleteKeyW(windows::Win32::System::Registry::HKEY_CURRENT_USER, windows::core::PCWSTR(k.as_ptr())) };
        assert_eq!(r, windows::Win32::Foundation::ERROR_SUCCESS);
    }
}
