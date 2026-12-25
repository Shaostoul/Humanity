//! A person's own ships are kept, found again, and never in the way of the ones HumanityOS comes with (mine.rs).

use super::*;
use crate::ship_gen::{load_orders, Head, RingSize};

fn shipped() -> Order {
    let data = Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    Order::from_ron(&std::fs::read_to_string(order_path(&data, "steel_ship")).unwrap()).unwrap()
}

/// SAVED, FOUND, CHANGED, DELETED. The same name is the same ship, its file's own comments kept; another name is another
/// one. Whatever a person types as a name, the file reads back as what they saved.
#[test]
fn a_persons_ship_is_kept_under_its_name() {
    let designs = humanity_core::test_temp::dir("ship-designs");
    assert_eq!(load(&designs), [], "a folder that isn't there holds none");
    let small = Order { size: RingSize::Radius(900.0), head: Head::None, ..shipped() };
    let id = save(&designs, "Our \"small\" one, für uns // 小船", &small).expect("saved");
    let odd = save(&designs, "Another", &shipped()).expect("saved");
    assert_eq!((id.as_str(), odd.as_str()), ("mine-1", "mine-2"));

    let path = order_path(&designs, &id);
    let noted = std::fs::read_to_string(&path).unwrap().replace("    cars:", "    // two is plenty\n    cars:");
    std::fs::write(&path, noted).unwrap();
    let bigger = Order { size: RingSize::Radius(1200.0), ..small.clone() };
    assert_eq!(save(&designs, "Our \"small\" one, für uns // 小船", &bigger).as_deref(), Ok("mine-1"), "the same name is the same ship");
    assert!(std::fs::read_to_string(&path).unwrap().contains("// two is plenty"), "the person's own comment stays");
    let have = load(&designs);
    assert_eq!(have.len(), 2);
    assert_eq!(have[0].1, Order { name_key: "Our \"small\" one, für uns // 小船".into(), ..bigger });

    std::fs::write(order_path(&designs, "mine-3"), "(half a file").unwrap();
    assert_eq!(load(&designs).len(), 2, "one that doesn't read hides none of the rest");
    assert_eq!(save(&designs, "A third", &shipped()).as_deref(), Ok("mine-4"), "and is not written over");
    for not_theirs in ["steel_ship", "mine-", "mine-1/../../x", "../mine-1"] {
        assert!(delete(&designs, not_theirs).is_err(), "{not_theirs}");
    }
    delete(&designs, "mine-1").expect("deleted");
    assert_eq!(load(&designs).iter().map(|(id, _)| id.as_str()).collect::<Vec<_>>(), ["mine-2", "mine-4"]);
}

/// No ship HumanityOS comes with has an id of a person's own, so one never hides the other.
#[test]
fn no_shipped_order_is_named_like_a_persons_own() {
    let data = Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let theirs: Vec<String> = load_orders(&data).unwrap().into_iter().map(|(id, _)| id).filter(|id| id.starts_with(ID)).collect();
    assert_eq!(theirs, Vec::<String>::new());
}
