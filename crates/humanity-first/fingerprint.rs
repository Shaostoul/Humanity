// Whether a translation is still of today's English: the fingerprint it recorded, as humanity_core::i18n::fingerprint
// makes it. Here because build.rs needs it, and humanity-core has it only in the desktop build.

/// FNV-1a (32 bits) over the UTF-8 bytes, folded to 24 bits, as six hex digits.
pub fn of(english: &str) -> String {
    let h = english.bytes().fold(0x811c_9dc5_u32, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193));
    format!("{:06x}", (h >> 24) ^ (h & 0x00ff_ffff))
}
