fn restore_travel_food(initialized: bool, guest: &mut horizon_client::lan::guest::Guest) -> bool {
    if initialized {
        crate::game::server_travel::lunatic_travel_food::restore(guest);
    }
    initialized
}
