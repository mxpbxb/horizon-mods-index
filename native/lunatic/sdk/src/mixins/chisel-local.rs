// SPDX-License-Identifier: GPL-3.0-or-later
fn hook(used: Result<Option<Hand>>, game: &mut Game<'_>) -> Result<Option<Hand>> {
    crate::game::lunatic_chisel::local_fallback(game, used)
}
