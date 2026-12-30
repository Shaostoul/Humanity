//! The block list's rules (block_list.rs), with no socket and no GUI. What a block does in the app
//! is tested in src/engine/block.rs, and the server's part in src/relay/features.rs
//! (`a_block_list_reaches_every_device_of_its_owner_and_nobody_else`).

use super::*;
use crate::net::keys::IdentityKeys;

fn list(tag: &str) -> BlockList {
    BlockList::in_temp(&IdentityKeys::from_seed(&[61u8; 32]).unwrap(), "me", tag)
}

/// A server that keeps what it is sent (relay/storage/block_lists.rs), for two devices to meet on.
#[derive(Default)]
struct Server(Option<Value>, u64);

impl Server {
    fn frame(&self) -> Value {
        json!({ "type": "block_list", "data": self.0, "version": self.1 })
    }

    /// `device` hears what is held, and brings it up to date when it holds more. True when it did.
    fn meets(&mut self, device: &mut BlockList) -> bool {
        device.heard("here", &self.frame());
        let Some(put) = device.owed("here") else { return false };
        assert_eq!(put["after"], self.1);
        *self = Self(Some(put["data"].clone()), self.1 + 1);
        true
    }
}

fn names(list: &BlockList) -> Vec<String> {
    list.entries().into_iter().map(|p| p.name).collect()
}

/// Blocking and unblocking on one device: the first date stands, never our own key, the name kept
/// is the one they went by, somebody whose key starts the same is somebody else, and it all
/// survives a restart in a file that names nobody and that another recovery phrase cannot read.
#[test]
fn a_list_keeps_who_when_and_the_name_across_a_restart() {
    let (ann, twin) = ("0f1e2d3c".repeat(488), format!("0f1e2d3c{}", "7".repeat(3896)));
    let mut mine = list("restart");
    assert!(mine.is_empty() && !mine.is_blocked(&ann));
    assert!(!mine.block("me", "Me", 5) && !mine.block("", "", 5), "never our own key, nor none");
    assert!(mine.block(&ann, "Ann \"the\n\\Red\"", 100));
    assert!(!mine.block(&ann, "Ann", 200), "blocked already");
    assert_eq!(mine.blocked_at(&ann.to_uppercase()), Some(100), "the first date stands, however the key is written");
    assert!(!mine.is_blocked(&twin), "a key that only starts the same");
    assert!(mine.block(&"c4".repeat(1952), "", 300));
    assert_eq!(names(&mine), ["c4c4c4c4", "Ann theRed"], "newest first; the start of the key when no name was known");
    assert!(mine.block("dee", &"é".repeat(40), 50));
    assert_eq!(mine.entries()[2].name, "é".repeat(16), "a long name is cut between letters");

    mine.save();
    let again = BlockList::load_at(&IdentityKeys::from_seed(&[61u8; 32]).unwrap(), "me", mine.path.clone());
    assert_eq!(again.entries(), mine.entries());
    let raw = std::fs::read(&mine.path).unwrap();
    assert!(!raw.windows(3).any(|w| w == b"Ann" || w == b"0f1"), "the file names nobody");
    let other = BlockList::load_at(&IdentityKeys::from_seed(&[62u8; 32]).unwrap(), "me", mine.path.clone());
    assert!(other.is_empty(), "another recovery phrase reads nothing");
}

/// THE FIX (BUG-437): a block made on one device holds on every other that shares a server with it,
/// one set up long afterwards included, and so does an Unblock; whichever change is later wins, and
/// a server that hands out an old copy undoes nothing.
#[test]
fn a_block_on_one_device_holds_on_all_of_them() {
    let (mut phone, mut laptop, mut server) = (list("phone"), list("laptop"), Server::default());
    assert_eq!(phone.owed("here"), None, "nothing is sent before the server has said what it holds");
    phone.block("ann", "Ann", 100); // with no server connected
    assert!(server.meets(&mut phone), "it goes as soon as one is");
    let old = server.frame();
    assert!(!server.meets(&mut laptop) && laptop.is_blocked("ann"), "the laptop learns of it");
    assert_eq!(laptop.entries(), phone.entries(), "with the date and the name");

    // Two changes that cross: each device ends with both.
    laptop.unblock(&id_of("ann"), 200);
    laptop.block("ben", "Ben", 210);
    phone.block("cy", "Cy", 205);
    assert!(server.meets(&mut phone) && server.meets(&mut laptop) && !server.meets(&mut phone));
    assert_eq!(names(&phone), ["Ben", "Cy"]);
    assert_eq!(phone.entries(), laptop.entries());

    let mut new = list("new"); // set up from the recovery phrase
    assert!(!server.meets(&mut new));
    assert_eq!(new.entries(), phone.entries(), "a new device knows it all");

    assert!(!phone.heard("here", &old) && !phone.is_blocked("ann"), "an old copy undoes nothing");
    assert!(phone.owed("here").is_some(), "and the server is told what is so now");
}

/// A change is dated after the ones known, even on a device whose clock runs behind, or the other
/// devices would take the older change for the later; of two made at once, the block holds; and what is
/// given after an Unblock is dated after the block, though a clock running ahead made that one.
#[test]
fn a_slow_clock_cannot_lose_a_change_and_a_tie_is_a_block() {
    let (mut fast, mut slow, mut server) = (list("fast"), list("slow"), Server::default());
    fast.block("ann", "Ann", 5_000);
    server.meets(&mut fast);
    server.meets(&mut slow);
    slow.unblock(&id_of("ann"), 40);
    server.meets(&mut slow);
    server.meets(&mut fast);
    assert!(!fast.is_blocked("ann"), "the later change wins, whatever the clock said");
    assert!(slow.blocked_since("ann", 60) && !slow.blocked_since("ann", slow.after_block("ann", 60)));
    assert_eq!([slow.after_block("ann", 9_000), slow.after_block("ben", 60)], [9_000, 60], "now, when nothing is in the way");

    for (first, second) in [((7, 0), (0, 7)), ((0, 7), (7, 0))] {
        let mut mine = list("tie");
        mine.marks.insert(id_of("ben"), Mark(first.0, first.1, String::new()));
        let theirs = Marks::from([(id_of("ben"), Mark(second.0, second.1, String::new()))]);
        let sealed = sealed_file::seal(&mine.key, &serde_json::to_vec(&theirs).unwrap()).unwrap();
        mine.heard("here", &json!({ "data": B64.encode(sealed), "version": 1 }));
        assert!(mine.is_blocked("ben"));
    }
}

/// A SECOND UNBLOCK IS NO BLOCK: a device that was off when somebody was unblocked elsewhere unblocks
/// them too, later. The date of the block stays, so nothing given since the first Unblock is void.
#[test]
fn a_second_unblock_is_no_block() {
    let (mut phone, mut laptop, mut server) = (list("again-phone"), list("again-laptop"), Server::default());
    phone.block("ann", "Ann", 100);
    server.meets(&mut phone);
    server.meets(&mut laptop);
    phone.unblock(&id_of("ann"), 200);
    laptop.unblock(&id_of("ann"), 500);
    server.meets(&mut laptop);
    let before = phone.dates();
    server.meets(&mut phone);
    assert_eq!((phone.dates(), phone.blocked_since("ann", 300)), (before, false));
    phone.block("ann", "Ann", 400);
    assert!(phone.is_blocked("ann") && phone.blocked_at("ann") == Some(501), "a new one is dated after both");
}

/// SOMEBODY KNOWN BY A KEY AND BY A SERVER'S CODE IS ONE PERSON (docs/design/names-in-the-world.md): once both are known, what was done
/// last with either holds for both, on the list they stand once, and Unblock lets them go whole. Two of whom no name is known are two.
///
/// RED 2026-12-25 with each of: what was done first holds; listed twice; Unblock lifts one mark; Unblock lifts everybody's of that name.
#[test]
fn a_key_and_a_code_are_one_person() {
    let (ann, code) = ("a1".repeat(1952), "0c".repeat(16));
    let mut mine = list("same");
    assert!(!mine.same(&code, &ann, "Ann", 10), "neither is blocked");
    mine.block(&ann, "Ann", 100);
    assert!(mine.apart(&code, &ann) && mine.same(&code, &ann, "Ann", 200) && !mine.apart(&code, &ann));
    assert!(!mine.same(&code, &ann, "Ann", 300), "they are one already");
    assert_eq!((mine.blocked_at(&code), mine.blocked_at(&ann), names(&mine)), (Some(200), Some(200), vec!["Ann".to_string()]));
    // Unblocked by the key alone, on a device that never met them in the world.
    mine.set(id_of(&ann), false, "", 400);
    assert!(mine.same(&code, &ann, "Ann", 500) && !mine.is_blocked(&code) && mine.is_empty());
    // Blocked by the code alone, when they showed no name yet.
    mine.block(&code, "Somebody", 600);
    assert!(mine.same(&code, &ann, "Ann", 550) && mine.is_blocked(&ann), "whatever the clock says");
    mine.block(&"b2".repeat(1952), "Ann", 90);
    mine.block(&"c3".repeat(1952), "", 90);
    mine.block(&"c4".repeat(1952), "", 90);
    assert_eq!(names(&mine), ["Ann", "Ann", "c3c3c3c3", "c4c4c4c4"]);
    assert!(mine.unblock(&mine.entries()[0].id.clone(), 700));
    assert_eq!([&code, &ann].map(|who| mine.is_blocked(who)), [false, false]);
    assert!(mine.unblock(&id_of(&"c3".repeat(1952)), 700));
    assert_eq!(names(&mine), ["Ann", "c4c4c4c4"]);
}

/// A server's copy names the 600 changed last and fits in a message, its size says only the next
/// power of two, and two devices that each blocked more than that stop sending after they agree.
#[test]
fn a_long_list_fits_and_settles() {
    let size = |mine: &mut BlockList| {
        mine.heard("size", &json!({ "data": null, "version": 0 }));
        mine.owed("size").unwrap()["data"].as_str().unwrap().len()
    };
    let (mut a, mut b, mut server) = (list("long-a"), list("long-b"), Server::default());
    a.block("0", "", 1);
    let one = size(&mut a);
    a.block("1", "Somebody Else", 2);
    assert_eq!(size(&mut a), one, "two people look like one");
    for n in 0..900u64 {
        a.block(&format!("{n:08x}aa"), &"W".repeat(40), 1_766_600_000_000 + n);
        b.block(&format!("{n:08x}bb"), &"W".repeat(40), 1_766_600_000_300 + n);
    }
    assert!(size(&mut a) <= 90_000, "the server takes no more (relay/handlers/block_lists.rs DATA_MOST): {}", size(&mut a));
    let rounds = (0..10).take_while(|_| server.meets(&mut a) | server.meets(&mut b)).count();
    assert!(rounds <= 3, "they agree: {rounds}");
    assert!(b.is_blocked("00000383aa") && a.is_blocked("00000383bb"), "each knows the other's latest");
    assert!(a.is_blocked("00000001aa"), "and forgets none of its own");
}

/// What does not open (another phrase's, damaged, or no list at all) counts as nothing held, and is
/// written over only by a device that has something to keep.
#[test]
fn a_copy_that_does_not_open_is_nothing_held() {
    let mut mine = list("junk");
    for data in [json!("not base64!"), json!("AAAA"), json!(B64.encode([9u8; 60])), json!(7), Value::Null] {
        assert!(!mine.heard("here", &json!({ "data": data, "version": 4 })));
        assert_eq!(mine.owed("here"), None);
    }
    mine.block("ann", "", 1);
    assert_eq!(mine.owed("here").unwrap()["after"], 4);
}

/// Which servers could not give the list: one that failed is given nothing, since what it holds is not
/// known; one whose copy does not open is named too, until it holds one that does.
#[test]
fn a_server_that_cannot_give_the_list_is_named() {
    let mut mine = list("unread");
    mine.block("ann", "", 1);
    assert!(!mine.heard("here", &json!({ "type": "block_list", "failed": true })));
    assert!(mine.unread().contains("here") && mine.owed("here").is_none() && mine.is_blocked("ann"));
    mine.heard("here", &json!({ "data": null, "version": 0 }));
    assert!(mine.unread().is_empty(), "it holds nothing, and says so");
    mine.heard("here", &json!({ "data": B64.encode([9u8; 60]), "version": 4 }));
    assert!(mine.unread().contains("here"));
    let put = mine.owed("here").unwrap();
    mine.heard("here", &json!({ "data": put["data"], "version": 5 }));
    assert!(mine.unread().is_empty(), "put right by the device that knew");
    mine.signed_in("here");
    mine.signed_in("there");
    assert_eq!(mine.unread().iter().collect::<Vec<_>>(), ["there"], "it never said");
}

/// An id is 40 hex characters whatever it is made from, as the website asks.
#[test]
fn every_id_has_one_shape() {
    for key in ["bot_deploy_bot", "é", "", "0F1E2D3C", &"ab".repeat(1952)] {
        let id = id_of(key);
        assert!(id.len() == 40 && is_hex(&id), "{key}: {id}");
    }
}

/// THE WEBSITE'S LISTS OPEN HERE, AND THIS APP'S THERE: the ids, and a list sealed outside this
/// crate, as scripts/tests/block-web.test.js holds the website to (the fixture's own words say how
/// it was made). A list that did not open would let a blocked person back in, so the marks in it that
/// are not as this version writes them are skipped alone.
#[test]
fn the_shared_example_opens() {
    let example: Value = serde_json::from_str(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/scripts/tests/fixtures/block-list-v2.json"))).unwrap();
    let seed = hex::decode(example["seed_hex"].as_str().unwrap()).unwrap();
    let mut mine = BlockList::in_temp(&IdentityKeys::from_seed(&seed).unwrap(), "me", "example");
    for person in example["people"].as_array().unwrap() {
        assert_eq!(id_of(person["key"].as_str().unwrap()), person["id"].as_str().unwrap());
    }
    assert!(mine.heard("here", &json!({ "data": example["sealed"], "version": 1 })));
    for person in example["people"].as_array().unwrap() {
        assert_eq!(mine.blocked_at(person["key"].as_str().unwrap()), person["blocked_at"].as_u64(), "{person}");
    }
    assert_eq!(names(&mine), ["Bo Ünal", "0f1e2d3c"]);
    assert_eq!(mine.marks.len(), example["people"].as_array().unwrap().len(), "the marks that are none are skipped");
    assert_eq!(mine.owed("here"), None, "both apps hold the same");
}
