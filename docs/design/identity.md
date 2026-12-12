# Identity Architecture

> **2026-06-30 correction:** this doc predates the full post-quantum cutover
> (Inc1-6, completed + verified 2026-05-20). It was written when Ed25519 WAS the chat
> identity; that is no longer true. **The current identity key is Dilithium3 / ML-DSA-65
> (FIPS 204)**, derived from the same BIP39 seed. Ed25519 now has two roles, neither of
> them the identity: the Solana wallet's key, derived from the seed under its own label
> (`hum/ed25519-wallet/v1`, since 2026-11-19), and one half of the hybrid release
> signature (a dedicated key pair, never a person's). Everywhere below that says "Ed25519"
> for chat/profile/message signing, read "Dilithium3 / ML-DSA-65" — the *mechanisms*
> described (signed profiles, name-uniqueness layers, P2P QR exchange) are still
> architecturally accurate, only the specific algorithm changed. Key rotation is not: it
> was removed (see its section). Always check
> `docs/reference/cryptography.md` for the current, audited algorithm table before
> quoting one from this file.

**Checked against the code 2026-12-11:** the wallet key (its own label since 2026-11-19, not
"the same keys"), Ed25519's second role (the release signature), key rotation (removed in
Inc5b, v0.265.0), the federated lookup step (not built), and where profile handling lives.

## Core Principle

**Identity IS a cryptographic keypair.** Not a username, not a server, not an account.
The cryptographic key proves who you are. Every message, profile update, and
transaction is signed by your key. No server grants identity, the math does. (The
signing algorithm is Dilithium3 / ML-DSA-65 today; it was Ed25519 pre-cutover, see the
banner above.)

## Identity Components

### Public Key = Universal Address

Your Dilithium3 / ML-DSA-65 public key (hex) serves as:
- **Chat identity**, messages signed and attributed to this key
- **Profile anchor**, all profile data is signed by this key
- **Cross-server ID**, same key recognized on any server

A separate Ed25519 key serves one role here. Its private key is BLAKE3
`derive_key("hum/ed25519-wallet/v1", seed)` (since 2026-11-19), so it is neither the identity
key nor the seed (`docs/reference/cryptography.md`, "Solana wallet"):
- **Solana wallet**, the public key base58-encoded as the address, receives/sends crypto

### Recovery Phrase = Master Backup

BIP39 24-word mnemonic backs up everything:
- Identity keypair
- Wallet (its own key, derived from the same seed)
- Encrypted vault data
- Works across devices and platforms

## Signed Profile Replication

Profiles are NOT owned by a server. They are **signed objects** that replicate across every server the user touches.

### How It Works

1. User updates their profile (name, bio, avatar, socials)
2. Client creates a `SignedProfile` object:
   ```
   {
     public_key: "abc123...",
     name: "Shaostoul",
     bio: "Building HumanityOS",
     avatar_url: "https://...",
     socials: {...},
     timestamp: 1711036800000,
     signature: sign(canonical_payload, private_key)
   }
   ```
3. Client sends the signed profile to the current server
4. Server verifies signature, stores it, and gossips it to federated peers
5. Any server that receives a valid signed profile caches it
6. When someone looks up a key, any server that has seen the profile can serve it
7. **Latest timestamp wins**, if multiple versions exist, the newest valid one is canonical

### Properties

- **No home server**, your profile lives everywhere you've been
- **No single point of failure**, any server going down doesn't affect your identity
- **Tamper-proof**, only the private key holder can create valid updates
- **Offline-capable**, your local app always has your profile
- **P2P-compatible**, exchange profiles directly via QR/friend code

### Lookup Flow

When a client needs a profile for key X:
1. Check local cache
2. Ask the current server
3. If not found, ask known federated servers (server does this). **Not built:** a server
   answers only the copy it holds, and no app reads a copy from another server yet
   (`docs/network/server_federation.md`, Protocol, step 8)
4. P2P: request directly from the key holder if online

## Name Uniqueness

### The Problem

Without a central authority, two users on different servers could both claim "Alice."

### Solutions (Layered)

**Layer 1: Display names are just hints (default)**
- Names are self-declared in signed profiles
- Displayed with a key fingerprint badge for disambiguation
- Clients show `Alice (7xK9)` vs `Alice (3mPq)` when ambiguous
- Works for most casual use. Signal/Session use this model.

**Layer 2: Server-scoped reservation**
- Each server enforces unique names within its own namespace
- `Alice@united-humanity.us` vs `Alice@bobs-server.com`
- Familiar to email/Matrix users
- Works without blockchain

**Layer 3: On-chain name registration (optional)**
- User registers `alice.hos` on Solana via a name registry program
- Immutable proof: this public key owns this name globally
- Costs a small SOL fee (one-time)
- Any server can verify ownership by querying the chain
- **Not required**, purely opt-in for users who want guaranteed unique names

### Recommendation

Ship Layer 1 + 2 first. Layer 3 is valuable but not blocking. Users who want global unique names can register them on-chain later.

## Server Relationship

Servers are **meeting places, not identity providers.**

- Users connect to servers for channels, tasks, and community
- Servers cache signed profiles from connected users
- Servers gossip profiles to federated peers
- A user can connect to any server without "creating an account"
- Disconnecting from a server doesn't delete your identity
- Server operators cannot impersonate users (can't sign as their key)

## Key Rotation

**Removed, not live.** The key-rotation route and its handler were deleted in Inc5b (v0.265.0,
the post-quantum cutover); `src/relay/storage/key_rotation.rs` keeps an inert `key_rotations`
table that nothing calls. The design below is kept as the record of the idea.

When a user needs to change their keypair (compromise, upgrade):

1. Sign a rotation certificate with BOTH old and new keys:
   ```
   sig_by_old = sign(new_key + "\n" + timestamp, old_private_key)
   sig_by_new = sign(old_key + "\n" + timestamp, new_private_key)
   ```
2. Broadcast the rotation to all known servers
3. Servers update the key mapping and gossip the rotation
4. Historical messages retain old key attribution but link to new identity

## P2P Identity Exchange

Works without any server:

1. User A shows QR code containing their signed profile
2. User B scans it, verifies signature, stores locally
3. Both users can now communicate via WebRTC (P2P)
4. If either connects to a server later, the friendship persists

## Related Files

- `web/chat/crypto.js`, BIP39 recovery phrase, the 32-byte identity seed (stored in an Ed25519 CryptoKey purely as its container)
- `web/shared/pq-identity.js`, Dilithium3 + Kyber768 client API (chat identity + DM keys)
- `web/shared/wallet.js`, the Solana wallet's Ed25519 key, derived from the seed under its own label (`hum/ed25519-wallet/v1`, since 2026-11-19), and its address
- `src/relay/handlers/profile.rs`, profile copies: asking for one, checking and keeping it (`ask_for_copy`, `handle_profile_sign`)
- `src/relay/storage/key_rotation.rs`, the inert key-rotation table (nothing calls it)
- `src/relay/handlers/federation.rs`, Server-to-server communication
- `docs/network/server_federation.md`, Federation protocol
- `docs/design/wallet.md`, Wallet integration (its own key from the same seed)
