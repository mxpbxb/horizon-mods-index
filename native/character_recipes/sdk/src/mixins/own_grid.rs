// This game's own grid (the inventory's, or a crafting table's) makes its player's own recipe.
fn character_recipes_own_grid(
    game: &Game<'_>,
) -> ::core::ops::ControlFlow<Option<(String, ItemStack)>> {
    let who = match game.lan_acting_uuid {
        Some(uuid) => game.character_for(uuid),
        None => game.character.as_ref(),
    };
    let character = who.map(|c| c.id.as_str());
    let race = who.map_or("", |c| c.race.as_str());
    let n = game.craft_size;
    let grid: Vec<Option<ItemStack>> = (0..n * n).map(|i| game.craft_grid[i].clone()).collect();
    match crate::game::character_discounts::chosen(game, &grid, n, character, race) {
        Some(made) => ::core::ops::ControlFlow::Break(Some(made)),
        None => ::core::ops::ControlFlow::Continue(()),
    }
}
