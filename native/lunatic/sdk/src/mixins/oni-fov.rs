// SPDX-License-Identifier: GPL-3.0-or-later
fn fov(
    game: &crate::game::Game<'_>,
    player: &horizon_client::camera::FovPlayer,
    base: f32,
    modifier: &mut f32,
) {
    if !game.on("lunatic") {
        return;
    }
    let oni = game.potions.effects.get("lunatic:oni").is_some();
    let rumia = game.potions.effects.get(crate::game::lunatic_rumia::VISION).is_some();
    if !oni && !rumia {
        return;
    }
    let mut visual = *player;
    if rumia {
        visual.movement_speed /= 1.2;
    }
    // Use half the usual speed FOV effect for Oni.
    if oni {
        visual.movement_speed *= 1.1;
    }
    *modifier += horizon_client::camera::field_of_view_modifier(
        &visual, game.camera_type == horizon_client_render::camera::CameraType::FirstPerson, game.fov_effect_scale(),
    ) - base;
}
