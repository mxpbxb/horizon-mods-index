fn tick_listener(game: &Game<'_>, listened: &mut bool) {
    mod_lunatic::broom_move::clear();
    *listened = *listened
        || game
            .mobs
            .iter()
            .any(|mob| horizon_client::mobs::magic_brooms::Variant::of(&mob.kind.id).is_some());
}
