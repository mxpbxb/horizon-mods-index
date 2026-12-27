// SPDX-License-Identifier: GPL-3.0-or-later
// Runs with the engine's character sync: tells the server half which character each player is.
fn lunatic_characters(game: &crate::game::Game<'_>) {
    for uuid in mod_lunatic::characters::wanted() {
        let character = game.character_for(uuid);
        mod_lunatic::characters::set(uuid, character.map(|c| c.id.clone()));
        mod_lunatic::characters::set_name(uuid, character.map(|c| c.name.clone()));
    }
}
