fn carry_travel_food(allowed: bool, game: &mut Game<'_>, conn: u32) -> bool {
    if allowed && let Some(host) = game.lan.as_mut() {
        host.hub.update_guest(conn, lunatic_travel_food::capture);
    }
    allowed
}
