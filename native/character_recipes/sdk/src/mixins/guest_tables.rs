// Each tick, a guest's open crafting table shows that guest's own recipe, which the game made
// again after a click without knowing whose it is.
fn character_recipes_guest_tables(game: &mut Game<'_>) {
    let guests: Vec<(u32, u128)> = match game.lan.as_ref() {
        Some(host) => host
            .hub
            .guests
            .iter()
            .filter(|g| g.placed)
            .map(|g| (g.conn, g.uuid))
            .collect(),
        None => return,
    };
    for (conn, uuid) in guests {
        let table: Option<(Option<ItemStack>, Vec<Option<ItemStack>>)> = game
            .lan
            .as_ref()
            .and_then(|host| host.menus.get(&conn))
            .and_then(|p| p.crafting.table.as_ref())
            .map(|(_, _, menu, _)| {
                (
                    menu.slot(0).cloned(),
                    (1..10).map(|s| menu.slot(s).cloned()).collect(),
                )
            });
        let Some((shown, grid)) = table else { continue };
        let who = game
            .character_for(uuid)
            .map(|c| (c.id.clone(), c.race.clone()));
        let character = who.as_ref().map(|w| w.0.as_str());
        let race = who.as_ref().map_or("", |w| w.1.as_str());
        let Some(made) = crate::game::character_discounts::chosen(game, &grid, 3, character, race)
        else {
            continue;
        };
        let wanted = Some(made.1);
        if wanted == shown {
            continue;
        }
        let env_menu = game
            .lan
            .as_mut()
            .and_then(|host| host.menus.get_mut(&conn))
            .and_then(|p| p.crafting.table.take());
        let Some((window, state, mut menu, pos)) = env_menu else {
            continue;
        };
        menu.set_slot(&game.menu_env(), 0, wanted);
        if let Some(play) = game.lan.as_mut().and_then(|host| host.menus.get_mut(&conn)) {
            *play.crafting.table = Some((window, state, menu, pos));
        }
        game.lan_send_table_content(conn);
    }
}
