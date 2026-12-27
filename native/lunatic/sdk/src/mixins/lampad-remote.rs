// SPDX-License-Identifier: GPL-3.0-or-later
fn hook(
    p: &mut horizon_client::projectiles::Projectile,
    world: &dyn horizon_client::projectiles::ProjectileWorld,
) -> std::ops::ControlFlow<bool> {
    if crate::game::lunatic_gourd_motion::ours(p) {
        p.set_old_pos_and_rot();p.age=p.age.saturating_add(1);
        // Server snapshots own all phases and positions; extrapolate at most one tick.
        super::lunatic_gourd::predict(p,world);
        return std::ops::ControlFlow::Break(true);
    }
    if crate::game::lunatic_yuuka_flight::ours(p) {
        p.set_old_pos_and_rot();
        p.position = p.position.add_vector(p.velocity);
        return std::ops::ControlFlow::Break(true);
    }
    let star = p.kind.id().starts_with("lunatic:lampad_star_");
    if !star && !p.kind.id().starts_with("lunatic:lampad_flag_") {
        return std::ops::ControlFlow::Continue(());
    }
    // The server is done with a star or flag well inside 5 seconds; a copy still here then missed
    // its removal, so it is put out of sight below the world.
    if p.age >= 100 {
        p.set_old_pos_and_rot();
        p.position = horizon_core::geometry::Vec3::new(p.position.x, -4096.0, p.position.z);
        p.velocity = horizon_core::geometry::Vec3::ZERO;
        return std::ops::ControlFlow::Break(true);
    }
    if !star {
        return std::ops::ControlFlow::Continue(());
    }
    // The server owns the accelerating curve and sends its velocity. Replaying
    // the absolute curve from a client-local origin/age fights position updates.
    // Extrapolate instead; previous/current retain normal per-frame interpolation.
    p.set_old_pos_and_rot();
    p.age = p.age.saturating_add(1);
    let next = p.position.add_vector(p.velocity);
    if let Some((at, _, _)) = world.clip(p.position, next) {
        p.position = at;
        p.velocity = horizon_core::geometry::Vec3::ZERO;
    } else {
        p.position = next;
    }
    // Hits, lifetime, damage and removal remain authoritative on the server.
    std::ops::ControlFlow::Break(true)
}
