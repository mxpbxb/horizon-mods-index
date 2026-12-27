fn broom_use_target(
    hit: Option<(usize, f64, [f64; 3])>,
    game: &Game<'_>,
) -> Option<(usize, f64, [f64; 3])> {
    // Prefer the existing target. Only the use action gains this extra margin.
    if hit.is_some_and(|(_, distance, _)| game.before_block(distance)) {
        return hit;
    }
    let Some((eye, direction)) = game.aim() else { return hit };
    let mut best = None;
    for (index, mob) in game.mobs.iter().enumerate() {
        if mob.removed
            || Some(mob.id) == game.riding
            || Some(mob.id) == game.remote_camera_id()
            || !mob.kind.id.starts_with("horizon_magic_brooms:broom_")
        {
            continue;
        }
        let bounds = mob.bounds().inflate(horizon_core::geometry::Vec3::new(0.30, 0.10, 0.30));
        if let Some(distance) = crate::game::ray_box(eye, direction, game.entity_reach, bounds)
            && game.before_block(distance)
            && best.is_none_or(|(_, nearer, _)| distance < nearer)
        {
            let point = horizon_core::geometry::Vec3::new(
                eye[0] + direction[0] * distance,
                eye[1] + direction[1] * distance,
                eye[2] + direction[2] * distance,
            );
            best = Some((index, distance, crate::game::interact_location(point, mob.position)));
        }
    }
    best.or(hit)
}
