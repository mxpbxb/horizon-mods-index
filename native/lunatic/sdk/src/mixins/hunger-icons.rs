// SPDX-License-Identifier: GPL-3.0-or-later
fn hunger_icons(game: &mut Game<'_>) {
    if !game.on("lunatic") {
        return;
    }
    let vanilla = crate::game::lunatic_tooltip_data::vanilla_hunger(game);
    let sprites = &mut game.gui.atlas.sprites;
    for (key, custom, backup) in [
        (
            "gui/sprites/hud/food_empty",
            "lunatic:gui/sprites/hud/food_empty",
            "lunatic:original/food_empty",
        ),
        (
            "gui/sprites/hud/food_half",
            "lunatic:gui/sprites/hud/food_half",
            "lunatic:original/food_half",
        ),
        (
            "gui/sprites/hud/food_full",
            "lunatic:gui/sprites/hud/food_full",
            "lunatic:original/food_full",
        ),
        (
            "gui/sprites/hud/food_empty_hunger",
            "lunatic:gui/sprites/hud/food_empty_hunger",
            "lunatic:original/food_empty_hunger",
        ),
        (
            "gui/sprites/hud/food_half_hunger",
            "lunatic:gui/sprites/hud/food_half_hunger",
            "lunatic:original/food_half_hunger",
        ),
        (
            "gui/sprites/hud/food_full_hunger",
            "lunatic:gui/sprites/hud/food_full_hunger",
            "lunatic:original/food_full_hunger",
        ),
    ] {
        if let Some(original) = sprites.get(key).copied() {
            if !sprites.contains_key(backup) {
                sprites.insert(backup.into(), original);
            }
            if let Some(replacement) = sprites.get(if vanilla { backup } else { custom }).copied()
                && let Some(slot) = sprites.get_mut(key)
            {
                *slot = replacement;
            }
        }
    }
}
