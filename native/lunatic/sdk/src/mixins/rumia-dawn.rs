// SPDX-License-Identifier: GPL-3.0-or-later
fn rumia_dawn(game: &mut Game<'_>) {
    let vision = crate::game::lunatic_rumia::VISION;
    if !game.world.shape.sky_light {
        if let Some(index) = game
            .potions
            .effects
            .get(vision)
            .and_then(|effect| effect.registry_index)
        {
            game.remove_player_effects(Some(index));
        }
    } else if game.world.day_time.rem_euclid(24000) < 13000
        && let Some(effect) = game
            .potions
            .effects
            .list
            .iter_mut()
            .find(|effect| effect.id == vision && effect.duration == -1)
    {
        effect.duration = 60 * 20;
    }
}
