// SPDX-License-Identifier: GPL-3.0-or-later
use mod_api::{ItemStack, LevelRef, ParticleKey, ParticleOptions, Registrar, ServerHost, SoundSource};
use std::sync::OnceLock;

static PARTICLES: OnceLock<(ParticleKey, ParticleKey, ParticleKey)> = OnceLock::new();

pub(crate) fn register(registrar: &mut dyn Registrar) {
    let _ = PARTICLES.set((
        registrar.particle_key("minecraft:item"),
        registrar.particle_key("minecraft:white_smoke"),
        registrar.particle_key("minecraft:dust"),
    ));
}

pub fn break_item(host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3], stack: Option<&ItemStack>) {
    level.play_sound(host, "minecraft:entity.item.break", at, SoundSource::Players, 0.8, 1.0);
    if let (Some(stack), Some(&(key, _, _))) = (stack, PARTICLES.get()) {
        let mut options = ParticleOptions::simple(key);
        options.item_stack = Some(stack.clone());
        let eye = [at[0], at[1] + 1.4, at[2]];
        level.send_particles(host, &options, None, eye, [0.18, 0.15, 0.18], 0.06, 5);
    }
}

pub fn smoke(host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3], count: i32) {
    if let Some(&(_, key, _)) = PARTICLES.get() {
        level.send_particles(host, &ParticleOptions::simple(key), None, at, [0.3, 0.4, 0.3], 0.03, count);
    }
}

pub fn gold(host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3]) {
    if let Some(&(_, _, key)) = PARTICLES.get() {
        let dust = ParticleOptions::dust(key, [1.0, 0.72, 0.13], 0.8);
        level.send_particles(host, &dust, None, at, [0.23, 0.23, 0.23], 0.01, 6);
    }
}
