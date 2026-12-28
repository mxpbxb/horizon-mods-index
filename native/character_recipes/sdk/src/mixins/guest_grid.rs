// A guest's inventory grid makes that guest's own recipe; the rest as the game does it.
fn character_recipes_guest_grid(game: &mut Game<'_>, conn: u32) -> ::core::ops::ControlFlow<()> {
    let Some(g) = game
        .lan
        .as_ref()
        .and_then(|host| host.hub.guest(conn).filter(|g| g.placed))
    else {
        return ::core::ops::ControlFlow::Continue(());
    };
    let uuid = g.uuid;
    let name = g.name.clone();
    let grid: Vec<Option<ItemStack>> = g.craft_grid.iter().take(4).cloned().collect();
    let who = game
        .character_for(uuid)
        .map(|c| (c.id.clone(), c.race.clone()));
    let character = who.as_ref().map(|w| w.0.as_str());
    let race = who.as_ref().map_or("", |w| w.1.as_str());
    let Some(made) = crate::game::character_discounts::chosen(game, &grid, 2, character, race)
    else {
        return ::core::ops::ControlFlow::Continue(());
    };
    let mut result = Some(made.1);
    if mod_api::__private::listened(mod_api::HookId::PrepareItemCraft) {
        game.native_prepare_item_craft(uuid, &name, None, &mut result);
    }
    let Some(host) = game.lan.as_mut() else {
        return ::core::ops::ControlFlow::Break(());
    };
    if host
        .hub
        .update_guest(conn, |g| g.craft_result.clone_from(&result))
        .is_none()
    {
        return ::core::ops::ControlFlow::Break(());
    }
    let menu = host
        .menus
        .get_mut(&conn)
        .and_then(|p| p.crafting.inventory.take());
    if let Some(mut menu) = menu {
        menu.set_slot(&game.menu_env(), 0, result);
        if let Some(play) = game.lan.as_mut().and_then(|host| host.menus.get_mut(&conn)) {
            *play.crafting.inventory = Some(menu);
        }
    }
    ::core::ops::ControlFlow::Break(())
}
