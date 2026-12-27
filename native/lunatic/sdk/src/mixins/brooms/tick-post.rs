fn tick_post(game: &mut Game<'_>, entity: u32, kind: &str) {
    if horizon_client::mobs::magic_brooms::Variant::of(kind).is_some() {
        crate::game::magic_brooms::broom_sdk::after_tick(game, entity);
    }
}
