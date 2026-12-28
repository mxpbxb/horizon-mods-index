// Unloaded spikes can miss the reset. Check the exact ritual signature on
// re-entry, never a generic invulnerability flag or an active ritual.
fn restore_spikes(game: &mut Game<'_>) {
    if !game.fight.loaded
        || game.fight.respawn.is_some()
        || game.fight.killed
        || !game.fight.previously_killed
        || !game.dimension_type().has_ender_dragon_fight
        || game.fight.player_scan != 0
    {
        return;
    }
    let mut spikes = None;
    for c in &mut game.crystals {
        if !c.invulnerable || c.beam != Some([0, 128, 0]) || !c.show_bottom {
            continue;
        }
        let p = c.position;
        let layout = spikes.get_or_insert_with(|| {
            horizon_world::worldgen::end_spike::spikes_for_seed(game.level.seed)
        });
        if layout.iter().any(|s| {
            p.x == f64::from(s.center_x) + 0.5
                && p.z == f64::from(s.center_z) + 0.5
                && p.y == f64::from(s.height + 1)
        }) {
            c.invulnerable = false;
            c.beam = None;
            game.world
                .modified
                .insert((p.x.floor() as i32 >> 4, p.z.floor() as i32 >> 4));
        }
    }
}
