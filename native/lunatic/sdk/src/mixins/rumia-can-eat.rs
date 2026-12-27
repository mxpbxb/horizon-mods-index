// SPDX-License-Identifier: GPL-3.0-or-later
fn allow_raw_meat(game: &Game<'_>, stack: Option<&ItemStack>, can_eat: &mut Option<bool>) {
    if stack
        .and_then(|stack| crate::game::lunatic_rumia::meal(game, stack))
        .is_some_and(|meal| meal.raw())
    {
        *can_eat = Some(true);
    }
}
