// SPDX-License-Identifier: GPL-3.0-or-later
fn hook(used: bool, game: &mut Game<'_>, attempt: mod_api::InteractionAttempt) -> bool {
    use crate::game::lunatic_chisel::Chisel as _;
    used || (matches!(attempt, mod_api::InteractionAttempt::Press) && game.head_chisel(true))
}
