// SPDX-License-Identifier: GPL-3.0-or-later
fn rumia_speed(
    mut modifiers: Vec<(&'static str, &'static str, f64, &'static str)>,
    game: &Game<'_>,
) -> Vec<(&'static str, &'static str, f64, &'static str)> {
    if game
        .potions
        .effects
        .get(crate::game::lunatic_rumia::VISION)
        .is_some()
    {
        modifiers.push((
            "minecraft:movement_speed",
            "lunatic:rumia_night_vision",
            f64::from(0.2_f32),
            "add_multiplied_total",
        ));
    }
    modifiers
}
