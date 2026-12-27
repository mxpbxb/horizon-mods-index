//! Satori's Third Eye Sight, drawn on her own screen: while she has [`crate::arts::SIGHT_OPEN`],
//! boxes through walls round chests (and barrels, shulker boxes) within [`CHEST_REACH`] blocks
//! across and [`CHEST_UP`] up or down, mobs within [`MOB_REACH`], and ores within [`ORE_REACH`].
//! Blocks are looked through a slice each tick, so a full look takes a few seconds and then
//! starts again; what was found stays drawn until the next look finishes.

use std::sync::Mutex;

use mod_api::{ClientHost, WorldDepth, WorldDrawContext, WorldLine};

pub const CHEST_REACH: i32 = 100;
pub const CHEST_UP: i32 = 40;
pub const MOB_REACH: f64 = 100.0;
pub const ORE_REACH: i32 = 20;
/// Blocks looked at each tick, for chests and for ores.
const CHEST_EACH_TICK: usize = 40_000;
const ORE_EACH_TICK: usize = 15_000;
/// At most this many of each are drawn.
const MOST: usize = 300;

const CHEST: u32 = 0xFFFF_C030;
const MOB: u32 = 0xFFFF_4040;

#[derive(Default)]
struct Look {
    centre: [i32; 3],
    next: usize,
    found: Vec<([i32; 3], u32)>,
    shown: Vec<([i32; 3], u32)>,
}

#[derive(Default)]
struct Sight {
    on: bool,
    dimension: String,
    chests: Look,
    ores: Look,
}

static SIGHT: Mutex<Option<Sight>> = Mutex::new(None);

/// What colour an ore is boxed in, if `id` is one.
pub fn ore_colour(id: &str) -> Option<u32> {
    let path = id.rsplit(':').next().unwrap_or(id);
    if path == "ancient_debris" {
        return Some(0xFF8A_4A3A);
    }
    if !(path.ends_with("_ore") || path.contains("_ore_")) {
        return None;
    }
    let by = [
        ("diamond", 0xFF40_F0F0),
        ("emerald", 0xFF30_E050),
        ("gold", 0xFFFF_E040),
        ("iron", 0xFFE0_B090),
        ("copper", 0xFFE0_7030),
        ("redstone", 0xFFFF_2020),
        ("lapis", 0xFF30_50FF),
        ("coal", 0xFF50_5050),
        ("quartz", 0xFFF0_F0F0),
    ];
    Some(by.iter().find(|(k, _)| path.contains(k)).map_or(0xFFE0_40E0, |(_, c)| *c))
}

pub fn is_chest(id: &str) -> bool {
    let path = id.rsplit(':').next().unwrap_or(id);
    path.ends_with("chest") || path == "barrel" || path.ends_with("shulker_box")
}

/// The `i`th block of a cube `reach` across each way (and `up` up and down) round `c`.
pub fn nth(c: [i32; 3], reach: i32, up: i32, i: usize) -> Option<[i32; 3]> {
    let side = (2 * reach + 1) as usize;
    let tall = (2 * up + 1) as usize;
    if i >= side * side * tall {
        return None;
    }
    let (y, rest) = (i / (side * side), i % (side * side));
    Some([c[0] - reach + (rest % side) as i32, c[1] - up + y as i32, c[2] - reach + (rest / side) as i32])
}

fn step(host: &dyn ClientHost, level: mod_api::LevelRef, look: &mut Look, at: [i32; 3], reach: i32, up: i32, each: usize, what: fn(&str) -> Option<u32>) {
    for _ in 0..each {
        let Some(pos) = nth(look.centre, reach, up, look.next) else {
            look.shown = std::mem::take(&mut look.found);
            look.centre = at;
            look.next = 0;
            return;
        };
        look.next += 1;
        if let Some(block) = level.block(host, pos)
            && let Some(colour) = what(&block.id(host))
            && look.found.len() < MOST
        {
            look.found.push((pos, colour));
        }
    }
}

pub fn client_tick(host: &dyn ClientHost) {
    let Some(me) = host.local_player().map(|p| p.entity()) else { return off() };
    let open = host.effect_key(crate::arts::SIGHT_OPEN).zip(host.living(me)).is_some_and(|(k, l)| l.effect(host, k).is_some());
    if !open {
        return off();
    }
    let (Some(level), Some(at)) = (me.level(host), me.position(host)) else { return };
    let at = at.map(|v| v.floor() as i32);
    let dimension = format!("{level:?}");
    let Ok(mut g) = SIGHT.lock() else { return };
    let s = g.get_or_insert_with(Sight::default);
    if !s.on || s.dimension != dimension {
        *s = Sight { on: true, dimension, ..Sight::default() };
        s.chests.centre = at;
        s.ores.centre = at;
    }
    step(host, level, &mut s.ores, at, ORE_REACH, ORE_REACH, ORE_EACH_TICK, ore_colour);
    step(host, level, &mut s.chests, at, CHEST_REACH, CHEST_UP, CHEST_EACH_TICK, |id| is_chest(id).then_some(CHEST));
}

fn off() {
    if let Ok(mut g) = SIGHT.lock() {
        *g = None;
    }
}

fn cube(lines: &mut Vec<WorldLine>, lo: [f64; 3], hi: [f64; 3], colour: u32) {
    let corner = |i: usize| [0, 1, 2].map(|a| if i >> a & 1 == 1 { hi[a] } else { lo[a] });
    for from in 0..8usize {
        for axis in (0..3).filter(|a| from >> a & 1 == 0) {
            lines.push(WorldLine::new(corner(from), corner(from | 1 << axis), colour, 1.5, WorldDepth::ThroughWalls));
        }
    }
}

pub fn draw(host: &dyn ClientHost, draw: &mut dyn WorldDrawContext) {
    let Ok(g) = SIGHT.lock() else { return };
    let Some(s) = g.as_ref().filter(|s| s.on) else { return };
    let mut lines = Vec::new();
    for look in [&s.chests, &s.ores] {
        let list = if look.shown.is_empty() { &look.found } else { &look.shown };
        for (pos, colour) in list {
            let lo = pos.map(|v| f64::from(v) + 0.02);
            cube(&mut lines, lo, lo.map(|v| v + 0.96), *colour);
        }
    }
    if let Some(me) = host.local_player().map(|p| p.entity())
        && let (Some(level), Some(at)) = (me.level(host), me.position(host))
    {
        let r = MOB_REACH;
        let near = level.entities_in(host, [at[0] - r, at[1] - r, at[2] - r], [at[0] + r, at[1] + r, at[2] + r]).unwrap_or_default();
        for e in near.into_iter().filter(|e| e.id() != me.id()).take(MOST) {
            if host.living(e).is_none() || e.kind(host).is_some_and(|k| matches!(k.id(host).as_str(), "minecraft:player" | "minecraft:armor_stand")) {
                continue;
            }
            if let Some(b) = e.bounding_box(host) {
                cube(&mut lines, b[0], b[1], MOB);
            }
        }
    }
    let _ = draw.lines(&lines);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_she_sees() {
        assert!(ore_colour("minecraft:deepslate_diamond_ore").is_some() && ore_colour("minecraft:ancient_debris").is_some());
        assert!(ore_colour("minecraft:stone").is_none() && ore_colour("minecraft:iron_block").is_none());
        assert!(ore_colour("somemod:tin_ore").is_some());
        assert!(is_chest("minecraft:chest") && is_chest("minecraft:trapped_chest") && is_chest("minecraft:barrel") && is_chest("minecraft:red_shulker_box"));
        assert!(!is_chest("minecraft:chest_minecart_x") && !is_chest("minecraft:stone"));
        assert_eq!(nth([0, 0, 0], 1, 1, 0), Some([-1, -1, -1]));
        assert_eq!(nth([0, 0, 0], 1, 1, 26), Some([1, 1, 1]));
        assert_eq!(nth([0, 0, 0], 1, 1, 27), None);
    }
}
