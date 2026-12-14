// canonical-cbor.js — byte-exact canonical CBOR encoder (no dependencies).
//
// Must reproduce, byte-for-byte, the Rust encoder in
// crates/humanity-protocol/src/encoding.rs (rules from design/conformance/canonical_cbor_rules.md):
//   - definite-length only
//   - shortest-form integer / length headers
//   - map keys sorted: SHORTER encoded key first, then bytewise-lexicographic
//     (RFC 7049 §3.9 "Canonical CBOR" length-first ordering — NOT the newer
//      bytewise-only deterministic ordering; do not swap libraries that use it)
//   - no floats, no tags, UTF-8 text only
//
// Locked to the Rust impl by the group-object KAT (scripts/group-object-kat.mjs
// ↔ crates/humanity-protocol/src/object.rs::group_object_canonical_kat). If you change the
// encoding, both MUST change or the KAT fails (a web-built signed object would
// then be unverifiable by the relay — DO NOT SHIP).
//
// This is the foundation for ALL web-built signed objects (groups, votes,
// vouches, recovery shares …), not just P2P groups.

const _enc = new TextEncoder();

function _concat(chunks) {
  let len = 0;
  for (const c of chunks) len += c.length;
  const out = new Uint8Array(len);
  let off = 0;
  for (const c of chunks) { out.set(c, off); off += c.length; }
  return out;
}

// Write a CBOR head: major type (0..7) in the top 3 bits + a shortest-form
// argument. Returns the head bytes (1, 2, 3, 5, or 9 bytes).
function _head(major, n) {
  const mt = major << 5;
  if (n < 24) return new Uint8Array([mt | n]);
  if (n < 0x100) return new Uint8Array([mt | 24, n]);
  if (n < 0x10000) return new Uint8Array([mt | 25, (n >> 8) & 0xff, n & 0xff]);
  if (n < 0x100000000) {
    return new Uint8Array([mt | 26, (n >>> 24) & 0xff, (n >>> 16) & 0xff, (n >>> 8) & 0xff, n & 0xff]);
  }
  // 64-bit: use BigInt to avoid precision loss above 2^53.
  const big = BigInt(n);
  const b = new Uint8Array(8);
  for (let i = 7; i >= 0; i--) { b[i] = Number((big >> BigInt((7 - i) * 8)) & 0xffn); }
  return _concat([new Uint8Array([mt | 27]), b]);
}

/** Unsigned integer (major type 0). */
export function cborUint(n) {
  if (typeof n === 'bigint') {
    if (n < 0n) throw new Error('canonical-cbor: negative integers not supported');
    return _headBig(0, n);
  }
  if (!Number.isInteger(n) || n < 0) throw new Error('canonical-cbor: uint must be a non-negative integer');
  return _head(0, n);
}

function _headBig(major, n) {
  const mt = major << 5;
  if (n < 24n) return new Uint8Array([mt | Number(n)]);
  if (n < 0x100n) return new Uint8Array([mt | 24, Number(n)]);
  if (n < 0x10000n) return new Uint8Array([mt | 25, Number((n >> 8n) & 0xffn), Number(n & 0xffn)]);
  if (n < 0x100000000n) {
    return new Uint8Array([mt | 26, Number((n >> 24n) & 0xffn), Number((n >> 16n) & 0xffn), Number((n >> 8n) & 0xffn), Number(n & 0xffn)]);
  }
  const b = new Uint8Array(8);
  for (let i = 7; i >= 0; i--) b[i] = Number((n >> BigInt((7 - i) * 8)) & 0xffn);
  return _concat([new Uint8Array([mt | 27]), b]);
}

/** Text string (major type 3), UTF-8. */
export function cborText(s) {
  const bytes = _enc.encode(s);
  return _concat([_head(3, bytes.length), bytes]);
}

/** Byte string (major type 2). Accepts Uint8Array. */
export function cborBytes(u8) {
  const bytes = u8 instanceof Uint8Array ? u8 : new Uint8Array(u8);
  return _concat([_head(2, bytes.length), bytes]);
}

/** Array (major type 4) of already-encoded item byte-strings. */
export function cborArray(encodedItems) {
  return _concat([_head(4, encodedItems.length), ..._concat0(encodedItems)]);
}

// concat helper that returns an array of the single concatenated chunk (so the
// spread in cborArray/cborMap stays simple).
function _concat0(chunks) { return [_concat(chunks)]; }

/**
 * Map (major type 5) from an array of [encodedKey, encodedValue] pairs.
 * Sorts pairs by canonical key ordering before writing.
 */
export function cborMap(pairs) {
  const sorted = pairs.slice().sort((a, b) => {
    const ka = a[0], kb = b[0];
    if (ka.length !== kb.length) return ka.length - kb.length; // shorter first
    for (let i = 0; i < ka.length; i++) {
      if (ka[i] !== kb[i]) return ka[i] - kb[i];               // then bytewise
    }
    return 0;
  });
  const body = [];
  for (const [k, v] of sorted) { body.push(k, v); }
  return _concat([_head(5, sorted.length), ..._concat0(body)]);
}

/**
 * Encode a Humanity Network Object to canonical CBOR bytes — mirrors
 * crates/humanity-protocol/src/object.rs::Object::to_canonical_bytes.
 *
 * fields:
 *   protocol_version       (number, required)
 *   object_type            (string, required)
 *   space_id               (string | null)
 *   channel_id             (string | null)
 *   author_public_key      (Uint8Array, required)
 *   created_at             (number | null)
 *   references             (string[] of object_id hex; [] if none)
 *   payload_schema_version (number, required)
 *   payload_encoding       (string, required)
 *   payload                (Uint8Array, required)
 *   signature              (Uint8Array, required — zero-filled for signable bytes)
 */
export function encodeObjectCanonical(f) {
  const pairs = [];
  pairs.push([cborText('author_public_key'), cborBytes(f.author_public_key)]);
  if (f.channel_id != null) pairs.push([cborText('channel_id'), cborText(f.channel_id)]);
  if (f.created_at != null) pairs.push([cborText('created_at'), cborUint(f.created_at)]);
  pairs.push([cborText('object_type'), cborText(f.object_type)]);
  pairs.push([cborText('payload'), cborBytes(f.payload)]);
  pairs.push([cborText('payload_encoding'), cborText(f.payload_encoding)]);
  pairs.push([cborText('payload_schema_version'), cborUint(f.payload_schema_version)]);
  pairs.push([cborText('protocol_version'), cborUint(f.protocol_version)]);
  pairs.push([cborText('references'), cborArray((f.references || []).map(cborText))]);
  pairs.push([cborText('signature'), cborBytes(f.signature)]);
  if (f.space_id != null) pairs.push([cborText('space_id'), cborText(f.space_id)]);
  return cborMap(pairs);
}

/* ── The decoder: the one read of signed and stored bytes (BUG-516, BUG-517) ──────────────────
 * The twin of crates/humanity-protocol/src/encoding.rs `from_canonical_bytes`: bytes that are not
 * EXACTLY the canonical encoding of the value they hold are refused (a thrown Error), so the desktop,
 * the relay and the website reading the same signed bytes read the same thing. It is the only decoder:
 * the plain one that read anything (a repeated key, unsorted keys, a float, bytes left over) is gone
 * (BUG-517, 2026-12-13), and so are the floats it read for the Market (an amount is decimal text).
 *   - a repeated map key, at any depth, refused on its own (the plain decoder kept the last; Rust's
 *     plain decode kept the first);
 *   - a map key that is not text;
 *   - a value inside more than STRICT_MAX_NESTING arrays and maps (the same limit as Rust's);
 *   - a float (any width), a tag, an indefinite length, a simple value other than false, true, null;
 *   - text that is not UTF-8 (the decoder is fatal) and a byte-order mark kept as written, not
 *     stripped (a plain TextDecoder strips a leading U+FEFF, which Rust keeps);
 *   - bytes left over or missing;
 *   - and anything whose canonical re-encoding is not, byte for byte, the bytes given: unsorted keys,
 *     a longer integer or length than needed.
 * Values: unsigned and negative integers are numbers (BigInt past 2^53 - 1), byte strings Uint8Array,
 * text strings, arrays, maps objects with no prototype (so a key named `__proto__` is an ordinary key,
 * as in Rust), false, true and null.
 */

const _dec = new TextDecoder('utf-8', { fatal: true, ignoreBOM: true });

function _readHead(bytes, off) {
  const initial = bytes[off];
  const major = initial >> 5;
  const minor = initial & 0x1f;
  let arg, hLen;
  if (minor < 24) { arg = minor; hLen = 1; }
  else if (minor === 24) { arg = bytes[off + 1]; hLen = 2; }
  else if (minor === 25) { arg = (bytes[off + 1] << 8) | bytes[off + 2]; hLen = 3; }
  else if (minor === 26) {
    // u32: multiplication for the top byte so >2^31 doesn't go negative.
    arg = bytes[off + 1] * 0x1000000
        + ((bytes[off + 2] << 16) | (bytes[off + 3] << 8) | bytes[off + 4]);
    hLen = 5;
  } else if (minor === 27) {
    // u64: BigInt, collapsed to a Number when it fits losslessly. (For major 7 this is a float64,
    // which the reader below refuses by its head length.)
    let big = 0n;
    for (let i = 0; i < 8; i++) big = (big << 8n) | BigInt(bytes[off + 1 + i]);
    arg = big <= BigInt(Number.MAX_SAFE_INTEGER) ? Number(big) : big;
    hLen = 9;
  } else {
    throw new Error('canonical-cbor: an indefinite length is not read');
  }
  return [major, arg, hLen];
}

/** The most arrays and maps a read value may sit inside (Rust: STRICT_MAX_NESTING). */
export const STRICT_MAX_NESTING = 16;

function _readAt(bytes, off, nesting) {
  if (nesting > STRICT_MAX_NESTING) throw new Error(`canonical-cbor: nested more than ${STRICT_MAX_NESTING} deep`);
  if (off >= bytes.length) throw new Error('canonical-cbor: the bytes end early');
  const [major, arg, hLen] = _readHead(bytes, off);
  let pos = off + hLen;
  if (pos > bytes.length) throw new Error('canonical-cbor: the bytes end early');
  switch (major) {
    case 0: return [arg, pos];
    case 1: return [typeof arg === 'bigint' ? -1n - arg : -1 - arg, pos];
    case 2: case 3: {
      const len = Number(arg);
      if (pos + len > bytes.length) throw new Error('canonical-cbor: the bytes end early');
      const raw = bytes.subarray(pos, pos + len);
      return [major === 2 ? new Uint8Array(raw) : _dec.decode(raw), pos + len];
    }
    case 4: {
      const out = [];
      for (let i = 0; i < Number(arg); i++) {
        const [item, np] = _readAt(bytes, pos, nesting + 1);
        out.push(item); pos = np;
      }
      return [out, pos];
    }
    case 5: {
      const obj = Object.create(null);
      for (let i = 0; i < Number(arg); i++) {
        const [k, p1] = _readAt(bytes, pos, nesting + 1);
        if (typeof k !== 'string') throw new Error('canonical-cbor: a map key that is not text');
        if (Object.prototype.hasOwnProperty.call(obj, k)) throw new Error(`canonical-cbor: the map key ${JSON.stringify(k)} appears twice`);
        const [v, p2] = _readAt(bytes, p1, nesting + 1);
        obj[k] = v; pos = p2;
      }
      return [obj, pos];
    }
    case 7:
      // Only the one-byte false, true and null: a float of any width, undefined and simple(n) are not.
      if (hLen === 1 && arg === 20) return [false, pos];
      if (hLen === 1 && arg === 21) return [true, pos];
      if (hLen === 1 && arg === 22) return [null, pos];
      throw new Error('canonical-cbor: a float or a simple value other than false, true, null');
    default:
      throw new Error(`canonical-cbor: major type ${major} (a tag) is not read`);
  }
}

// The canonical encoding of a value the decoder gave (Rust: to_canonical_bytes).
function _encodeValue(v) {
  if (v === null) return new Uint8Array([0xf6]);
  if (v === false) return new Uint8Array([0xf4]);
  if (v === true) return new Uint8Array([0xf5]);
  if (typeof v === 'bigint') return v < 0n ? _headBig(1, -1n - v) : _headBig(0, v);
  if (typeof v === 'number') {
    if (!Number.isInteger(v)) throw new Error('canonical-cbor: not a whole number');
    return v < 0 ? _head(1, -1 - v) : _head(0, v);
  }
  if (typeof v === 'string') return cborText(v);
  if (v instanceof Uint8Array) return cborBytes(v);
  if (Array.isArray(v)) return cborArray(v.map(_encodeValue));
  if (typeof v === 'object') return cborMap(Object.keys(v).map((k) => [cborText(k), _encodeValue(v[k])]));
  throw new Error(`canonical-cbor: cannot encode ${typeof v}`);
}

/** Decode bytes that must be exactly the canonical encoding of what they hold; throws otherwise. */
export function decodeCanonicalCbor(bytes) {
  const u8 = bytes instanceof Uint8Array ? bytes : new Uint8Array(bytes);
  const [val, end] = _readAt(u8, 0, 0);
  if (end !== u8.length) throw new Error('canonical-cbor: bytes left over');
  const again = _encodeValue(val);
  if (again.length !== u8.length || again.some((b, i) => b !== u8[i])) {
    throw new Error('canonical-cbor: the bytes are not the canonical encoding of what they hold');
  }
  return val;
}

export const _internal = { _head, _headBig, _concat };
