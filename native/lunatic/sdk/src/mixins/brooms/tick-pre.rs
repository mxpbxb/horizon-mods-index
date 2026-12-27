fn tick_pre(_value: (), game: &mut Game<'_>, entity: u32, kind: &str, canceled: &mut bool) {
    if !*canceled && horizon_client::mobs::magic_brooms::Variant::of(kind).is_some() {
        *canceled = crate::game::magic_brooms::broom_sdk::before_tick(game, entity);
    }
}
