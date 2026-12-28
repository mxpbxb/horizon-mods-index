// The vanilla reset mutates entity flags but does not schedule their chunks for saving.
fn save_spikes(game: &mut Game<'_>) {
    for c in &game.crystals {
        if c.invulnerable || c.beam.is_some() {
            game.world.modified.insert((
                c.position.x.floor() as i32 >> 4,
                c.position.z.floor() as i32 >> 4,
            ));
        }
    }
}
