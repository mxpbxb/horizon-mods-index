// SPDX-License-Identifier: GPL-3.0-or-later
fn rumia_duration(
    mut panels: Vec<inventory_effects::EffectPanel<'_>>,
) -> Vec<inventory_effects::EffectPanel<'_>> {
    for panel in &mut panels {
        if panel.effect.id == crate::game::lunatic_rumia::VISION && panel.effect.duration == -1 {
            panel.duration =
                horizon_client::lang::get("effect.lunatic.rumia_until_dawn").to_string();
        }
    }
    panels
}
