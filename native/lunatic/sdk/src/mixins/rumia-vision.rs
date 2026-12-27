// SPDX-License-Identifier: GPL-3.0-or-later
fn rumia_vision(game: &Game<'_>) -> std::ops::ControlFlow<Option<f32>> {
    if game
        .potions
        .effects
        .get(crate::game::lunatic_rumia::VISION)
        .is_some()
    {
        std::ops::ControlFlow::Break(Some(1.0))
    } else {
        std::ops::ControlFlow::Continue(())
    }
}
