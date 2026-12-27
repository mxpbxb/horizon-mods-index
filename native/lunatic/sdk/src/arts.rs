//! Three more characters' spells on the Magic page, as asked for:
//! - Satori's Third Eye Sight: for a while she sees chests and mobs within 100 blocks and ores
//!   within 20, through walls. The server puts [`SIGHT_OPEN`] on her; [`crate::sight`] draws it.
//! - Yukari's Gap Pearl: free, on a short recharge. No arc: it flies straight where she looks, far.
//!   A mob in the way swaps places with her; otherwise she lands where it hits.
//! - Jo'on's Spend Wealth: her wealth levels come only from spending. Each cast spends what she
//!   carries for as many more levels as she can pay (up to five), and every level wears off a
//!   minute after the last cast. Only plain vanilla things, compressed blocks and Kappa Tech's
//!   alloys and upgrades can be spent: never dolls, other modded things, worn or held gear. Small
//!   change (dirt and the like) only once she carries enough of it ([`crate::value::COUNTS_FROM`]).
//!
//! Casting puts the spell's marker effect on the caster; [`crate::abilities`] sees it and calls
//! [`cast`] once.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

use mod_api::{ClipBlock, ClipFluid, PlayerRef, ServerHost};

pub const SIGHT_SPELL: &str = "lunatic:third_eye_sight";
pub const PEARL_SPELL: &str = "lunatic:gap_pearl";
pub const WEALTH_SPELL: &str = "lunatic:spend_wealth";
pub const SPELLS: [&str; 7] = [SIGHT_SPELL, PEARL_SPELL, WEALTH_SPELL, LEAP_SPELL, SHIELD_SPELL, JIANG_SHI_SPELL, FREEZE_SPELL];

/// Cirno's Freezing Danmaku: Touhou Items fires it and freezes what it hits, on [`FREEZE_FIRE_TAG`].
pub const FREEZE_SPELL: &str = "lunatic:freezing_danmaku";
pub const FREEZE_FIRE_TAG: &str = "thkaguyamod.cirno_fire";

/// Seiga's Jiang Shi Danmaku: Touhou Items fires it, pays for it and raises the jiang shi when it
/// sees [`JIANG_SHI_FIRE_TAG`].
pub const JIANG_SHI_SPELL: &str = "lunatic:jiang_shi_danmaku";
pub const JIANG_SHI_FIRE_TAG: &str = "thkaguyamod.seiga_fire";

/// Momiji's Wolf Shield: asks Gensokyo Flight for it with [`SHIELD_ASK_TAG`]; Flight pays its PE
/// and holds it.
pub const SHIELD_SPELL: &str = "lunatic:wolf_shield";
pub const SHIELD_ASK_TAG: &str = "gensokyo_flight.wolf_shield";

/// The rabbits' charged leap, on or off: off while the player has [`LEAP_OFF_TAG`] (Gensokyo
/// Flight reads it).
pub const LEAP_SPELL: &str = "lunatic:charged_leap";
pub const LEAP_OFF_TAG: &str = "gensokyo_flight.leap_off";

/// On Satori while she sees: the client draws what she sees while she has it.
pub const SIGHT_OPEN: &str = "lunatic:third_eye_open";
pub const SATORI: &str = "lunatic:komeiji_satori";
pub const YUKARI: &str = "lunatic:yakumo_yukari";
pub const JOON: &str = "lunatic:yorigami_joon";

/// How long she sees and the recharge from the cast, in ticks; an awake heart sees longer and
/// recharges sooner.
pub const SIGHT_TICKS: i32 = 30 * 20;
pub const SIGHT_RECHARGE: u64 = 90 * 20;
pub const AWAKE_SIGHT_TICKS: i32 = 45 * 20;

/// The pearl's reach in blocks and its recharge in ticks.
pub const PEARL_RANGE: f64 = 96.0;
pub const AWAKE_PEARL_RANGE: f64 = 128.0;
pub const PEARL_RECHARGE: u64 = 5 * 20;
pub const AWAKE_PEARL_RECHARGE: u64 = 4 * 20;
/// What the pearl never swaps with.
const NO_SWAP: [&str; 2] = ["minecraft:ender_dragon", "minecraft:armor_stand"];

/// Coins each wealth level costs, in order (an awake heart: a fifth less), how long her levels
/// last after a cast, and the wait between casts, in ticks.
pub const LEVEL_COST: [f32; 5] = [40.0, 100.0, 250.0, 600.0, 1500.0];
pub const AWAKE_COST: f32 = 0.8;
pub const LEVELS: u8 = 5;
pub const POWER_TICKS: i32 = 60 * 20;
pub const AWAKE_POWER_TICKS: i32 = 75 * 20;
pub const WEALTH_RECHARGE: u64 = 10 * 20;
/// The power at each wealth level: (effect, amplifier). Each level also adds luck and melee damage
/// ([`crate::perks`]).
pub const POWER: [&[(&str, i32)]; 5] = [
    &[("minecraft:strength", 0), ("minecraft:speed", 0), ("minecraft:haste", 0)],
    &[("minecraft:strength", 1), ("minecraft:speed", 0), ("minecraft:haste", 1)],
    &[("minecraft:strength", 1), ("minecraft:speed", 1), ("minecraft:haste", 1), ("minecraft:resistance", 0)],
    &[("minecraft:strength", 2), ("minecraft:speed", 1), ("minecraft:haste", 1), ("minecraft:resistance", 0), ("minecraft:regeneration", 0)],
    &[("minecraft:strength", 2), ("minecraft:speed", 2), ("minecraft:haste", 2), ("minecraft:resistance", 1), ("minecraft:regeneration", 1)],
];
/// The modded things she may spend: Kappa Tech's upgrade materials.
pub const SPENDABLE_MODDED: [&str; 13] = [
    "kappa_tech:kappa_alloy", "kappa_tech:upgraded_kappa_alloy", "kappa_tech:giga_kappa_alloy",
    "kappa_tech:basic_pipe_upgrade", "kappa_tech:improved_pipe_upgrade", "kappa_tech:advanced_pipe_upgrade",
    "kappa_tech:ultimate_pipe_upgrade", "kappa_tech:infinity_pipe_upgrade",
    "kappa_tech:wood_to_iron_chest_upgrade", "kappa_tech:iron_to_gold_chest_upgrade", "kappa_tech:gold_to_diamond_chest_upgrade",
    "kappa_tech:diamond_to_obsidian_chest_upgrade", "kappa_tech:netherite_chest_upgrade",
];
/// Gear she never spends, by the end of its id or the whole id.
const GEAR_ENDS: [&str; 14] = [
    "_sword", "_pickaxe", "_axe", "_shovel", "_hoe", "_helmet", "_chestplate", "_leggings", "_boots", "_horse_armor", "bow", "_shulker_box", "_spear", "_head",
];
const GEAR: [&str; 9] = [
    "minecraft:elytra", "minecraft:trident", "minecraft:mace", "minecraft:shield", "minecraft:totem_of_undying", "minecraft:shulker_box",
    "minecraft:turtle_helmet", "minecraft:spyglass", "minecraft:recovery_compass",
];

/// Whether Jo'on may spend `id` (a plain stack, not worn or in her off hand).
pub fn spendable(id: &str) -> bool {
    if SPENDABLE_MODDED.contains(&id) {
        return true;
    }
    (id.starts_with("minecraft:") || id.starts_with("block_variety:compressed_"))
        && !GEAR.contains(&id)
        && !GEAR_ENDS.iter().any(|e| id.ends_with(e))
        && crate::value::worth(id).coins > 0.0
}

/// What the next `n` levels past `from` cost.
pub fn cost(from: u8, n: u8, awake: bool) -> f32 {
    let scale = if awake { AWAKE_COST } else { 1.0 };
    LEVEL_COST.iter().skip(from as usize).take(n as usize).sum::<f32>() * scale
}

/// How many levels past `from` `wealth` coins buy.
pub fn levels_for(wealth: f32, from: u8, awake: bool) -> u8 {
    (0..=LEVELS - from.min(LEVELS)).rev().find(|n| cost(from, *n, awake) <= wealth).unwrap_or(0)
}

/// When each player's spell is ready again (server tick), by (player, spell).
static READY: LazyLock<Mutex<HashMap<(u128, &'static str), u64>>> = LazyLock::new(Default::default);

fn waiting(p: PlayerRef, spell: &'static str, tick: u64) -> Option<u64> {
    let ready = READY.lock().ok()?.get(&(p.uuid(), spell)).copied()?;
    (tick < ready).then(|| (ready - tick).div_ceil(20))
}

fn recharge(p: PlayerRef, spell: &'static str, until: u64) {
    READY.lock().ok().map(|mut r| r.insert((p.uuid(), spell), until));
}

fn sound(host: &mut dyn ServerHost, p: PlayerRef, id: &str, pitch: f32) {
    let e = p.entity();
    if let (Some(level), Some(at)) = (e.level(host), e.position(host)) {
        level.play_sound(host, id, at, mod_api::SoundSource::Players, 1.0, pitch);
    }
}

/// `spell` newly cast by `p`, who plays `character`: what to tell her.
pub fn cast(host: &mut dyn ServerHost, p: PlayerRef, character: Option<&str>, spell: &str, tick: u64) -> String {
    let awake = crate::perks::awake(p.entity().id() as i32);
    match spell {
        FREEZE_SPELL => {
            if character != Some("lunatic:cirno") && !crate::all_mode::is(p.uuid()) {
                return "Only Cirno can cast this".to_owned();
            }
            let _ = p.entity().add_tag(host, FREEZE_FIRE_TAG);
            "Freezing Danmaku!".to_owned()
        }
        JIANG_SHI_SPELL => {
            if character != Some("lunatic:kaku_seiga") && !crate::all_mode::is(p.uuid()) {
                return "Only Seiga can cast this".to_owned();
            }
            let _ = p.entity().add_tag(host, JIANG_SHI_FIRE_TAG);
            "Jiang Shi Danmaku!".to_owned()
        }
        SHIELD_SPELL => {
            let _ = p.entity().add_tag(host, SHIELD_ASK_TAG);
            "Calling the Wolf Shield".to_owned()
        }
        LEAP_SPELL => {
            let entity = p.entity();
            let off = entity.tags(host).unwrap_or_default().iter().any(|t| t == LEAP_OFF_TAG);
            if off {
                let _ = entity.remove_tag(host, LEAP_OFF_TAG);
                "Charged Leap on: hold jump half a second to leap".to_owned()
            } else {
                let _ = entity.add_tag(host, LEAP_OFF_TAG);
                "Charged Leap off: jump is a plain jump".to_owned()
            }
        }
        SIGHT_SPELL => {
            if let Some(left) = waiting(p, SIGHT_SPELL, tick) {
                return format!("Third Eye recharging: {left}s");
            }
            let ticks = if awake { AWAKE_SIGHT_TICKS } else { SIGHT_TICKS };
            let (Some(living), Some(key)) = (host.living(p.entity()), host.effect_key(SIGHT_OPEN)) else { return String::new() };
            living.add_effect(host, &mod_api::ActiveEffect::new(key, ticks, 0, false, true, true));
            let again = if awake { SIGHT_RECHARGE * 4 / 5 } else { SIGHT_RECHARGE };
            recharge(p, SIGHT_SPELL, tick + again);
            sound(host, p, "minecraft:block.beacon.activate", 1.6);
            format!("Third Eye open: chests and mobs within 100, ores within 20, for {}s", ticks / 20)
        }
        PEARL_SPELL => {
            if let Some(left) = waiting(p, PEARL_SPELL, tick) {
                return format!("Gap Pearl recharging: {left}s");
            }
            let text = pearl(host, p, if awake { AWAKE_PEARL_RANGE } else { PEARL_RANGE });
            if text.is_some() {
                recharge(p, PEARL_SPELL, tick + if awake { AWAKE_PEARL_RECHARGE } else { PEARL_RECHARGE });
            }
            text.unwrap_or_else(|| "Nothing in reach".into())
        }
        _ => {
            if let Some(left) = waiting(p, WEALTH_SPELL, tick) {
                return format!("Spend Wealth recharging: {left}s");
            }
            let from = crate::perks::wealth_of(p.uuid());
            if from >= LEVELS {
                return format!("Wealth level {LEVELS}: the most there is");
            }
            let (bought, spent) = spend(host, p, from, awake);
            if bought == 0 {
                return format!("Not enough to spend: level {} costs {:.0} coins of valuables", from + 1, cost(from, 1, awake));
            }
            let level = from + bought;
            let ticks = if awake { AWAKE_POWER_TICKS } else { POWER_TICKS };
            crate::perks::set_wealth(p.uuid(), level, tick + ticks as u64);
            if let Some(living) = host.living(p.entity()) {
                for (effect, amp) in POWER[level as usize - 1] {
                    if let Some(key) = host.effect_key(effect) {
                        living.add_effect(host, &mod_api::ActiveEffect::new(key, ticks, *amp, false, true, true));
                    }
                }
            }
            recharge(p, WEALTH_SPELL, tick + WEALTH_RECHARGE);
            sound(host, p, "minecraft:entity.player.levelup", 0.8);
            format!("Spent {spent:.0} coins: wealth level {level} for {}s", ticks / 20)
        }
    }
}

pub fn look(yaw: f32, pitch: f32) -> [f64; 3] {
    let (yaw, pitch) = (f64::from(yaw).to_radians(), f64::from(pitch).to_radians());
    [-yaw.sin() * pitch.cos(), -pitch.sin(), yaw.cos() * pitch.cos()]
}

fn along(from: [f64; 3], d: [f64; 3], t: f64) -> [f64; 3] {
    [from[0] + d[0] * t, from[1] + d[1] * t, from[2] + d[2] * t]
}

fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// Whether `at` is in `b` grown by `grow` on every side.
pub fn in_box(b: [[f64; 3]; 2], at: [f64; 3], grow: f64) -> bool {
    (0..3).all(|i| at[i] >= b[0][i] - grow && at[i] <= b[1][i] + grow)
}

/// The pearl: a swap with the first mob on the line, or a landing where it hits. `None` when it
/// hits nothing in reach.
fn pearl(host: &mut dyn ServerHost, p: PlayerRef, range: f64) -> Option<String> {
    let me = p.entity();
    let level = me.level(host)?;
    let eye = me.eye_position(host)?;
    let [yaw, pitch] = me.rotation(host)?;
    let d = look(yaw, pitch);
    let hit = level.clip(host, eye, along(eye, d, range), ClipBlock::Collider, ClipFluid::None).filter(|h| !h.miss && !h.world_border);
    let wall = hit.as_ref().map_or(range, |h| distance(eye, h.location));
    let mut t = 1.0;
    while t < wall {
        let at = along(eye, d, t);
        let near = level.entities_in(host, [at[0] - 2.0, at[1] - 2.0, at[2] - 2.0], [at[0] + 2.0, at[1] + 2.0, at[2] + 2.0]).unwrap_or_default();
        for e in near {
            if e.id() == me.id() || host.living(e).is_none() {
                continue;
            }
            let kind = e.kind(host).map(|k| k.id(host)).unwrap_or_default();
            if kind == "minecraft:player" || NO_SWAP.contains(&kind.as_str()) {
                continue;
            }
            let Some(b) = e.bounding_box(host) else { continue };
            if !in_box(b, at, 0.3) {
                continue;
            }
            let (Some(mine), Some(theirs)) = (me.position(host), e.position(host)) else { continue };
            let _ = e.teleport_to(host, mine, None);
            let _ = me.teleport_to(host, theirs, None);
            let _ = me.reset_fall_distance(host);
            level.play_sound(host, "minecraft:entity.enderman.teleport", mine, mod_api::SoundSource::Players, 1.0, 1.2);
            level.play_sound(host, "minecraft:entity.enderman.teleport", theirs, mod_api::SoundSource::Players, 1.0, 0.9);
            return Some("Swapped!".into());
        }
        t += 0.75;
    }
    let hit = hit?;
    let mut to = along(hit.location, d, -0.5);
    match hit.face {
        mod_api::BlockFace::Up => to[1] = hit.location[1],
        mod_api::BlockFace::Down => to[1] = hit.location[1] - 1.9,
        _ => {}
    }
    let from = me.position(host)?;
    let _ = me.teleport_to(host, to, None);
    let _ = me.reset_fall_distance(host);
    level.play_sound(host, "minecraft:entity.enderman.teleport", from, mod_api::SoundSource::Players, 1.0, 1.0);
    level.play_sound(host, "minecraft:entity.enderman.teleport", to, mod_api::SoundSource::Players, 1.0, 1.0);
    Some(format!("Gap! {:.0} blocks", distance(from, to)))
}

/// Takes what the levels past `from` cost from what `p` carries, as many as she can pay, cheapest
/// things first: the levels bought and the coins spent.
fn spend(host: &mut dyn ServerHost, p: PlayerRef, from: u8, awake: bool) -> (u8, f32) {
    let purse = crate::purse::of(host, p);
    let slots = p.inventory_slots(host).unwrap_or_default();
    let mut money: Vec<(u32, mod_api::ItemStack, f32)> = slots
        .into_iter()
        .filter(|(slot, s)| *slot < 36 && s.components().is_none() && !s.is_damaged())
        .filter_map(|(slot, s)| {
            let id = s.item().id(host);
            let worth = crate::value::worth(&id).coins;
            (spendable(&id) && worth > 0.0 && purse.as_ref().is_none_or(|f| f.allows(&id))).then_some((slot, s, worth))
        })
        .collect();
    let mut by: HashMap<String, f32> = HashMap::new();
    for (_, s, w) in &money {
        *by.entry(s.item().id(host)).or_default() += s.count() as f32 * w;
    }
    money.retain(|(_, s, _)| {
        let id = s.item().id(host);
        crate::value::counts_alone(&id) || by.get(&id).is_some_and(|c| *c >= crate::value::COUNTS_FROM)
    });
    money.sort_by(|a, b| a.2.total_cmp(&b.2));
    let wealth: f32 = money.iter().map(|(_, s, w)| s.count() as f32 * w).sum();
    let bought = levels_for(wealth, from, awake);
    let mut owed = cost(from, bought, awake);
    let mut spent = 0.0;
    for (slot, s, worth) in money {
        if owed <= 0.0 {
            break;
        }
        let take = ((owed / worth).ceil() as u32).min(s.count());
        owed -= take as f32 * worth;
        spent += take as f32 * worth;
        let _ = p.set_inventory_slot(host, slot, s.shrink(take));
    }
    (bought, spent)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lots_and_looks() {
        assert_eq!((levels_for(0.0, 0, false), levels_for(39.0, 0, false), levels_for(40.0, 0, false), levels_for(140.0, 0, false), levels_for(99_999.0, 0, false)), (0, 0, 1, 2, 5));
        assert_eq!(levels_for(100.0, 1, false), 1);
        assert_eq!(levels_for(99_999.0, 5, false), 0);
        assert_eq!(cost(0, 1, true), 32.0);
        assert_eq!(POWER.len(), LEVELS as usize);
        assert!(spendable("minecraft:diamond") && spendable("kappa_tech:kappa_alloy") && spendable("minecraft:gold_block"));
        assert!(!spendable("minecraft:diamond_sword") && !spendable("minecraft:elytra") && spendable("minecraft:dirt"));
        assert!(!spendable("alice_dolls:shanghai_doll") && !spendable("thkaguyamod:gohei") && !spendable("kappa_tech:kappa_drive"));
        let d = look(0.0, 0.0);
        assert!((d[2] - 1.0).abs() < 1e-9 && d[0].abs() < 1e-9);
        let down = look(0.0, 90.0);
        assert!((down[1] + 1.0).abs() < 1e-9);
        assert!(in_box([[0.0; 3], [1.0; 3]], [1.2, 0.5, 0.5], 0.3) && !in_box([[0.0; 3], [1.0; 3]], [1.4, 0.5, 0.5], 0.3));
        assert!(SPELLS.iter().all(|s| s.starts_with("lunatic:")));
    }
}
