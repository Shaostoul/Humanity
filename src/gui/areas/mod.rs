//! `GuiState`'s areas, one struct per area, each the base service's, the game's or shared
//! (docs/design/base-service.md, prep B: "so a tool window can hold only what its page needs").
//! The design's table sorts every field into one area; `GuiState` holds one field per area.

pub mod calls;
pub mod updates;
pub mod market;
pub mod identity;
pub mod governance;
pub mod profile;
pub mod servers;
pub mod tools;
pub mod chat;
pub mod world;
pub mod build;
pub mod acting;
pub mod world_people;
pub mod homes;
pub mod player;
pub mod world_dev;
pub mod shell;
pub mod prefs;
