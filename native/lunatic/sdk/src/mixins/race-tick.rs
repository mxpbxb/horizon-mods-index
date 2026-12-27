// SPDX-License-Identifier: GPL-3.0-or-later
fn tick(game: &mut crate::game::Game<'_>) {
    use crate::game::lunatic_races::GameLunaticRacesExt as _;
    crate::game::lunatic_tooltip_data::sync_hourai_immortality(game);
    game.lunatic_race_tick();
}
