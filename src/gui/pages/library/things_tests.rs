// Child of library/things.rs: the catalog model's tests (2026-12-08, docs/design/library-catalog.md).
// The small catalog in tests/fixtures/catalog/ and what it must give (expected.json) are shared with
// the website's test (scripts/tests/library-things-web.test.js), so the two apps are held to one
// answer. Each test was seen failing once on purpose; what it saw red is written at the test.

use super::*;

const FIXTURE: &str = concat!(env!("HUMANITY_REPO_ROOT"), "/tests/fixtures/catalog");

fn fixture() -> Things {
    Things::load(&|rel| std::fs::read_to_string(std::path::Path::new(FIXTURE).join(rel)).ok())
}

fn expected() -> serde_json::Value {
    let text = std::fs::read_to_string(std::path::Path::new(FIXTURE).join("expected.json")).expect("tests/fixtures/catalog/expected.json");
    serde_json::from_str(&text).expect("expected.json is JSON")
}

/// `<list>/<id>`, the fixture's way of naming a thing.
fn name_of(things: &Things, r: Ref) -> String {
    format!("{}/{}", things.categories[r.cat].id, things.thing(r).key)
}

fn by_name(things: &Things, s: &str) -> Ref {
    let (c, k) = s.split_once('/').expect("<list>/<id>");
    things.find(c, k).unwrap_or_else(|| panic!("the fixture has no {s}"))
}

fn query_of(things: &Things, q: &serde_json::Value) -> Query {
    let sort = match q["sort"].as_str().unwrap_or("best") {
        "name" => SortBy::Name,
        "list" => SortBy::List,
        "kind" => SortBy::Kind,
        s if s.starts_with("field:") => SortBy::Field(s["field:".len()..].to_string()),
        _ => SortBy::Best,
    };
    Query {
        text: q["text"].as_str().unwrap_or("").to_string(),
        category: q["list"].as_str().map(|l| things.category(l).unwrap_or_else(|| panic!("no list {l}"))),
        group: q["kind"].as_str().map(str::to_string),
        made_up: q["made_up"].as_bool().unwrap_or(false),
        sort,
        descending: q["descending"].as_bool().unwrap_or(false),
    }
}

fn strings(v: &serde_json::Value) -> Vec<String> {
    v.as_array().map(|a| a.iter().filter_map(|s| s.as_str().map(str::to_string)).collect()).unwrap_or_default()
}

/// The fixture reads whole: three lists, no problem.
#[test]
fn the_fixture_reads_without_a_problem() {
    let things = fixture();
    assert!(things.problems.is_empty(), "{:?}", things.problems);
    assert_eq!(things.categories.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), ["herbs", "tools", "uses"]);
}

/// THE ORDER: every query in expected.json gives exactly its things in exactly its order (the
/// website's test checks the same lines against the same files).
/// Red, 2026-12-08, with `SortBy::Best`'s ties broken by the list before the name: "every real
/// thing, no search: by name, a leading The set aside", left: ["herbs/basil", "herbs/garlic",
/// "herbs/onion", "tools/fork", ...] right: ["herbs/basil", "tools/fork", "herbs/garlic", ...].
#[test]
fn every_query_gives_the_expected_order() {
    let things = fixture();
    let exp = expected();
    for case in exp["cases"].as_array().expect("cases") {
        let q = query_of(&things, &case["query"]);
        let got: Vec<String> = things.visible(&q).into_iter().map(|r| name_of(&things, r)).collect();
        assert_eq!(got, strings(&case["keys"]), "{}", case["what"].as_str().unwrap_or(""));
    }
    for (thing, name) in exp["names"].as_object().expect("names") {
        assert_eq!(things.thing(by_name(&things, thing)).name, name.as_str().unwrap_or(""), "{thing}'s name");
    }
}

/// CROSS-LINKS RESOLVE: each link opens the entry it names, an id no list holds is kept as words
/// and never made a link, every reverse link is found, pairs pair, a thing shared by two lists is
/// one entry, and what is made up is made up (an alien herb, and the dust only it gives).
/// Red, 2026-12-08, with `links` finding no id in any list: "herbs/garlic companions", left:
/// ["onion:none", "basil:none"] right: ["herbs/onion", "herbs/basil"].
#[test]
fn cross_links_resolve() {
    let things = fixture();
    let exp = expected();
    for (at, want) in exp["links"].as_object().expect("links") {
        let (thing, field) = at.split_once(' ').expect("<thing> <column>");
        let r = by_name(&things, thing);
        let col = things.categories[r.cat].column(field).unwrap_or_else(|| panic!("no column {at}"));
        let got: Vec<String> = things.links(r, col).into_iter().map(|(id, to)| to.map_or(format!("{id}:none"), |to| name_of(&things, to))).collect();
        assert_eq!(got, strings(want), "{at}");
    }
    for (thing, want) in exp["back"].as_object().expect("back") {
        let r = by_name(&things, thing);
        let got: Vec<String> = things
            .back_links(r)
            .into_iter()
            .map(|b| format!("{} {}", name_of(&things, b.from), things.categories[b.from.cat].columns[b.column].field))
            .collect();
        assert_eq!(got, strings(want), "what names {thing}");
    }
    for (at, want) in exp["pairs"].as_object().expect("pairs") {
        let (thing, field) = at.split_once(' ').expect("<thing> <column>");
        let r = by_name(&things, thing);
        let col = things.categories[r.cat].column(field).expect("pair column");
        let got: Vec<String> = things.pairs(r, col).into_iter().map(|p| name_of(&things, p)).collect();
        assert_eq!(got, strings(want), "{at}");
    }
    for (thing, want) in exp["same"].as_object().expect("same") {
        let got: Vec<String> = things.same_thing(by_name(&things, thing)).into_iter().map(|r| name_of(&things, r)).collect();
        assert_eq!(got, strings(want), "{thing} in other lists");
    }
    let mut made_up: Vec<String> = Vec::new();
    for (ci, c) in things.categories.iter().enumerate() {
        for (ti, t) in c.things.iter().enumerate() {
            if t.made_up {
                made_up.push(name_of(&things, Ref { cat: ci, thing: ti }));
            }
        }
    }
    assert_eq!(made_up, strings(&exp["made_up"]), "the things made up for the game");
    assert_eq!(things.count_all(false) as u64, exp["count_all"]["real"].as_u64().unwrap(), "All counts each real thing once");
    assert_eq!(things.count_all(true) as u64, exp["count_all"]["made_up"].as_u64().unwrap(), "and each made-up thing");
    for (at, want) in exp["ranges"].as_object().expect("ranges") {
        let (thing, field) = at.split_once(' ').expect("<thing> <column>");
        // As numbers, so 120 in the file and 120.0 from the model are the same.
        let got = things.range(by_name(&things, thing), field).map(|g| vec![g.min, g.max, g.count as f64]);
        let want: Option<Vec<f64>> = want.as_array().map(|a| a.iter().map(|v| v.as_f64().expect("a number")).collect());
        assert_eq!(got, want, "the range of {at}");
    }
}

/// The shipped data reads whole: every list categories.csv names is read, every column columns.csv
/// names is a column of its file, every link points at a list. A slip in either file shows here,
/// not as an empty column in the Library.
/// Red, 2026-12-08, with `links` finding no id in any list: "garlic's harvest names an item no
/// list holds: [(\"vegetable_garlic_0\", None)]".
#[test]
fn the_shipped_catalog_reads_without_a_problem() {
    let things = Things::from_dir(&humanity_core::storage::data_dir());
    assert!(things.problems.is_empty(), "the shipped catalog: {:#?}", things.problems);
    assert!(things.categories.len() >= 10, "only {} lists", things.categories.len());
    for c in &things.categories {
        assert!(!c.things.is_empty(), "data/{} gave the {} list nothing", c.file, c.id);
    }
    // A link that resolves in the shipped data: garlic is harvested as an item (inherit link).
    let garlic = things.find("plants", "garlic").expect("plants.csv has garlic");
    let harvest = things.categories[garlic.cat].column("harvest_item").expect("plants.harvest_item");
    let links = things.links(garlic, harvest);
    assert!(links.iter().all(|(_, to)| to.is_some()), "garlic's harvest names an item no list holds: {links:?}");
    // Made up stays apart: a dragon's things are never in the real list.
    let real = things.visible(&Query { text: "dragon".into(), ..Query::default() });
    assert!(real.iter().all(|r| !things.thing(*r).made_up), "a made-up thing in the real list");
}

/// A MISSING DATA FOLDER: the catalog still reads whole from the copies built into the exe
/// (embedded_data), every list the shipped categories file names included. A list added to the
/// shipped data needs its built-in copy too; a modder's list in their own data folder does not.
/// Red, 2026-12-08, with the categories file's line taken out of `embedded_data::get_embedded`:
/// "with no data folder: [\"data/things/categories.csv could not be read\"]".
#[test]
fn the_catalog_reads_whole_from_the_built_in_copies() {
    let shipped = Things::from_dir(&humanity_core::storage::data_dir());
    let built_in = Things::load(&|rel| humanity_core::embedded_data::get_embedded(rel).map(str::to_string));
    assert!(built_in.problems.is_empty(), "with no data folder: {:#?}", built_in.problems);
    let ids = |t: &Things| t.categories.iter().map(|c| (c.id.clone(), c.things.len())).collect::<Vec<_>>();
    assert_eq!(ids(&built_in), ids(&shipped), "the built-in copies give the same lists, each as long");
}

/// A NEW LIST IS ONE ROW OF DATA: the shipped categories file with one more row, naming a file
/// the code has never heard of, gives a list of that name with that file's things, searchable in
/// "All", with no change to any code.
/// Red, 2026-12-08, with `load` keeping only the lists a Rust array named (the way the Library
/// would be built without the data file): "the new list was not read: None".
#[test]
fn a_new_list_is_one_row_of_data() {
    let dir = humanity_core::storage::data_dir();
    let kites = "id,name,kind,description,span_m\nbox_kite,Box Kite,cellular,A kite of boxes.,1.2\ndelta_kite,Delta Kite,flat,A triangle kite.,1.8\nsled_kite,Sled Kite,flat,A kite bowed by the wind.,1.5\n";
    let read = |rel: &str| -> Option<String> {
        match rel {
            CATEGORIES_FILE => {
                let mut text = humanity_core::embedded_data::read_data_or_embedded(&dir, rel)?;
                if !text.ends_with('\n') {
                    text.push('\n');
                }
                text.push_str("kites,made,test_only/kites.csv,id,name,description,kind,,yes,,,\n");
                Some(text)
            }
            COLUMNS_FILE => {
                let mut text = humanity_core::embedded_data::read_data_or_embedded(&dir, rel)?;
                if !text.ends_with('\n') {
                    text.push('\n');
                }
                text.push_str("kites,span_m,m,number,,,,y,real,,\n");
                Some(text)
            }
            "test_only/kites.csv" => Some(kites.to_string()),
            _ => humanity_core::embedded_data::read_data_or_embedded(&dir, rel),
        }
    };
    let things = Things::load(&read);
    let ci = things.category("kites");
    assert!(ci.is_some(), "the new list was not read: {:?}", ci);
    let ci = ci.unwrap();
    let mine: Vec<String> = things.visible(&Query { category: Some(ci), ..Query::default() }).into_iter().map(|r| things.thing(r).name.clone()).collect();
    assert_eq!(mine, ["Box Kite", "Delta Kite", "Sled Kite"]);
    let found: Vec<String> = things.visible(&Query { text: "kite".into(), ..Query::default() }).into_iter().filter(|r| r.cat == ci).map(|r| things.thing(r).key.clone()).collect();
    assert_eq!(found, ["box_kite", "delta_kite", "sled_kite"],"the new list's things are in the search of All");
    let span = things.categories[ci].column("span_m").expect("its column from columns.csv");
    assert_eq!(span.unit, "m");
    assert!(things.range(things.find("kites", "delta_kite").unwrap(), "span_m").is_some(), "its numbers have a range among its kind");
}

/// A cell reads as the game reads it: the byte-order mark, notes and blank lines skipped, a short
/// row padded.
#[test]
fn a_table_reads_like_the_game_reads_it() {
    let t = Table::parse("\u{feff}# a note\nid,name,extra\n\nfork, The Fork \nknife,Knife,sharp\n").unwrap();
    assert_eq!(t.headers, ["id", "name", "extra"]);
    assert_eq!(t.rows, vec![vec!["fork".to_string(), "The Fork".to_string(), String::new()], vec!["knife".to_string(), "Knife".to_string(), "sharp".to_string()]]);
}
