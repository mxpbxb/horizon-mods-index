// SPDX-License-Identifier: GPL-3.0-or-later
fn hook(game: &mut crate::game::Game<'_>, level: mod_api::LevelRef) {
    crate::game::lunatic_chisel::tick_trails(game, level);
}
