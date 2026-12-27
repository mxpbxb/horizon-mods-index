fn mount(game: &Game<'_>, vehicle: u32) {
    crate::game::magic_brooms::broom_sdk::reset_hover(game, vehicle);
}
