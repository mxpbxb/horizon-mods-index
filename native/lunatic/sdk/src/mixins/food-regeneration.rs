// SPDX-License-Identifier: GPL-3.0-or-later
fn extended_hunger_regeneration(game: &mut Game<'_>) {
    use crate::game::lunatic_orbs::{GameLunaticRuntimeExt as _, player_living};
    use std::{cell::RefCell, collections::HashMap};
    if !game.on("lunatic") || game.remote.is_some() || !game.world.health_rules.natural_regeneration
    {
        return;
    }
    let key = (game.lunatic_world_key(), game.native_acting_id());
    let now = game.world.game_time;
    let Some(player) = game.player.as_mut() else {
        return;
    };
    let food = &mut player.health.food;
    let fast = food.food >= 20 && food.saturation > 0.0;
    let native_fast = food.food >= food.max_food && food.saturation > 0.0;
    let native_slow = food.food >= (food.max_food * 9 + 9) / 10;
    let hurt = !player.health.dead_or_dying()
        && player.health.health() < player.attribute("minecraft:max_health").unwrap_or(20.0) as f32;
    let food = &mut player.health.food;
    thread_local! {
        static TIMERS: RefCell<HashMap<(u64, u128), (i64, u8)>> = RefCell::default();
    }
    if food.max_food <= 20 || food.food < 18 || !hurt || native_fast || (!fast && native_slow) {
        TIMERS.with_borrow_mut(|timers| timers.remove(&key));
        return;
    }
    // In the overlap with vanilla's slow branch, use the faster timer once.
    food.timer = 0;
    let period = if fast { 10 } else { 80 };
    let due = TIMERS.with_borrow_mut(|timers| {
        timers.retain(|_, (last, _)| now.saturating_sub(*last) <= 80);
        let (last, count) = timers.entry(key).or_insert((now, 0));
        if now.saturating_sub(*last) > 1 {
            *count = 0;
        }
        *last = now;
        *count += 1;
        if *count >= period {
            *count = 0;
            true
        } else {
            false
        }
    });
    if due {
        let exhaustion = if fast { food.saturation.min(6.0) } else { 6.0 };
        let amount = if fast { exhaustion / 6.0 } else { 1.0 };
        if let Some(living) = player_living(game, key.1) {
            game.living_heal(living, amount);
            if let Some(player) = game.player.as_mut() {
                player.health.food.add_exhaustion(exhaustion);
            }
        }
    }
}
