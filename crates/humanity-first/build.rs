//! Names the repo root (crates/repo_root.rs, the one every crate shares) and gives the program its icon and its
//! name on Windows. The version Windows shows for the file is the one it was downloaded with: an update brings a new
//! big part and leaves the file as it is.
//! And it cuts the crate's own words out of the language files (src/words.rs).

#[path = "../repo_root.rs"]
mod repo_root;
mod fingerprint;

/// Every language's `way_back` words by key, into OUT_DIR/words.json; without a translation whose English has changed.
fn words() {
    use serde_json::{Map, Value};
    const FOLDER: &str = "../../data/i18n";
    println!("cargo:rerun-if-changed={FOLDER}");
    let read = |file: &std::path::Path| -> Value { serde_json::from_slice(&std::fs::read(file).expect("a language file")).expect("a language file's JSON") };
    let english = read(&std::path::Path::new(FOLDER).join("en.json"));
    let mut all = Map::new();
    for file in std::fs::read_dir(FOLDER).expect("data/i18n").map(|e| e.expect("data/i18n").path()).filter(|p| p.extension().is_some_and(|e| e == "json")) {
        println!("cargo:rerun-if-changed={}", file.display());
        let json = read(&file);
        let current = |key: &str| json["made_from"]["way_back"][key].as_str().is_none_or(|made| english["way_back"][key].as_str().is_some_and(|e| fingerprint::of(e) == made));
        let words = json["way_back"].as_object().into_iter().flatten().filter(|(key, _)| current(key));
        let words: Map<String, Value> = words.map(|(key, text)| (format!("way_back.{key}"), text.clone())).collect();
        all.insert(file.file_stem().unwrap_or_default().to_string_lossy().to_string(), Value::Object(words));
    }
    let out = std::path::Path::new(&std::env::var("OUT_DIR").expect("OUT_DIR")).join("words.json");
    std::fs::write(out, Value::Object(all).to_string()).expect("words.json");
}

fn main() {
    repo_root::main();
    words();
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=fingerprint.rs");
    // The big part's game runs on this program's first thread, so its stack is this program's to ask for: as much as the
    // program that is one file asks for (the root build.rs, BUG-806). Without it the game ended at start (BUG-852).
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-link-arg-bins=/STACK:8388608");
    }
    // Only for the program: see the `program` feature.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") && std::env::var_os("CARGO_FEATURE_PROGRAM").is_some() {
        println!("cargo:rerun-if-changed=../../assets/icon.ico");
        let mut res = winres::WindowsResource::new();
        res.set_icon("../../assets/icon.ico");
        // Sharp at any screen scale, and Windows' present-day buttons. The first must be said here: once this program
        // has shown a window of its own, the game in the same process can no longer choose it.
        res.set_manifest(
            r#"<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <dependency><dependentAssembly>
    <assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0" processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/>
  </dependentAssembly></dependency>
  <application xmlns="urn:schemas-microsoft-com:asm.v3"><windowsSettings>
    <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
    <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2, PerMonitor</dpiAwareness>
  </windowsSettings></application>
</assembly>"#,
        );
        res.set("ProductName", "HumanityOS");
        res.set("FileDescription", "HumanityOS - End poverty, unite humanity");
        res.set("LegalCopyright", "Copyright (C) Shaostoul and the HumanityOS contributors. Free software: GNU AGPL-3.0-or-later");
        if let Err(e) = res.compile() {
            eprintln!("winres error: {e}");
        }
    }
}
