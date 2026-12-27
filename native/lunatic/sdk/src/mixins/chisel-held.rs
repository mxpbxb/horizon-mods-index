// SPDX-License-Identifier: GPL-3.0-or-later
fn hook(
    game: &mut Game<'_>,
    hit: &crate::game::Hit,
    hand: Hand,
    stack: Option<&ItemStack>,
    phase: UsePhase,
) -> std::ops::ControlFlow<Option<mod_api::InteractionResult>> {
    use crate::game::lunatic_chisel::{Chisel as _, ITEM, Source};
    use mod_api::InteractionResult;
    use std::ops::ControlFlow;

    if phase != UsePhase::ItemAfterBlock
        || !stack.is_some_and(|stack| stack.item.as_ref() == ITEM)
    {
        return ControlFlow::Continue(());
    }
    let hand = match hand {
        Hand::Main => mod_api::Hand::Main,
        Hand::Off => mod_api::Hand::Off,
    };
    let used = game.remote.is_some() || game.use_chisel(*hit, Source::Held(hand));
    ControlFlow::Break(Some(if used {
        InteractionResult::SuccessServer
    } else {
        InteractionResult::Fail
    }))
}
