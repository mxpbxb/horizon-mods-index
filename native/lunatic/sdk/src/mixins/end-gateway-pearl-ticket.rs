fn end_gateway_pearl_ticket(game: &mut Game<'_>) {
    if game.dim != Dim::End {
        return;
    }
    // The gateway records each pearl's new ticket here before streaming its
    // destination. Register the same ticket with the server's tick scheduler.
    let new_tickets: Vec<_> = game.end.tickets.iter()
        .filter_map(|&(chunk, ticks)| (ticks == PORTAL_TICKET).then_some(chunk))
        .collect();
    for chunk in new_tickets {
        game.place_portal_ticket(chunk);
    }
}
