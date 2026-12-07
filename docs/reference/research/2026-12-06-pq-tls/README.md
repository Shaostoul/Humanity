# Post-quantum TLS: which cryptography HumanityOS's connections should use (read 2026-12-06)

**Research date: 2026-12-06** (Pacific; the handshake probes ran at 2026-12-07 00:36 UTC, the
same evening). Each page below was read that day. Numbers marked **measured** were measured that day
on the maintainer's development machine (Windows 10 Home 10.0.19045, i7-8700K) or read from this
repository's GitHub Actions logs; everything else is quoted from its source. No server was logged
into: the two servers were only reached from outside, as a browser reaches them.

**robots.txt.** Read for every site used (docs.rs, crates.io, learn.microsoft.com,
techcommunity.microsoft.com, support.apple.com, nginx.org, packages.debian.org, rfc-editor.org,
blog.mozilla.org and security.googleblog.com allow everything read; aws.github.io and
raw.githubusercontent.com have none). github.com names Claude's agents and disallows `/*/tree/` and
`/*?q=*` for them. **Three github.com pages were fetched before that check and turned out to be
disallowed** (two `/tree/` folder listings and a `ring` issue search). Nothing below rests on them:
each fact is cited from a page github.com allows (a file's `/blob/` view, a repository's main page,
an issue's own page) or from docs.rs, crates.io or a raw file.

## Why this exists

The 2026-12-06 dependency pass (the networking branch, `worktree-agent-a3837caad5df58cf2`, not yet
on main) found that rustls 0.23.48 marks its ring provider deprecated. The source reads
`#[deprecated(since = "0.23.48", note = "no support for post-quantum algorithms")]`. Every reqwest
client of the server and the desktop's ureq client name ring explicitly
(`crates/humanity-protocol/src/http_client.rs` and `src/net/http.rs` on that branch), so the pass held
rustls to `>=0.23.46, <0.23.48` and ureq to 3.5.2 to keep the build at zero warnings, and left the
choice to whoever owns the cryptography. reqwest 0.13 and ureq 3.6 both now default to aws-lc-rs
for this reason (ureq's changelog for 3.6.0: "Default to aws-lc-rs for rustls for hybrid
post-quantum (PQC) key exchange #1248").

The DMs are already sealed end to end with ML-KEM-768 and every identity is Dilithium3
(`docs/reference/cryptography.md`). TLS still carries everything else, and today almost all of it
is protected by a classical key exchange only (the hop map below).

## The short answer

**Use aws-lc-rs as rustls's one provider in every build, and move the desktop's chat socket from
native-tls to rustls, as the phone app already does.** Every Rust connection then offers the hybrid
X25519MLKEM768 first (rustls 0.23.48 and later) and falls back to X25519 in the same round trip
when the other side lacks it. The desktop and the phone app already compile and link AWS-LC today
(through the calls' DTLS certificate), so for them this removes a C library (ring) instead of adding
one; only the server build gains AWS-LC, for about half a minute of CI build time measured on the
other targets. The website needs nothing: both servers already accept X25519MLKEM768 from browsers
(**measured** from outside, below). The operator has nothing to do on the servers.

## What TLS still protects here

A recording of today's traffic can be decrypted once a large quantum computer exists ("harvest now,
decrypt later"); a hybrid key exchange closes that for every connection made after the switch. The
DMs do not depend on TLS, but these do:

- **Public chat channels, group names and rosters, profiles, the Files page, market listings**: the
  relay can read them, so on the wire TLS is their only protection.
- **Who talks to which server, when, and how much**, and the purpose line of every signed request.
- **Server-to-server traffic**: federation (forwarded channel messages), backups sent to another
  HumanityOS server, the S3 requests, link previews, Web Push, alert webhooks, Solana RPC.
- **What the desktop downloads** (the updater, AI and instrument packs, web pages read in the app);
  their integrity comes from signatures and hashes, but which file is fetched is only hidden by TLS.

Certificate signatures stay classical in every stack compared here. That matters only at the moment
of connecting (a recording cannot be used to forge one later), and no option changes it, so this
research covers the key exchange only.

## The hop map

| # | Hop | TLS stack today (networking branch) | Hybrid post-quantum today? | After the choice |
|---|---|---|---|---|
| 1 | Desktop app to a relay's WebSocket (the chat socket `src/net/ws_client.rs` and its parked links, the multiplayer socket `src/net/client.rs`, live publish `src/net/live.rs`, live viewer `src/net/live_viewer.rs`) | tungstenite 0.29 with `native-tls`: SChannel on Windows, Secure Transport on macOS, the system's OpenSSL on Linux | **No** on Windows 10 (no TLS 1.3 at all) and Windows 11 (hybrid groups off by default), **no** on macOS (no TLS 1.3), only on Linux desktops whose distribution ships OpenSSL 3.5 | rustls on aws-lc-rs: **yes** on every platform |
| 2 | A browser to nginx on the servers (website, web chat, the web's API calls) | nginx 1.26.3 on Debian 13's OpenSSL 3.5, `ssl_ecdh_curve` unset (`auto`) | **Yes**, measured: both servers complete TLS 1.3 when offered only X25519MLKEM768 | nothing to change |
| 3 | The relay's outbound requests: federation (socket and HTTP), backups to a peer server and to S3, link previews and Web Push (`src/relay/outbound.rs`), alert webhooks, Solana RPC | reqwest 0.13 (`rustls-no-provider` + `http_client.rs`) and tokio-tungstenite 0.29 (`rustls-tls-webpki-roots`) on rustls with ring | **No**: ring has no ML-KEM, so X25519 only, even to our own servers' nginx | **yes** wherever the other side supports it (both project servers do today) |
| 4 | The desktop's HTTP: every REST call to a relay, the updater, AI and instrument installs, the web reader, images and covers | ureq 3.5.2 (`src/net/http.rs`) on rustls with ring | **No** | **yes** where the other side supports it |
| 5 | The Android app | the chat socket on tungstenite with `rustls-tls-webpki-roots`, plus ureq and reqwest as in 3 and 4, all on ring | **No** | **yes**; AWS-LC is already in the APK |
| 6 | The web build in a browser | the browser's own TLS | to our nginx, yes, for browsers that offer it | nothing to choose |
| 7 | Calls, voice rooms and device-to-device files (DTLS, not TLS over TCP) | str0m 0.26, dimpl 0.9.0 | **No** | **not changed by this choice** (a follow-up, below) |

### The evidence, hop by hop

**1. The desktop's socket.** `Cargo.toml` (networking branch) declares
`tungstenite = { version = "0.29", optional = true, features = ["native-tls"] }` for every target
but Android, and native-tls 0.2.18's docs say it "uses SChannel on Windows (via the `schannel`
crate)", "Secure Transport on OSX (via the `security-framework` crate)" and OpenSSL "on all other
platforms".
- *Windows 10*: Microsoft's Schannel protocol page (dated 2025-03-20) marks TLS 1.3 "Not supported"
  for every Windows 10 version and says "TLS 1.3 is supported starting in Windows 11 and Windows
  Server 2022. Enabling TLS 1.3 on earlier versions of Windows is not a safe system configuration."
  X25519MLKEM768 exists only in TLS 1.3. **Measured** on this Windows 10 machine: curl 8.11.0, which
  speaks through Schannel, refused `--tlsv1.3` to united-humanity.us before sending anything:
  `AcquireCredentialsHandle failed: SEC_E_ALGORITHM_MISMATCH (0x80090331)`. This is the operator's
  own computer: his app's socket is TLS 1.2 with a classical key exchange.
- *Windows 11*: Microsoft's supported-groups page (dated 2026-05-20, updated 2026-10-20) lists
  `x25519_mlkem768` among the groups "supported by the Microsoft Schannel Provider, but are not
  enabled by default", and its FAQ (Michael Howard, 2026-09-14, updated 2026-09-28) answers "No not by
  default; you must enable it", with `Enable-TlsEccCurve -Name "X25519_MLKEM768" -Position 0` from an
  elevated prompt. Nobody we serve will have done that.
- *macOS*: native-tls's v0.2.16 release notes: "Apple platforms will fall back to TLS 1.2 when it's
  allowed, or fail due to lack of TLS 1.3 in the `Security.framework`"; Apple's platform security
  guide (2026-01-28): "TLS clients using the SecureTransport APIs can't use TLS 1.3."
- *Linux*: whatever OpenSSL the person's distribution ships. Debian 12 ships 3.0.22
  (`3.0.22-1~deb12u2`); ML-KEM arrived in OpenSSL 3.5.0 (its NEWS: "Support for PQC algorithms
  (ML-KEM, ML-DSA and SLH-DSA)", 8 Apr 2025).

**2. Browsers to nginx.** Both project servers run Debian 13 since 2026-11-27 (`docs/ai/release.md`).
Debian 13 ships openssl `3.5.10-1~deb13u1` and nginx `1.26.3-3+deb13u12` (packages.debian.org).
OpenSSL 3.5.0's NEWS: "The default TLS supported groups list has been changed to include and prefer
hybrid PQC KEM groups." and "The default TLS keyshares have been changed to offer X25519MLKEM768
and and X25519." (its own doubled "and"). nginx's `ssl_ecdh_curve` defaults to `auto`, which
"instructs nginx to use a list built into the OpenSSL library", and the repository's nginx setup
sets no `ssl_ecdh_curve` (`scripts/nginx/humanity.conf` includes the
`options-ssl-nginx.conf` that `scripts/provision-vps.sh` writes: protocols, session settings and TLS
1.2 ciphers only). **Measured** at 2026-12-07 00:36 UTC with Node 24.13.1 (OpenSSL 3.5.5), one
handshake per group, the client offering ONLY that group:

| Server | X25519MLKEM768 only | X25519 only | SecP256r1MLKEM768 only |
|---|---|---|---|
| united-humanity.us (203.161.61.222, answers `Server: nginx`, no CDN in front) | TLS 1.3 completes | TLS 1.3 completes | refused, alert 40 (handshake failure) |
| public.guide | TLS 1.3 completes | TLS 1.3 completes | refused, alert 40 |

A handshake that completes when the client offers nothing but the hybrid can only have used the
hybrid. The P-256 hybrid's refusal matches OpenSSL 3.5's default list, which does not include it,
so this is the stock configuration at work. Browsers that offer the hybrid by default include
Firefox ("Firefox has supported post-quantum encryption in TLS since October 2024", Mozilla,
2026-12-03) and Apple's own networking APIs on iOS 26 and later (Apple's guide: X25519MLKEM768 "is
enabled by default" for URLSession and Network). Re-run the check from any machine with Node 24:

```sh
node -e "require('tls').connect({host:'united-humanity.us',port:443,servername:'united-humanity.us',ecdhCurve:'X25519MLKEM768'},function(){console.log('hybrid accepted',this.getProtocol());this.end()}).on('error',e=>console.log('refused',e.message))"
```

**3 to 5. The rustls clients.** In the networking branch's `Cargo.lock`, ring 0.17.14 is used by
rustls 0.23.46 and rustls-webpki only, and nothing but `crates/humanity-protocol/Cargo.toml` turns on
a rustls provider (`features = ["ring", "std", "tls12", "logging"]`): reqwest and ureq are built with
`rustls-no-provider`, and tungstenite, tokio-tungstenite, tokio-rustls and hyper-rustls all depend on
rustls with `default-features = false`. tungstenite and tokio-tungstenite call
`ClientConfig::builder()`, which takes the one provider compiled in. So one Cargo feature decides
the provider for every Rust TLS connection in every build.

**5. Android already compiles AWS-LC.** str0m is a `native` dependency for every target, the APK
builds with the default (`native`) features, and str0m-rust-crypto turns on dimpl's `rcgen` feature,
which pulls aws-lc-rs (`docs/reference/cryptography.md`, the str0m paragraphs below the table).
**Measured** in the build-android run 47687017247 (2026-12-06 18:43 UTC): `Compiling aws-lc-sys
v0.46.0`. The desktop builds (Windows, Linux, both macOS) compile it too (build-desktop run
47567088102, v0.1588.0).

**7. Calls.** str0m 0.26's `set_dtls_version` says "Defaults to [`DtlsVersion::Dtls12`]", and dimpl
0.9.0's RustCrypto provider offers `&[&KX_GROUP_X25519, &KX_GROUP_P256, &KX_GROUP_P384]`. The
2026-11-07 run against Chromium negotiated DTLS 1.2 (`docs/reference/cryptography.md`). dimpl's
main-branch README describes X25519MLKEM768 for DTLS 1.3 in both built-in providers, but crates.io's
newest release is 0.9.0 (2026-10-25), which does not have it.

## The providers compared

| | **aws-lc-rs** | **ring** | **graviola** (rustls-graviola) | **rustls-rustcrypto** | **rustls-post-quantum** | **The OS stacks** (native-tls) |
|---|---|---|---|---|---|---|
| Who | AWS's cryptography team; AWS-LC is "a fork of BoringSSL, which is itself a fork of OpenSSL" (its LICENSE) | Brian Smith | Joseph Birr-Pixton (ctz), rustls's original author | the RustCrypto organization | the rustls project | Microsoft, Apple, the distribution's OpenSSL |
| Licence (quoted from each `Cargo.toml` or crates.io) | aws-lc-rs 1.18.2: "ISC AND (Apache-2.0 OR ISC)"; aws-lc-sys 0.46.0: "ISC AND (Apache-2.0 OR ISC) AND Apache-2.0 AND MIT AND BSD-3-Clause AND (Apache-2.0 OR ISC OR MIT) AND (Apache-2.0 OR ISC OR MIT-0)" | 0.17.14: "Apache-2.0 AND ISC" | 0.4.6: "Apache-2.0 OR ISC OR MIT-0" | "MIT OR Apache-2.0" | rustls's "Apache-2.0 OR ISC OR MIT" | part of each operating system (SChannel, Secure Transport); OpenSSL 3 is Apache-2.0 |
| X25519MLKEM768 | **yes**, first in rustls 0.23.48's default list (`X25519MLKEM768, SECP384R1, X25519, SECP256R1`) | **no**: rustls's README "it does not support post-quantum algorithms"; ring's "Add Kyber" issue (#1685) closed as not planned on 2025-02-25; #2891 (2026-12-04) asks again, no reply | **yes**, first in `ALL_KX_GROUPS` (`X25519MLKEM768, P384, X25519, P256`) | **no**: its `kx.rs` registers X25519, secp256r1, secp384r1 | it IS aws-lc-rs: "Before rustls 0.23.22, this crate additionally provided support for the ML-KEM key exchange", now "moved to the rustls crate itself"; it adds experimental ML-DSA only | Windows 10 no, Windows 11 off by default, macOS no, Linux only where the system's OpenSSL is 3.5 or later (its defaults offer it) |
| Platforms we ship | the aws-lc-rs platform table marks `x86_64-pc-windows-msvc`, `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` and `aarch64-linux-android` built and tested; portable C paths (`aes_nohw.c`) for processors without AES instructions | all | "`aarch64` and `x86_64` architectures only"; panics on a processor lacking its features: "graviola requires adx, aes, avx, avx2, bmi1, and pclmulqdq CPU support." and "graviola requires aes, neon, pmull, and sha2 CPU support" | all (pure Rust) | as aws-lc-rs | per OS |
| What it needs to build | "C/C++ Compiler: Required", "CMake: Never required" (Linux page); on Windows NASM "is required for x86 and x86-64 builds" unless prebuilt NASM objects are used, which rustls's `aws_lc_rs` feature turns on (`"aws-lc-rs/prebuilt-nasm"`) | a C compiler too (its `build.rs` lists 16 BoringSSL-derived C files, some per architecture, compiled with `cc`), plus prebuilt Windows objects | "no C compiler, assembler or other tooling needed: just the Rust compiler" | Rust only | as aws-lc-rs | nothing (system libraries); Linux links the system's `libssl` |
| In our builds today | **desktop (all four targets) and Android**, through str0m; not the server | everywhere, as rustls's provider | nowhere | nowhere | nowhere | the desktop's socket |
| Build time (**measured**, GitHub runners) | "Compiling aws-lc-sys" to "Compiling aws-lc-rs": 29.9 s (Android arm64), 40.8 s (macOS arm64), 45.4 s (macOS x64); on the maintainer's PC about 2 to 2.5 min inside a full parallel build | about 8 s (server arm64 job); 3 to 6 s on the maintainer's PC | not measured ("`cargo build` takes less than one second", its README) | not measured | as aws-lc-rs | none |
| Size | Windows static archive 7,447,068 bytes (`aws_lc_0_46_0_crypto.lib`, **measured**); the linker keeps only what is called, linked size not measured | 770,754 bytes (`ring_core_0_17_14_.lib`, **measured**) | not published | not published | as aws-lc-rs | none in our binary |
| Maturity | 357 million downloads; newest 1.19.0 (2026-10-28); its README says AWS-LC-FIPS 3.x "has completed FIPS validation testing by an accredited lab" (the FIPS build is not used or needed here); ML-KEM "imported from mlkem-native" and "All C-code imported by importer.sh is formally verified using the C Bounded Model Checker"; s2n-bignum assembly "formally verified in HOL Light". The rustls team: "The Rustls team recommends using the rustls-aws-lc-rs crate for its complete feature set and performance." | 992 million downloads; newest release 0.17.14 on 2025-03-11, none since | "This project is very new, so exercise due caution." First release 2024-09-27, newest 0.4.6 (2026-12-04); s2n-bignum routines formally proven; rustls's PROVIDERS.md: "These projects have not been evaluated by the Rustls maintainers." | "⚠️USE THIS AT YOUR OWN RISK! DO NOT USE THIS IN PRODUCTION⚠️"; newest 0.1.0-pre.0 (2026-11-09) | 0.2.4 | mature, but not ours to fix or configure |

**Also on rustls's provider list, not taken further:** rustls-symcrypt (Microsoft SymCrypt),
rustls-openssl (OpenSSL), boring-rustls-provider ("a work-in-progress provider"),
rustls-wolfcrypt-provider ("a work-in-progress provider"), rustls-mbedtls-provider, rustls-pure
("TLS 1.3 only"), rustls-scytale and rustls-ccm (AES-CCM suites, not a key exchange). Each brings a
C library other than the one already linked, or is unproven, and the list itself says "These
projects have not been evaluated by the Rustls maintainers." Their post-quantum support was not
checked.

**And building it ourselves:** rustls's key-exchange trait is public, so an X25519MLKEM768 group
could be written on ring's X25519 and the RustCrypto `ml-kem` crate the DMs already use. Rejected:
it is security-critical handshake code of our own that needs interoperability testing against every
server, it keeps the deprecated provider (in rustls 0.24 a separate crate, `rustls-ring`, the one rustls's
README says "does not support post-quantum algorithms"), and it adds code where the alternative
removes a library.

## Why aws-lc-rs, and why each other one was not chosen

- **aws-lc-rs: chosen.** The only option with the hybrid that is mature, runs on every processor we
  ship to and is actively released. It is ALREADY compiled and linked into the desktop and the phone
  app, so the app goes from two C cryptography libraries (ring and AWS-LC) to one (Keep It Stupid
  Simple). rustls, reqwest and ureq all default to it, so the bound on rustls and the hold on ureq go
  away, and the code that names a provider stays one line in `http_client.rs`.
- **ring: not chosen.** No ML-KEM, no plan upstream (the Kyber issue closed as not planned), no
  release since March 2025, and deprecated by rustls for exactly this.
- **graviola: not chosen, worth watching.** It has the hybrid and needs no C compiler, which fits the
  project's taste. But it panics on any x86-64 processor without ADX and AVX2 (ADX came with Intel's
  Broadwell in 2014 and AMD's Zen in 2017) and on any Arm processor without the optional crypto
  extensions; the older computers a village pilot or a self-hoster may run are exactly the ones that
  lack them. It calls itself very new. And it would not remove AWS-LC, which str0m still needs, so it would add a
  third library. Revisit if it gains fallbacks for older processors and str0m's DTLS no longer needs
  AWS-LC.
- **rustls-rustcrypto: not chosen.** No ML-KEM group and "DO NOT USE THIS IN PRODUCTION".
- **rustls-post-quantum: not needed.** Its key exchange moved into rustls in 0.23.22; it is aws-lc-rs
  with experimental signatures added.
- **The OS stacks: not chosen for the socket.** Windows 10, the operator's own system, cannot do TLS
  1.3 at all; Windows 11 ships the hybrid switched off; macOS's Secure Transport has no TLS 1.3. The
  phone app already left native-tls for rustls (2026-11-14); doing the same on the desktop leaves one
  TLS stack for every Rust connection on every platform.

## What the choice costs

- **The server build compiles AWS-LC.** It needs only the C compiler the runner already uses for ring
  and the bundled SQLite: no CMake, no NASM on Linux, no Go. Expect about 30 to 45 s more per cold
  build (measured on the other targets above, not on the server job itself); the cache keyed by
  `Cargo.lock` skips it otherwise. The deploy's glibc check (2.36 at most) still guards the result.
- **The server binary grows** by however much of AWS-LC the TLS code calls. AWS-LC's archive is about
  ten times ring's; the linked difference was not measured. Record the deploy artifact's size before
  and after in the change that does this.
- **The desktop and phone shrink slightly** (ring leaves; AWS-LC was already linked), and the Linux
  desktop no longer needs the system's `libssl.so.3` at run time.
- **AWS-LC is C**, as ring's core is, and much larger. Only its TLS primitives are called.
- **Prebuilt objects on Windows.** Without NASM installed, AWS-LC's x86-64 Windows assembly comes as
  prebuilt `.obj` files shipped in the crate (26 of them in aws-lc-sys 0.46.0), as ring's 17 prebuilt
  `.o` files do today: no change in posture. Installing NASM on the Windows release runner would
  assemble them from source instead (aws-lc-sys prefers a NASM it finds).
- **The desktop socket's certificate check moves** from Windows' certificate store to the Mozilla list
  compiled in, the list every other request of the app already uses. A computer behind a company proxy
  that intercepts TLS with a root only in Windows' store loses the socket, as it already loses the
  app's other requests.
- **A bigger first message.** The hybrid adds about 1.2 KB of ML-KEM key to the ClientHello. rustls
  sends an X25519 share beside it ("see if we can send a second KeyShare for "free"", its client
  code), so a server without ML-KEM answers in the same round trip. rustls's manual warns that
  broken middleboxes may cause "unexpected connection failures (such as [tldr.fail])"; browsers have
  sent the same message to the same servers since 2024.

## The changes it takes

On the networking branch (the files below exist there; main still has reqwest 0.12 and ureq 2):

1. **`crates/humanity-protocol/Cargo.toml`**: the provider, and 0.23.48 as the floor (the first
   release where aws-lc-rs puts the hybrid first without the `prefer-post-quantum` feature, which
   0.23.48's notes say "was easily lost when using `default-features = false`"):
   ```toml
   rustls = { version = "0.23.48", default-features = false, features = ["aws_lc_rs", "std", "tls12", "logging"] }
   ```
   and rewrite the comment above it to say why (this folder).
2. **`crates/humanity-protocol/src/http_client.rs`**: `crypto_provider()` returns
   `rustls::crypto::aws_lc_rs::default_provider()`; the `expect` reads "aws-lc-rs supports TLS 1.2 and
   1.3"; the module comment drops the ring rationale. (Its claim that "the server build compiles no C
   cryptography library" was never true: ring compiles C sources with `cc` in every build.) Replace the test
   `the_tls_is_ring_with_the_mozilla_roots` with one that FAILS on ring, whose first group is X25519;
   run it once against ring to see it red:
   ```rust
   #[test]
   fn the_tls_is_aws_lc_rs_offering_the_hybrid_first() {
       let c = tls_config();
       let aws = rustls::crypto::aws_lc_rs::default_provider();
       assert_eq!(
           c.crypto_provider().cipher_suites.iter().map(|s| s.suite()).collect::<Vec<_>>(),
           aws.cipher_suites.iter().map(|s| s.suite()).collect::<Vec<_>>(),
       );
       assert_eq!(c.crypto_provider().kx_groups.first().map(|g| g.name()), Some(rustls::NamedGroup::X25519MLKEM768));
       assert_eq!(c.alpn_protocols, vec![b"http/1.1".to_vec()]);
       assert!(webpki_roots::TLS_SERVER_ROOTS.len() > 100, "the compiled-in root list is the full Mozilla list");
   }
   ```
3. **`Cargo.toml` (root)**: delete `tungstenite` from both `[target.'cfg(not(target_os = "android"))'.dependencies]`
   and `[target.'cfg(target_os = "android")'.dependencies]`, and declare it once in `[dependencies]`:
   ```toml
   tungstenite = { version = "0.29", optional = true, features = ["rustls-tls-webpki-roots"] }
   ```
   Move ureq to `version = "3.6"` (its features stay `rustls-no-provider`, `rustls-webpki-roots`,
   `gzip`; reqwest's stay `rustls-no-provider`). Rewrite the comments that name ring (above reqwest,
   ureq and the old Android tungstenite entry) and the str0m comment that still calls aws-lc-sys "a
   heavy, fragile native dependency that would break the Windows desktop build and CI": it has built
   on every CI target since str0m arrived.
4. **`src/net/ws_client.rs`** `set_nonblocking`: delete the `NativeTls` arm and the
   `#[cfg(target_os = "android")]` on the `Rustls` arm (`tls_stream.sock.set_nonblocking(true)`), so
   one arm serves every platform. Worth adding in `run_connection`, right after the socket opens, one
   log line that proves the result in `run.log`:
   ```rust
   if let tungstenite::stream::MaybeTlsStream::Rustls(s) = socket.get_ref() {
       log::info!("WsClient: {:?}, key exchange {:?}", s.conn.protocol_version(), s.conn.negotiated_key_exchange_group().map(|g| g.name()));
   }
   ```
5. **`src/net/live_viewer.rs`** (around line 180): replace the two `#[cfg]`-split `if let` blocks with
   the one `MaybeTlsStream::Rustls(s)` block (`s.sock.set_read_timeout(...)`), under
   `#[cfg(feature = "native")]`.
6. **`scripts/tests/build-android.test.js`** (lines 87 to 89): replace "the desktop's chat socket lost
   native-tls" and the Android-table check with: tungstenite is in `[dependencies]` with
   `"rustls-tls-webpki-roots"`, and `"native-tls"` appears nowhere in `Cargo.toml`.
7. **`tests/http_client_lint.rs`**: its header comment says ring; the rule itself (one provider, handed
   over in one file) stays.
8. **Docs in the same commit**: `docs/reference/cryptography.md` gains a transport row (the table has
   none today; text below); `docs/design/platforms.md` line 118 and lines 256 to 257 ("the desktop keeps
   native-tls") say rustls on aws-lc-rs everywhere; `docs/admin/SELF-HOSTING.md` notes that Debian 13
   (OpenSSL 3.5) gives browsers the hybrid and Debian 12 (OpenSSL 3.0) does not.
9. **Proof**: `cargo tree -i ring` and `cargo tree -i native-tls` find no such package for
   `--features native` or for `--features relay --no-default-features`; `just verify`; `cargo check
   --features relay --no-default-features`; `just test-lib http_client`; `just verify-relay`; the
   Android CI build; `node --test scripts/tests/build-android.test.js`; and the desktop's `run.log`
   showing `key exchange Some(X25519MLKEM768)` after connecting to united-humanity.us.

When rustls 0.24 arrives (0.24.0-dev.3 is on crates.io, 2026-11-12), the providers become separate
crates and `crypto_provider()` is the one line that changes.

**The row for `docs/reference/cryptography.md`** (add it with the code change, not before):

> | Transport (TLS, every connection's wire) | Key exchange **X25519MLKEM768** (X25519 with ML-KEM-768, RFC 10024), offered first with an X25519 share beside it, then P-384, X25519, P-256; certificates checked against the Mozilla roots compiled in (webpki-roots); certificate signatures stay classical | every Rust client: rustls 0.23.48+ on **aws-lc-rs** (`crates/humanity-protocol/src/http_client.rs` `crypto_provider`, handed to reqwest and ureq; tungstenite and tokio-tungstenite take the same provider, the only one compiled); the website: nginx on Debian 13 with OpenSSL 3.5's default groups (no `ssl_ecdh_curve` set) | the date it lands; research `docs/reference/research/2026-12-06-pq-tls/`. A server or proxy without ML-KEM gets X25519 as before. Calls (DTLS, str0m and dimpl) stay classical until dimpl releases its DTLS 1.3 hybrid. |

## On the servers

Nothing is required: both servers already accept the hybrid (measured above). To confirm by hand,
one line each (repeat the first two on the second server, public.guide):

- `ssh humanity-vps "openssl version; nginx -V 2>&1 | grep -o 'built with OpenSSL [0-9.]*'"` should
  show OpenSSL 3.5.x (Debian 13 has 3.5.10).
- `ssh humanity-vps "grep -rn ssl_ecdh_curve /etc/nginx /etc/letsencrypt/options-ssl-nginx.conf || echo unset"`
  should print `unset`. Keep it unset: OpenSSL's own list puts the hybrid first, and pinning a list
  that names `X25519MLKEM768` would stop nginx starting on a Debian 12 self-host, whose OpenSSL 3.0
  does not know the name.
- From any computer with Node 24, the one-line probe above prints `hybrid accepted TLSv1.3`.
- Optional, to see which group real visitors use: nginx's `$ssl_curve` "returns the negotiated curve
  used for SSL handshake key exchange process" ("unknown are shown in hexadecimal": the hybrid is
  `0x11ec`) and can be added to a log format (back up the file, `nginx -t`, reload).

## Not covered here

- **Calls and device-to-device files (hop 7).** Their keys come from DTLS 1.2 with X25519 or P-256,
  so a recording of a call, or of a file sent device to device, is exposed to a future quantum
  computer the way TLS 1.2 is. This is a separate piece of work: when dimpl releases the DTLS 1.3
  hybrid its main branch describes, set str0m's DTLS version to `Auto` and prove it desktop to desktop,
  then against Chromium and Firefox (whose WebRTC DTLS 1.3 support was not checked).
- **Tor.** Not TLS; the onion service's own handshake is outside this choice.
- **Certificates.** Classical everywhere, as explained above.

## Not verified

- The server binary's size and build time with AWS-LC (estimated from the other targets).
- Chrome's milestone for the hybrid: Google's post "A new path for Kyber on the web" (2024-09-13) was
  found, but its body did not load; a search summary of it names Chrome 131.
- Whether Raspberry Pi 4's processor lacks the Arm crypto extensions graviola needs (user reports say
  so; no Broadcom datasheet was found). It does not change the choice.
- Post-quantum support in the third-party providers not taken further.

## Sources (all read 2026-12-06)

- rustls 0.23.48 source, `src/crypto/ring/mod.rs` (the `#[deprecated]` line), `src/crypto/aws_lc_rs/mod.rs`
  (`DEFAULT_KX_GROUPS`), `src/manual/defaults.rs`, `src/lib.rs`, `src/client/hs.rs`, `Cargo.toml`;
  rustls 0.23.46 `src/crypto/aws_lc_rs/mod.rs` for the old order (cargo registry copies). Release
  dates from crates.io: 0.23.22 2025-01-30, 0.23.46 2026-10-14, 0.23.47 2026-12-02, 0.23.48
  2026-12-03.
- rustls releases, https://github.com/rustls/rustls/releases (0.23.48, 2026-12-03); README,
  https://github.com/rustls/rustls; PROVIDERS.md, https://github.com/rustls/rustls/blob/main/PROVIDERS.md.
- rustls-post-quantum 0.2.4, https://docs.rs/rustls-post-quantum/latest/rustls_post_quantum/.
- aws-lc-rs: https://github.com/aws/aws-lc-rs; requirements, https://aws.github.io/aws-lc-rs/requirements/index.html,
  `/linux.html`, `/windows.html`; platform table, https://aws.github.io/aws-lc-rs/platform_support.html;
  FAQ, https://aws.github.io/aws-lc-rs/faq.html; crates.io (1.19.0, 2026-10-28; 1.18.2, 2026-10-12);
  aws-lc-rs 1.18.2 and aws-lc-sys 0.46.0 `Cargo.toml`, `LICENSE` and `builder/main.rs` (registry
  copies).
- AWS-LC: https://github.com/aws/aws-lc; ML-KEM origin and proofs,
  https://github.com/aws/aws-lc/blob/main/crypto/fipsmodule/ml_kem/README.md; post-quantum support,
  https://github.com/aws/aws-lc/blob/main/crypto/fipsmodule/PQREADME.md.
- ring 0.17.14 `Cargo.toml` and `build.rs` (registry copy); crates.io (0.17.14, 2025-03-11);
  https://github.com/briansmith/ring/issues/1685 (closed 2025-02-25),
  https://github.com/briansmith/ring/issues/2891 (opened 2026-12-04).
- graviola: https://github.com/ctz/graviola, https://github.com/ctz/graviola/blob/main/README.md,
  `graviola/src/low/x86_64/cpu.rs` and `graviola/src/low/aarch64/cpu.rs` (`/blob/main/` views);
  rustls-graviola 0.4.6, https://docs.rs/rustls-graviola/latest/rustls_graviola/ and its `kx` module
  and source; crates.io (0.4.6, 2026-12-04; first 2024-09-27).
- rustls-rustcrypto: https://github.com/RustCrypto/rustls-rustcrypto (README),
  https://raw.githubusercontent.com/RustCrypto/rustls-rustcrypto/master/src/kx.rs; crates.io
  (0.1.0-pre.0, 2026-11-09).
- reqwest CHANGELOG (v0.13.0), https://github.com/seanmonstar/reqwest/blob/master/CHANGELOG.md; ureq
  CHANGELOG (3.6.0), https://github.com/algesten/ureq/blob/main/CHANGELOG.md; crates.io (ureq 3.6.0
  2026-12-05, 3.5.2 2026-11-12).
- native-tls 0.2.18 docs, https://docs.rs/native-tls/latest/native_tls/; releases (v0.2.16),
  https://github.com/rust-native-tls/rust-native-tls/releases;
  https://github.com/sfackler/rust-native-tls/issues/140.
- Microsoft: Schannel protocol versions (2025-03-20),
  https://learn.microsoft.com/en-us/windows/win32/secauthn/protocols-in-tls-ssl--schannel-ssp-;
  supported groups (2026-05-20, updated 2026-10-20),
  https://learn.microsoft.com/en-us/windows/win32/secauthn/tls-supported-groups-in-windows-11-24h2-and-later;
  Windows TLS 1.3 and post-quantum FAQ (2026-09-14, updated 2026-09-28),
  https://techcommunity.microsoft.com/blog/post-quantum-crypto-tech-blog/windows-tls-1-3-and-post-quantum-crypto-faq/4556389.
- Apple Platform Security, TLS security (2026-01-28), https://support.apple.com/guide/security/tls-security-sec100a75d12/web.
- OpenSSL 3.5 NEWS (3.5.0, 8 Apr 2025; 3.5.10, 1 Dec 2026), https://github.com/openssl/openssl/blob/openssl-3.5/NEWS.md.
- Debian packages: https://packages.debian.org/trixie/openssl (3.5.10-1~deb13u1),
  https://packages.debian.org/bookworm/openssl (3.0.22-1~deb12u2), https://packages.debian.org/trixie/nginx
  (1.26.3-3+deb13u12).
- nginx `ssl_ecdh_curve` and `$ssl_curve`, https://nginx.org/en/docs/http/ngx_http_ssl_module.html.
- RFC 10024, "Post-Quantum Traditional (PQ/T) Hybrid Key Agreement Mechanisms for TLS 1.3" (August
  2026; X25519MLKEM768 is 4588, 0x11EC), https://www.rfc-editor.org/rfc/rfc10024.html.
- Mozilla, "Accelerating our post-quantum transition" (2026-12-03), https://blog.mozilla.org/en/mozilla/post-quantum-transition/.
- Google Security Blog, "A new path for Kyber on the web" (2024-09-13; title and date only),
  https://security.googleblog.com/2024/09/a-new-path-for-kyber-on-web.html.
- dimpl: https://github.com/algesten/dimpl (README); crates.io (0.9.0, 2026-10-25); dimpl 0.9.0,
  str0m 0.26.0 and str0m-rust-crypto 0.7.0 sources (registry copies).
- This repository: the networking branch's `Cargo.toml`, `Cargo.lock`, `crates/humanity-protocol/Cargo.toml`,
  `crates/humanity-protocol/src/http_client.rs`, `src/net/http.rs`, `src/net/live_viewer.rs`,
  `tests/http_client_lint.rs`, `scripts/tests/build-android.test.js`; main's `src/net/ws_client.rs`,
  `scripts/nginx/humanity.conf`, `scripts/provision-vps.sh`, `.github/workflows/deploy.yml`,
  `android/build-apk.sh`, `docs/ai/release.md`, `docs/reference/cryptography.md`; GitHub Actions runs
  47687017247 (build-android, 2026-12-06) and 47567088102 (build-desktop, 2026-12-05).
