use super::{
    Game, Hit, ItemStack, Mob, ParticleOptions, SceneCollisions, Text, Variant, Vec3,
    broom_sdk_rules::{Hover, repair},
};
use horizon_client::join_seq::JoinSeq;
use mod_lunatic::broom_move::{self, HoverMove};
use std::{
    cell::RefCell,
    collections::HashMap,
    time::{Duration, Instant},
};

const WORKBENCH: &str = "horizon_magic_brooms:broom_workbench";

fn bench_position([x, y, z]: [i32; 3]) -> Vec3 {
    Vec3::new(f64::from(x) + 0.5, f64::from(y) + 0.875, f64::from(z) + 0.5)
}

fn stored_on_bench(broom: &Mob) -> Option<[i32; 3]> {
    if !broom.no_gravity || Variant::of(&broom.kind.id).is_none() {
        return None;
    }
    let p = broom.position;
    let anchor = [p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32];
    (p.subtract(bench_position(anchor)).length_squared() < 0.01).then_some(anchor)
}

pub(in crate::game) fn use_bench(game: &mut Game<'_>, hit: &Hit) -> bool {
    let [x, y, z] = hit.pos;
    let Some(state) = game.pack.assets.registry.state(game.world.block(x, y, z)) else {
        return false;
    };
    if state.name != WORKBENCH {
        return false;
    }
    let empty = state
        .properties
        .get("stage")
        .is_none_or(|stage| stage == "empty");
    if let Some(index) = game.mobs.iter().position(|broom| {
        broom.alive() && !broom.removed && stored_on_bench(broom) == Some(hit.pos)
    }) {
        use_bench_broom(game, index);
        return true;
    }
    if let Some(stack) = game
        .held()
        .filter(|stack| Variant::of(&stack.item).is_some())
        .cloned()
    {
        let at = bench_position(hit.pos);
        if !empty {
            game.broom_notice("Finish assembling the broom before placing another.");
        } else if !game.broom_space(at, 0.45) || !game.place_broom_at(stack, at, true) {
            game.broom_notice("The broom could not be placed.");
        }
        return true;
    }
    if game.broom_mastery() == 0 {
        game.broom_notice("Requires Broom Mastery");
        return true;
    }
    false
}

pub(in crate::game) fn use_bench_broom(game: &mut Game<'_>, index: usize) -> bool {
    let broom = &game.mobs[index];
    if stored_on_bench(broom).is_none() {
        return false;
    }
    if !broom.alive() || broom.removed || broom.rider.is_some() || game.ridden_by_guest(broom.id) {
        return true;
    }
    let Some(held) = game.held() else {
        game.recover_magic_broom(index);
        return true;
    };
    let (color, sound) = if held.item.as_ref() == "minecraft:hay_block" {
        ([1.0, 0.76, 0.26], "minecraft:block.grass.place")
    } else if game.items().item_in_tag("minecraft:logs", &held.item) {
        ([0.79, 0.58, 0.37], "minecraft:block.wood.place")
    } else {
        game.broom_notice(
            "Use a log or hay bale to repair the broom, or an empty hand to collect it.",
        );
        return true;
    };
    let mastery = game.broom_mastery();
    if mastery < 3 {
        game.broom_notice("Requires Broom Mastery III.");
        return true;
    }
    let mut stack = broom_stack(broom);
    let max = game.items().stack_max_damage(&stack);
    let Some((damage, percent)) = repair(stack.damage, max, mastery) else {
        game.broom_notice("Broom Repair: 100/100");
        return true;
    };
    let at = broom.center();
    stack.damage = damage;
    game.mobs[index].extra.set_main_hand_stack(Some(stack));
    game.consume_held();
    let options = ParticleOptions::dust(color, 0.9);
    let spread = [0.23, 0.18, 0.23];
    let speed = 0.025;
    if game.serving.is_none() && game.options.dedicated.is_none() {
        game.particles
            .send_particles(&options, at, spread, speed, 16);
    }
    game.lan_send_particles(crate::game::lan_particles::QueuedParticle {
        dimension: game.dim.id(),
        options,
        state: None,
        at,
        spread,
        speed: [speed; 3],
        count: 16,
        randomization: 0,
    });
    game.broom_sound(at, sound, 1.05);
    game.broom_notice(&format!("Broom Repair: {percent}/100"));
    game.swing_arm();
    true
}

fn broom_stack(broom: &Mob) -> ItemStack {
    broom
        .extra
        .main_hand_stack()
        .cloned()
        .unwrap_or_else(|| ItemStack::new(&broom.kind.id, 1))
}

struct RideHover {
    rider: u128,
    seen: Instant,
    hover: Hover,
}

thread_local! {
    static RIDES: RefCell<HashMap<JoinSeq, RideHover>> = RefCell::new(HashMap::new());
}

pub(in crate::game) fn reset_hover(game: &Game<'_>, vehicle: u32) {
    if let Some(mob) = game
        .mobs
        .iter()
        .find(|mob| mob.id == vehicle && Variant::of(&mob.kind.id).is_some())
    {
        RIDES.with_borrow_mut(|rides| rides.remove(&mob.join));
    }
}

pub(in crate::game) fn hover_input(game: &mut Game<'_>, index: usize, sprinting: bool) {
    let broom = &game.mobs[index];
    if game.remote.is_some() || Variant::of(&broom.kind.id).is_none() {
        return;
    }
    let join = broom.join;
    let Some(flight) = broom
        .extra
        .broom_flight
        .as_ref()
        .filter(|flight| flight.mastery >= 3 && flight.stall_ticks.is_none())
    else {
        RIDES.with_borrow_mut(|rides| rides.remove(&join));
        return;
    };
    let now = Instant::now();
    let mode = RIDES.with_borrow_mut(|rides| {
        let rider = flight.rider;
        if rides.get(&join).is_none_or(|ride| ride.rider != rider) {
            // Reap rides of removed entities and worlds without scanning on ordinary input.
            rides.retain(|_, ride| now.duration_since(ride.seen) < Duration::from_secs(10));
            rides.insert(
                join,
                RideHover {
                    rider,
                    seen: now,
                    hover: Hover::new(sprinting),
                },
            );
        }
        let ride = rides.get_mut(&join)?;
        ride.seen = now;
        ride.hover.input(flight.mastery, sprinting, now)
    });
    if let Some(enabled) = mode {
        game.send_overlay_message(Text::literal(if enabled {
            "Hover mode enabled"
        } else {
            "Hover mode disabled"
        }));
        let rider = game.native_acting_id();
        if let Some(player) = game.player(rider) {
            game.player_play_sound(
                player,
                "minecraft:entity.breeze.idle_air",
                mod_api::SoundSource::Master,
                1.0,
                1.0,
            );
        }
    }
}

pub(in crate::game) fn before_tick(game: &mut Game<'_>, entity: u32) -> bool {
    let Some(index) = game
        .mobs
        .iter()
        .position(|mob| mob.id == entity && mob.alive() && !mob.removed)
    else {
        return false;
    };
    let mob = &game.mobs[index];
    if let Some([x, y, z]) = stored_on_bench(mob) {
        if game.world.loaded(x, z)
            && !game
                .pack
                .assets
                .registry
                .state(game.world.block(x, y, z))
                .is_some_and(|state| state.name == WORKBENCH)
        {
            let stack = broom_stack(mob);
            let p = mob.position;
            game.mobs[index].removed = true;
            game.spawn_item(stack, [p.x, p.y, p.z], [0.0, 0.12, 0.0], 10);
        }
        return true;
    }
    if let Some(motion) = hover_motion(game, mob) {
        broom_move::prepare(entity, motion);
    }
    false
}

fn hover_motion(game: &Game<'_>, mob: &Mob) -> Option<HoverMove> {
    let (rider, flight) = mob
        .rider
        .zip(mob.extra.broom_flight.as_ref())
        .filter(|(_, flight)| flight.mastery >= 3 && flight.stall_ticks.is_none())?;
    let brake = RIDES.with_borrow_mut(|rides| {
        let ride = rides
            .get_mut(&mob.join)
            .filter(|ride| ride.rider == flight.rider)?;
        ride.hover.brake(Instant::now())
    })?;
    let mut wanted = mob.velocity.scale(brake);
    let mut yaw = mob.yaw;
    let mut head_pitch = mob.head_pitch;
    if wanted.length_squared() > 0.0 {
        let turn = (rider.yaw - yaw + 180.0).rem_euclid(360.0) - 180.0;
        yaw += turn.clamp(-14.0, 14.0);
        head_pitch += (rider.pitch * 0.22 - wanted.y as f32 * 34.0 - head_pitch) * 0.2;

        // The move hook still runs the broom's normal collision. Check the rider's
        // extra clearance for the replacement delta as the stock broom tick does.
        let bounds = mob.bounds();
        let hi = bounds.max_position();
        let clearance = horizon_core::geometry::Aabb::new(
            bounds.min_position(),
            Vec3::new(hi.x, hi.y + 1.2, hi.z),
        );
        let scene = SceneCollisions {
            world: &game.world,
            binding: game.collision,
            subject: None,
        };
        let safe = scene
            .resolve_in_border_with(
                clearance,
                wanted,
                0.0,
                mob.on_ground,
                Some((game.border.geometry(), [mob.position.x, mob.position.z])),
                &[],
            )
            .unwrap_or(Vec3::ZERO);
        wanted.x = safe.x;
        wanted.z = safe.z;
        if wanted.y > 0.0 {
            wanted.y = safe.y;
        }
    }
    let p = mob.position;
    Some(HoverMove {
        position: [p.x, p.y, p.z],
        delta: [wanted.x, wanted.y, wanted.z],
        yaw,
        head_pitch,
    })
}

pub(in crate::game) fn after_tick(game: &mut Game<'_>, entity: u32) {
    let Some(motion) = broom_move::finish(entity) else {
        return;
    };
    let Some(mob) = game
        .mobs
        .iter_mut()
        .find(|mob| mob.id == entity && mob.alive() && !mob.removed)
    else {
        return;
    };
    let p = mob.position;
    let actual = std::array::from_fn::<_, 3, _>(|i| [p.x, p.y, p.z][i] - motion.position[i]);
    let [x, y, z] = std::array::from_fn(|i| {
        if (actual[i] - motion.delta[i]).abs() < 1e-5 {
            motion.delta[i]
        } else {
            0.0
        }
    });
    // The stock flight tick calculated thrust before passing through the move
    // hook. Keep the braked velocity for the next tick, dropping blocked axes.
    mob.velocity = Vec3::new(x, y, z);
    mob.yaw = motion.yaw;
    mob.body_yaw = motion.yaw;
    mob.head_yaw = motion.yaw;
    mob.head_pitch = motion.head_pitch;
    mob.extra.broom_was_ascending = false;
}
