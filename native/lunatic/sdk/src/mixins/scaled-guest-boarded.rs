fn scale_guest_seat(game: &mut Game<'_>, conn: u32) {
    let Some(guest) = game.lan.as_ref().and_then(|host| host.hub.guest(conn)) else {
        return;
    };
    let Some(vehicle) = guest.vehicle else {
        return;
    };

    let seat = game
        .cushions
        .iter()
        .find(|c| c.id == vehicle)
        .map(|c| c.seat());
    let seat = seat.or_else(|| game.seat(vehicle).map(|s| s.player_seat()));

    let Some(seat) = seat else {
        return;
    };
    let scale = guest.motion.as_ref().map_or(1.0, |motion| motion.scale);
    let offset = 0.6 * (1.0 - f64::from(scale));
    if offset != 0.0
        && let Some(host) = game.lan.as_mut()
    {
        host.hub.update_guest(conn, |guest| guest.position[1] = seat.y + offset);
    }
}
