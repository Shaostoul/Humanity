//! The Cheats page's species made from parts (alien invasions rung 6a, 2026-12-23): the page keeps what is typed in its
//! box and asks for another; here is where the parts are, so here the name becomes a sheet
//! (humanity_systems::species).

use humanity_systems::species::{self, Parts};

use crate::engine::state::EngineState;

/// Once a frame: another species when one is asked for, and the sheet of the one the box names, or none.
pub(crate) fn settle(state: &mut EngineState) {
    settle_for(state.data_store.get::<Parts>(species::KEY), &mut state.gui_state.world_dev, rand::random);
}

fn settle_for(parts: Option<&Parts>, page: &mut crate::gui::areas::world_dev::WorldDevArea, code: impl FnOnce() -> u32) {
    let Some(parts) = parts else { return };
    if std::mem::take(&mut page.cheat_species_draw) {
        // Of the family in the box, or the first there is.
        let typed = page.cheat_species.split(':').next().unwrap_or_default().trim();
        if let Some(family) = parts.family(typed).or(parts.families.first()) {
            page.cheat_species = format!("{}:{}", family.id, code());
        }
    }
    // The registries' load empties it (registry_reload.rs `mirror`), so a changed file is seen.
    if page.cheat_species_sheet.as_ref().is_none_or(|(named, _)| *named != page.cheat_species) {
        page.cheat_species_sheet = Some((page.cheat_species.clone(), parts.called(&page.cheat_species)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// THE BOX IS THE SPECIES: "another" fills it with one there is, what is typed is looked up, and a name nobody has
    /// shows no sheet.
    /// RED 2026-12-23: with the sheet kept while the box changes, code 7 for 8.
    #[test]
    fn what_the_box_says_is_the_sheet_that_is_shown() {
        let parts = Parts::load(&humanity_core::storage::data_dir()).expect("the shipped parts read");
        let mut page = crate::gui::areas::world_dev::WorldDevArea::default();
        page.cheat_species_draw = true;
        settle_for(Some(&parts), &mut page, || 7);
        assert_eq!(page.cheat_species, "animal_like:7");
        assert_eq!(page.cheat_species_sheet.clone().unwrap().1, parts.make("animal_like", 7));
        page.cheat_species = " animal_like : 8 ".into();
        settle_for(Some(&parts), &mut page, || unreachable!("nobody asked for another"));
        assert_eq!(page.cheat_species_sheet.clone().unwrap().1, parts.make("animal_like", 8));
        page.cheat_species = "nobody:8".into();
        settle_for(Some(&parts), &mut page, || unreachable!("nobody asked for another"));
        assert_eq!(page.cheat_species_sheet.clone().unwrap().1, None);
    }
}
