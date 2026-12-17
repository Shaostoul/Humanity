# Block Hash Test Vectors

> **Checked against the code 2026-12-16:** the rule matches the code
> (`crates/humanity-protocol/src/hash.rs` `block_id`, BLAKE3 of the raw bytes). The three
> expected values were filled in that day, each computed twice and identical: with the vendored
> noble BLAKE3 the website uses (`web/shared/vendor/noble-pq.bundle.js`) and with the PyPI
> `blake3` package (bindings to the BLAKE3 team's Rust crate). No test reads this page yet.

## Purpose
Define raw byte blocks and their expected block identifiers.

## Algorithms
- Hash: BLAKE3
- block_id = BLAKE3(block_bytes)

## Vector 0001: Empty block
- bytes: empty
- expected block_id (hex): af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262

## Vector 0002: ASCII "abc"
- bytes (hex): 616263
- expected block_id (hex): 6437b3ac38465133ffb63b75273a8db548c558465d79db03fd359c6cd5bd9d85

## Vector 0003: 1024 bytes of 0x00
- bytes: 1024 zero bytes
- expected block_id (hex): d6fd9de5bccf223f523b316c9cd1cf9a9d87ea42473d68e011dad13f09bf8917
