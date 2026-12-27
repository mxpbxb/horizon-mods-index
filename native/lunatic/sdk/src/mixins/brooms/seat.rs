// Both actions already use the same entity pick. When the placement-sized
// box clips nearby terrain, check the actual rider at position_rider's seat.
fn seat_clear(clear: bool, game: &Game<'_>, index: usize) -> bool {
    use horizon_client::mobs::riders;
    if clear || !game.on("lunatic") {
        return clear;
    }
    let Some(player) = &game.player else {
        return false;
    };
    let broom = &game.mobs[index];
    let seat = riders::seat(
        riders::passenger_attachment(broom),
        0.0,
        broom.position,
        broom.yaw,
    );
    let bounds = player.bounds().move_by(seat.subtract(player.position));
    let mut scene = SceneCollisions {
        world: &game.world,
        binding: game.collision,
        subject: None,
    };
    game.world
        .chunks
        .contains_key(&((seat.x.floor() as i32) >> 4, (seat.z.floor() as i32) >> 4))
        && no_collision_empty(&mut scene, bounds)
}
