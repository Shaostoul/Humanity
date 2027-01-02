//! Profile and people: one area of `GuiState`, the base service's (docs/design/base-service.md, prep B).
//!
//! Carved VERBATIM out of `GuiState` (src/gui/mod.rs) on 2026-12-15: the fields, their doc comments
//! and their default values are exactly as they were there; code reaches them as
//! `state.profile.<field>`. The area's fields, as the design's sort names them: Profile and people.

#[allow(unused_imports)]
use crate::gui::*;

pub struct ProfileArea {
    /// User display name input.
    pub user_name: String,
    pub profile_name: String,
    pub profile_public_key: String,
    pub profile_section: ProfileSection,
    pub profile_height: String,
    pub profile_weight: String,
    pub profile_eye_color: String,
    pub profile_blood_type: String,
    pub profile_hair_color: String,
    pub profile_hair_length: String,
    pub profile_hair_style: String,
    pub profile_hair_texture: String,
    pub profile_neck: String,
    pub profile_shoulders: String,
    pub profile_chest: String,
    pub profile_waist: String,
    pub profile_hips: String,
    pub profile_thighs: String,
    pub profile_inseam: String,
    pub profile_shoe_size: String,
    pub profile_shirt_size: String,
    pub profile_pants_size: String,
    pub profile_pronouns: String,
    pub profile_location: String,
    pub profile_website: String,
    pub profile_private_notes: String, // kept on this device, encrypted (`private_profile`)
    /// The private sections' file: which identity's it holds, what was last written (`private_profile`).
    pub private_profile: crate::gui::private_profile::Keep,
    pub profile_network_bio: String,
    pub profile_network_avatar: String,
    /// "Choose a picture": its picker, its sending, and how it went (pages/profile_picture.rs).
    pub picture: crate::gui::pages::profile_picture::Choosing,
    /// Whether to appear in the server's public member directory. On sends profile privacy
    /// `directory:"listed"`, off `directory:"unlisted"`; only "listed" lists (BUG-241).
    /// Defaults to unlisted, as every server keeps someone who never chose (2026-11-03; it
    /// defaulted to listed while a server listed everyone); since 2026-10-11 the server's own copy
    /// sets it (pages/own_profile.rs `show`) unless the person changed it since.
    pub profile_directory_listed: bool,
    /// Transient confirmation shown after a "Save to server" click.
    pub profile_network_saved_note: String,
    pub profile_interests: Vec<String>,
    pub profile_interest_input: String,
    pub profile_skills: Vec<(String, f32)>,
    /// Social links and "I'm live" being edited on the Profile page (2026-11-29, BUG-436: until then
    /// a list of platform and address pairs, a streaming address and a LIVE switch kept in memory
    /// only, saved nowhere). Saved with the profile on the server (own_profile.rs).
    pub profile_links: crate::gui::pages::profile_links::LinksEditor,
    /// The links of the person whose profile card is open, as their server sent them
    /// (pages/profile_links.rs `take_viewed`), None until it answers.
    pub viewed_profile_links: Option<crate::gui::pages::profile_links::ViewedLinks>,
    /// Which part the Profile page shows, by its id ("you", "social", "body", ...).
    /// (`profile_section` is the part's own enum, set from this on every draw.)
    pub active_profile_section: String,
    /// The person's own profile copy per server and the saves waiting (pages/own_profile.rs).
    pub own_profile: crate::gui::pages::own_profile::OwnProfile,
    pub privacy_tiers_cache: Vec<crate::gui::pages::privacy::PrivacyTier>, // reuse: site: read again with it off (privacy::tiers_kept)
}

impl Default for ProfileArea {
    fn default() -> Self {
        Self {
            // Nobody is called anything until they say so: the first window's box is empty (it said "Player", in red,
            // until 2027-01-01), and an account brought back takes the name its server knows it by.
            user_name: String::new(),
            profile_name: String::new(),
            profile_public_key: String::new(),
            profile_section: ProfileSection::You,
            profile_height: String::new(),
            profile_weight: String::new(),
            profile_eye_color: String::new(),
            profile_blood_type: String::new(),
            profile_hair_color: String::new(),
            profile_hair_length: String::new(),
            profile_hair_style: String::new(),
            profile_hair_texture: String::new(),
            profile_neck: String::new(),
            profile_shoulders: String::new(),
            profile_chest: String::new(),
            profile_waist: String::new(),
            profile_hips: String::new(),
            profile_thighs: String::new(),
            profile_inseam: String::new(),
            profile_shoe_size: String::new(),
            profile_shirt_size: String::new(),
            profile_pants_size: String::new(),
            profile_pronouns: String::new(),
            profile_location: String::new(),
            profile_website: String::new(),
            profile_private_notes: String::new(),
            private_profile: Default::default(),
            profile_network_bio: String::new(),
            profile_network_avatar: String::new(),
            picture: Default::default(),
            profile_directory_listed: false, // BUG-241: nobody is listed until they choose it
            profile_network_saved_note: String::new(),
            profile_interests: Vec::new(),
            profile_interest_input: String::new(),
            profile_skills: Vec::new(),
            profile_links: Default::default(),
            viewed_profile_links: None,
            active_profile_section: "you".to_string(),
            own_profile: Default::default(),
            privacy_tiers_cache: Vec::new(),
        }
    }
}
