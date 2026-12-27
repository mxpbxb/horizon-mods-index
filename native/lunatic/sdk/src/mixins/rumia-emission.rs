// SPDX-License-Identifier: GPL-3.0-or-later
fn emit(
    game: &mut Game<'_>,
    consumable: &ItemConsumable,
    stack: &ItemStack,
    count: i32,
) -> std::ops::ControlFlow<()> {
    if crate::game::lunatic_rumia::meal(game, stack).is_some_and(|meal| meal.raw()) {
        let mut consumable = consumable.clone();
        consumable.sound = "minecraft:entity.fox.eat".into();
        let Ok(()) = consumable.emit(&mut Emitter(game), (), stack.clone(), count);
        std::ops::ControlFlow::Break(())
    } else {
        std::ops::ControlFlow::Continue(())
    }
}
