fn hover_input(game: &mut Game<'_>, keys: Keys) {
    if let Some(index) = game.mount_index() {
        crate::game::magic_brooms::broom_sdk::hover_input(game, index, keys.sprint);
    }
}
