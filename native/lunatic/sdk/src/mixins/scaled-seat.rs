fn scaled_seat(mut at: horizon_core::geometry::Vec3, game: &Game<'_>) -> horizon_core::geometry::Vec3 {
    if let Some(player) = &game.player {
        at.y += 0.6 * (1.0 - f64::from(player.scale));
    }
    at
}
