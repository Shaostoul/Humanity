//! Near sun cascades: the home and the planet build sites as sun casters.
//!
//! Plan of record: docs/design/sun-cascades.md. Increment 0 is only the
//! fixtures (this file's showcase pin), increment 1 the atlas and the first
//! near cascade.

/// The renderer's sun-cascade state.
#[derive(Default)]
pub struct SunCascades {
    /// Showcase pin over Settings > Planets "Sun shadows" (`sun_shadows`
    /// "0" / "1" / "auto"): `None` follows the setting. A pin rather than a
    /// write to the setting, so a rig A/B never changes what the player's
    /// own config says and "auto" can always put it back.
    pub shadows_pin: Option<bool>,
    /// Nobody is anywhere the Sun shines this frame (engine/closed_rooms.rs `nobody_sees_over`).
    pub unseen: bool,
}

impl SunCascades {
    /// Whether the sun shadow maps render this frame: the setting unless a
    /// showcase pin overrides it.
    pub fn shadows_on(&self, setting: bool) -> bool {
        !self.unseen && self.shadows_pin.unwrap_or(setting)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// UNDER THE DECK NO SHADOWS OF THE SUN'S ARE DRAWN, whatever the setting, and up in the open they are as set.
    /// Seen red on 2027-01-02: with the shadows on although nobody sees them.
    #[test]
    fn sun_shadows_are_not_drawn_where_nobody_sees_them() {
        let with = |shadows_pin, unseen| SunCascades { shadows_pin, unseen };
        assert!(with(None, false).shadows_on(true) && with(Some(true), false).shadows_on(false));
        assert!(!with(None, true).shadows_on(true) && !with(Some(true), true).shadows_on(true));
        assert!(!with(None, false).shadows_on(false));
    }
}
