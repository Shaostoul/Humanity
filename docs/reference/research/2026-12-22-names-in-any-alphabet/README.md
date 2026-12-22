# Names in any alphabet: which rule, and whose tables (read 2026-12-22)

**Research date: 2026-12-22** (Pacific). Each page below was read that day, and each number is as
its page gave it. The licences are in the finding
[2026-12-22-unicode-security-licence.md](../../findings/2026-12-22-unicode-security-licence.md);
the design that uses this is [names.md](../../../design/names.md).

## The question

A person's name on a server is A to Z, digits, `_` and `-` today, because two alphabets hold letters
that look the same (a Latin "a" and a Cyrillic "а"). The operator decided on 2026-12-22 to let a name
use any language's letters, never two alphabets in one name. Three things are needed: which alphabet
a letter belongs to, which letters look alike, and one written form for text that can be typed two
ways. Whose rule and whose tables should they be?

## The rule: Unicode's UTS #39

Unicode Technical Standard #39, "Unicode Security Mechanisms", version 18.0.0, revision 34, dated
2026-08-27 ([unicode.org/reports/tr39](https://www.unicode.org/reports/tr39/)). What it settles:

- **One alphabet (5.1).** Every letter carries the set of scripts it is used in; a name is
  "single-script" when all its letters share one. Han with kana counts as Japanese, Han with Hangul
  as Korean, Han with Bopomofo as Chinese. Marks and digits that belong to no script go with any.
  *New in the newest edition:* Han with Latin counts as one too, because Taiwanese is written with
  both. We do not take that step (the design says why).
- **Lookalikes (4).** A table maps each letter to the plainest letter it looks like; two names whose
  mapped forms ("skeletons") are equal look the same. The standard says the mapped form is for
  comparing only, and changes from one version of Unicode to the next.
- **Digits (5.3).** Digits of two number systems in one name are refused.
- **Marks (5.4).** The same mark twice in a row, or more than four in a row, is refused.
- **Invisible letters (3.1).** The zero-width joiner and non-joiner left the list of letters a name
  may hold in Unicode 15; they are allowed only in a few spots of a few scripts.

The other published rule is the IETF's PRECIS (RFC 8265, for usernames and passwords). It settles
how a name is written down and compared, and says nothing about lookalikes or mixed alphabets.

## The tables: what was compared

| Candidate | What it gives | Newest | Licence | Verdict |
|---|---|---|---|---|
| **`unicode-security`** 0.1.3, by unicode-rs ([crates.io](https://crates.io/crates/unicode-security), [source](https://github.com/unicode-rs/unicode-security)) | UTS #39's single-script test and skeleton, on Unicode 18 | 2026-11-02 | MIT/Apache-2.0 | **Best.** The Rust compiler uses this same version for its own lookalike warnings ([rustc_unicode's Cargo.toml](https://github.com/rust-lang/rust/blob/master/compiler/rustc_unicode/Cargo.toml)); 104 KB; it needs only `unicode-normalization` and `unicode-script`, both already in our build |
| Unicode's own files, `confusables.txt` and others ([directory](https://www.unicode.org/Public/security/latest/)) | The source of every other row | 2026-09-01 | Unicode License v3 | Works, but the reader, the generator and every yearly update would be ours: 745 KB to turn into a table the crate already holds |
| `decancer` 4.0.0 | Turns decorated text into plain text, to search it for words | 2026-09-16 | MIT | Wrong job: made to moderate what text says, which we do not do with names, and it follows no published rule |
| ICU4X (`icu_properties` 2.4.0 and others) | Scripts, categories, normal forms | 2026-10-22 | Unicode-3.0 | No lookalike table found in what we read |
| `precis-profiles` 0.2.0 | RFC 8265 | 2026-09-15 | MIT/Apache-2.0 | No lookalikes and no alphabets (above) |
| `unicode_skeleton` 0.1.1 | An older skeleton | 2017-10-08 | MIT/Apache-2.0 | Nine years old |

**In the browser** nothing is added: JavaScript already knows each letter's scripts and categories
(`\p{Script_Extensions=...}`) and the normal forms. It has no lookalike table, and the website needs
only the part that can imitate the app's and the server's own names, so that part is written out from
the crate's table, with a test that fails when the two differ.

**What each letter is** (letter, mark, digit) comes from `unicode-general-category` 1.1.0
(Apache-2.0) in the app and the server, already compiled into the app by its text layout.

## Not checked

- The crate's table was not compared with Unicode's `confusables.txt` line by line; the crate says it
  is generated from it, and the design's shared cases test the pairs that matter to us.
- PRECIS and ICU4X were read as descriptions, not run.
