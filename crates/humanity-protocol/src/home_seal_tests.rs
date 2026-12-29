//! The seal on a home that only some people may come into (home_seal.rs).

use super::*;
use crate::pq_crypto::DilithiumKeypair;

const COPY: &[u8] = b"walls, a table and two chairs";
const SERVER: &str = "a.example";

struct Person {
    signs: DilithiumKeypair,
    key: String,
}

fn person(n: u8) -> Person {
    let signs = DilithiumKeypair::from_seed(&[n; 32]);
    let key = hex::encode(signs.public_key());
    Person { signs, key }
}

fn friends(n: usize) -> Vec<KyberKeypair> {
    (0..n).map(|_| KyberKeypair::generate().unwrap()).collect()
}

fn sealed_by(ada: &Person, people: &[KyberKeypair], home: &Home, copy: &[u8]) -> Vec<u8> {
    let keys: Vec<Vec<u8>> = people.iter().map(|p| p.public_key()).collect();
    let keys: Vec<&[u8]> = keys.iter().map(|k| k.as_slice()).collect();
    seal(&keys, home, copy, |m| ada.signs.sign(m)).unwrap()
}

/// Each of the people it is for opens it, and nobody else; what the server keeps has nothing of the copy or of whose home it is in it.
/// Seen red 2026-12-25 with a key that is not random: "assertion `left != right` failed: the same key twice".
#[test]
fn each_friend_opens_it_and_nobody_else() {
    let (ada, people) = (person(1), friends(3));
    let home = Home { person: &ada.key, server: SERVER, plot: "r0-32-0" };
    let parcel = sealed_by(&ada, &people, &home, COPY);
    for (i, friend) in people.iter().enumerate() {
        assert_eq!(open(friend, &home, &parcel).as_deref(), Ok(COPY), "friend {i}");
    }
    assert!(open(&friends(1)[0], &home, &parcel).unwrap_err().contains("not sealed to you"));
    for shown in [COPY, "r0-32-0".as_bytes(), &hex::decode(&ada.key).unwrap()[..32], &people[0].public_key()[..32]] {
        assert!(!parcel.windows(shown.len()).any(|w| w == shown), "the parcel tells {shown:?}");
    }
    assert!(is_sealed(&parcel) && !is_sealed(COPY));
    // The next one has a key of its own (under the same key the same copy would be the same bytes), so whoever is left out of it has
    // nothing to open it with.
    let next = sealed_by(&ada, &people[..2], &home, COPY);
    assert!(open(&people[2], &home, &next).is_err() && open(&people[0], &home, &next).is_ok());
    let copied = |p: &[u8]| p[p.len() - 16 - COPY.len()..p.len() - 16].to_vec();
    assert_ne!(copied(&parcel), copied(&next), "the same key twice");
}

/// A parcel is of one home of one person: shown as another's, on another plot, or on another server that has a plot of that name, it does
/// not open.
/// Seen red 2026-12-25 with the signature read and not asked for: "right: Err('its person did not sign it')".
#[test]
fn it_is_that_home_and_no_other() {
    let (ada, bo, people) = (person(1), person(2), friends(1));
    let home = Home { person: &ada.key, server: SERVER, plot: "r0-32-0" };
    let parcel = sealed_by(&ada, &people, &home, COPY);
    assert!(open(&people[0], &Home { person: &bo.key, ..home }, &parcel).is_err());
    assert!(open(&people[0], &Home { plot: "r0-34-0", ..home }, &parcel).is_err());
    assert!(open(&people[0], &Home { server: "b.example", ..home }, &parcel).is_err());
    // Nor when somebody who was shown them there seals her signed rooms again, for that other server.
    let there = Home { server: "b.example", ..home };
    let signed = ada.signs.sign(home.signed(COPY).as_bytes());
    let again = seal(&[&people[0].public_key()], &there, COPY, |_| signed).unwrap();
    assert_eq!(open(&people[0], &there, &again), Err("its person did not sign it".to_string()));
    // Rooms somebody else made and sealed to me as Ada's.
    let forged = sealed_by(&bo, &people, &home, COPY);
    assert_eq!(open(&people[0], &home, &forged), Err("its person did not sign it".to_string()));
}

/// Changed anywhere, or cut short anywhere, it does not open, and nothing panics.
/// Seen red 2026-12-25 with what comes before the seal left out of it: "byte 10 changed".
#[test]
fn a_changed_or_shortened_parcel_does_not_open() {
    let (ada, people) = (person(1), friends(1));
    let home = Home { person: &ada.key, server: SERVER, plot: "r0-32-0" };
    let parcel = sealed_by(&ada, &people, &home, COPY);
    let ends = [0, 8, 9, 10, 10 + KYBER_CIPHERTEXT_LEN, 10 + PLACE, 10 + 4 * PLACE, 10 + 4 * PLACE + 100, parcel.len() - 1];
    for at in ends {
        let mut other = parcel.clone();
        other[at] ^= 1;
        assert!(open(&people[0], &home, &other).is_err(), "byte {at} changed");
        assert!(open(&people[0], &home, &parcel[..at]).is_err(), "cut at {at}");
    }
    let mut many = parcel.clone();
    many[8..10].copy_from_slice(&u16::MAX.to_be_bytes());
    assert!(open(&people[0], &home, &many).is_err());
}

/// ONE BAD CARD SPOILS NOTHING FOR THE OTHERS: somebody whose card has bytes of the right length that are no key gets no place, and
/// everybody else opens it as before.
/// Seen red 2026-12-25 with one bad card stopping the rest: "sealed to the two: 'encapsulate: invalid public key: invalid Kyber768 key'".
#[test]
fn a_card_with_no_key_on_it_keeps_nobody_else_out() {
    let (ada, people) = (person(1), friends(2));
    let home = Home { person: &ada.key, server: SERVER, plot: "r0-32-0" };
    let (first, second) = (people[0].public_key(), people[1].public_key());
    let none = vec![0xFF; first.len()];
    let sign = |m: &[u8]| ada.signs.sign(m);
    let parcel = seal(&[&first, &none, &second], &home, COPY, sign).expect("sealed to the two");
    for friend in &people {
        assert_eq!(open(friend, &home, &parcel).as_deref(), Ok(COPY));
    }
    assert!(seal(&[&none], &home, COPY, sign).is_err(), "and to nobody it is not sealed at all");
}

/// The server keeps nothing that has not a parcel's shape, though it can read none.
#[test]
fn what_has_not_its_shape_is_told_apart() {
    let ada = person(1);
    let home = Home { person: &ada.key, server: SERVER, plot: "r0-32-0" };
    let parcel = sealed_by(&ada, &friends(1), &home, COPY);
    assert!(well_made(&parcel, COPY.len()) && !well_made(&parcel, COPY.len() - 1));
    let with = |count: u16| [MAGIC.as_slice(), &count.to_be_bytes(), &parcel[10..]].concat();
    for bad in [b"MZ".to_vec(), MAGIC.to_vec(), parcel[..10 + 4 * PLACE + 100].to_vec(), with(0), with(3), with(512), with(u16::MAX)] {
        assert!(!well_made(&bad, 1 << 20), "{} bytes", bad.len());
    }
    // Places come in fours, eights, sixteens: six are none of these, though the bytes for them are there.
    let eight = sealed_by(&ada, &friends(5), &home, COPY);
    let six = [MAGIC.as_slice(), &6u16.to_be_bytes(), &eight[10..]].concat();
    assert!(well_made(&eight, 1 << 20) && !well_made(&six, 1 << 20));
}

/// How many people it is for is told only as up to so many.
/// Seen red 2026-12-25 with as many places as people: "left: (7908, 9044), right: (7908, 12452)".
#[test]
fn the_number_of_people_is_told_only_roughly() {
    let ada = person(1);
    let home = Home { person: &ada.key, server: SERVER, plot: "r0-32-0" };
    let long = |n: usize| sealed_by(&ada, &friends(n), &home, COPY).len();
    assert_eq!((long(1), long(5)), (long(4), long(8)));
    assert!(long(5) > long(4) && long(8) <= most(COPY.len()));
    let key = friends(1)[0].public_key();
    let sign = |m: &[u8]| ada.signs.sign(m);
    assert!(seal(&[], &home, COPY, sign).is_err());
    assert!(seal(&vec![key.as_slice(); MOST_PEOPLE + 1], &home, COPY, sign).is_err());
    assert!(seal(&[&key[1..]], &home, COPY, sign).is_err(), "a key that is none");
}
