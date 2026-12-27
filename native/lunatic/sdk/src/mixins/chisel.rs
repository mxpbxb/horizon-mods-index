// SPDX-License-Identifier: GPL-3.0-or-later
//! Wall traversal adapted from Arcadian Dream by Maxmani and contributors.
use super::lunatic_orbs::{GameLunaticRuntimeExt as _, send_to_server};
use super::{Game, Hit};
use horizon_client::first_person::Hand;
use horizon_core::random::RandomSource;
use horizon_protocol::buf::{Codec, Pos, Writer};
use std::{cell::RefCell, collections::{HashMap, HashSet, VecDeque}, path::PathBuf, time::{Duration, Instant}};
use mod_api::{
    AttachedItems, AttachmentCodec, AttachmentError, AttachmentType, Compound, Holder, Host,
    HostTransaction, ITEM_STACKS, ItemPlace, ItemResource, PlayerRef, ResourceHandler, SoundSource,
    StackList, Tag, ServerHost, LevelRef,
};

pub(super) const ITEM: &str = "lunatic:wall_passing_chisel";
pub(super) const REQUEST: &str = "lunatic:use_head_chisel";
pub(super) const RANGE: i32 = 16;
pub(super) const OTHER_RANGE: i32 = 2;
const HEAD: usize = 1;

// Curios Horizon's public attachment schema. A missing attachment means no equipped chisel.
static ACCESSORIES: AttachmentType<StackList<ItemResource>> = AttachmentType {
    namespace: "curios_horizon",
    name: "accessories",
    default: Vec::new,
    codec: Some(ITEM_STACKS),
    copy_on_death: true,
    sync: true,
};
static ENABLED: AttachmentType<u16> = AttachmentType {
    namespace: "curios_horizon",
    name: "enabled",
    default: || 0,
    codec: Some(AttachmentCodec {
        encode: |mask| Ok([("enabled".into(), Tag::Int(i32::from(*mask)))].into()),
        decode: |data: &Compound| match data.get(&"enabled".into()) {
            Some(Tag::Int(mask)) if (0..512).contains(mask) => Ok(*mask as u16),
            _ => Err(AttachmentError::Decode),
        },
    }),
    copy_on_death: true,
    sync: true,
};

#[derive(Clone, Copy)]
pub(super) enum Source {
    Held(mod_api::Hand),
    Head,
}

pub(super) trait Chisel {
    fn use_chisel(&mut self, hit: Hit, source: Source) -> bool;
    fn head_chisel(&mut self, client: bool) -> bool;
}

impl Chisel for Game<'_> {
    fn use_chisel(&mut self, hit: Hit, source: Source) -> bool {
        if !self.on("lunatic")
            || self.spectator()
            || self.magic_is_bat()
            || !self.may_use_on(hit.pos)
        {
            return false;
        }
        let uuid = self.native_acting_id();
        let Some(player) = self.player(uuid) else {
            return false;
        };
        let Some(level) = player.level(self) else {
            return false;
        };
        let stack = match source {
            Source::Held(hand) => ItemPlace::PlayerHand {
                player: player.uuid(),
                hand,
            }
            .stack(self),
            Source::Head => head_stack(self, player),
        };
        let Some(stack) = stack.filter(|stack| stack.item().id(self) == ITEM) else {
            return false;
        };
        if matches!(source, Source::Head) && !confirm_head_click(self, uuid, hit.pos) {
            return true;
        }
        let taoist = super::lunatic_tooltip_data::has_faith(self, "taoist");
        let range = if taoist { RANGE } else { OTHER_RANGE };
        let Some(from) = player.entity().position(self) else { return false };
        let mut destination = None;
        let mut traversed = Vec::new();
        for distance in 0..=range {
            let pos = std::array::from_fn(|axis| hit.pos[axis] - hit.face[axis] * distance);
            let Some(block) = level.block(self, pos).map(|key| key.id(self)) else {
                break;
            };
            if protected(&block) {
                break;
            }
            if is_air(&block) {
                if distance > 0
                    && level.block(self, [pos[0], pos[1] + 1, pos[2]])
                        .is_some_and(|key| is_air(&key.id(self)))
                {
                    destination = Some(pos);
                    break;
                }
            } else {
                traversed.push(pos);
            }
        }
        let Some(pos) = destination else {
            return false;
        };
        let at = [
            f64::from(pos[0]) + 0.5,
            f64::from(pos[1]),
            f64::from(pos[2]) + 0.5,
        ];
        if !self.border.contains(at[0], at[2]) {
            return false;
        }
        let Some(cost) = super::lunatic_tooltip_data::item_xp_cost(self, ITEM) else {
            return false;
        };
        let creative = self.creative;
        let max_damage = self.max_damage(stack.item()).unwrap_or(u32::MAX);
        let wear = stack.damage().saturating_add(1);
        let broke = !creative && wear >= max_damage;
        if !creative
            && self.player_experience(player).is_none_or(|xp| xp.level < cost)
        {
            self.lunatic_notice_text(horizon_client::text::Text::tr("horizon.magic.requires_levels", &[&cost]));
            return false;
        }
        let Ok(()) = self.transaction(|host, tx| {
            if !creative {
                let item = ItemResource::of(&stack);
                let mut worn = stack.clone();
                worn.set_damage(wear);
                let worn = ItemResource::of(&worn);
                let (taken, returned) = match source {
                    Source::Held(hand) => {
                        let place = ItemPlace::PlayerHand {
                            player: player.uuid(),
                            hand,
                        };
                        let taken = place.extract(host, tx, &item, 1) == 1;
                        let returned = broke || (taken && place.insert(host, tx, &worn, 1) == 1);
                        (taken, returned)
                    }
                    Source::Head => {
                        let items = accessories(player).ok_or(())?;
                        let taken = items.extract(host, tx, HEAD, &item, 1) == 1;
                        let returned =
                            broke || (taken && items.insert(host, tx, HEAD, &worn, 1) == 1);
                        (taken, returned)
                    }
                };
                if !taken || !returned {
                    return Err(());
                }
            }
            player
                .entity()
                .teleport_to(host, at, None)
                .then_some(())
                .ok_or(())
        }) else {
            return false;
        };
        if !creative {
            self.player_give_levels(player, -cost);
        }
        if broke && super::lunatic_weapons::break_effects(ITEM) {
            mod_lunatic::item_effects::break_item(self, level, at, Some(&stack));
        }
        if !taoist && !creative {
            let damage = (1 + self.world.random.next_int_bound(4).expect("positive bound")) as f32;
            let _ = self.entity_hurt(player.entity(), "minecraft:magic", damage, None, None);
        }
        mod_lunatic::item_effects::smoke(self, level, [at[0], at[1] + 1.0, at[2]], 20);
        start_trail(self, level, from, at, hit.face, &traversed, taoist);
        level.play_sound(
            self,
            "minecraft:entity.enderman.teleport",
            at,
            SoundSource::Master,
            0.6,
            1.35,
        );
        true
    }

    fn head_chisel(&mut self, client: bool) -> bool {
        if self.spectator()
            || self.magic_is_bat()
            || self.entity_targeted()
        {
            return false;
        }
        let Some(hit) = self.pick() else { return false };
        if client {
            let Some(player) = self.local_player() else {
                return false;
            };
            return head_stack(self, player).is_some_and(|stack| stack.item().id(self) == ITEM)
                && send_to_server(self, REQUEST, &[]).is_ok();
        }
        self.use_chisel(hit, Source::Head)
    }
}

pub(super) fn handle_head_request(game: &mut Game<'_>, uuid: u128) {
    let Some(level) = game.player(uuid).and_then(|player| player.level(game)) else {
        return;
    };
    let dimension = super::Dim::from_id(level.dimension_id());
    // Custom payloads can arrive while a different level is being ticked.
    // The server raycast and the trail must both use the player's level.
    let previous = if dimension != game.dim {
        let Some(previous) = game.enter_command_level(dimension) else {
            return;
        };
        Some(previous)
    } else {
        None
    };
    game.lunatic_as_player(uuid, |game| {
        game.head_chisel(false);
    });
    if let Some(previous) = previous {
        game.enter_command_level(previous);
    }
}

struct HeadClick {
    world: u64,
    dimension: &'static str,
    pos: [i32; 3],
    at: Instant,
}

fn confirm_head_click(game: &Game<'_>, player: u128, pos: [i32; 3]) -> bool {
    const WINDOW: Duration = Duration::from_millis(500);
    thread_local! {
        static CLICKS: RefCell<HashMap<u128, HeadClick>> = RefCell::default();
    }
    let at = Instant::now();
    let world = game.lunatic_world_key();
    let dimension = game.dim.id();
    CLICKS.with_borrow_mut(|clicks| {
        clicks.retain(|_, click| at.duration_since(click.at) <= WINDOW);
        if clicks.remove(&player).is_some_and(|click|
            click.world == world && click.dimension == dimension && click.pos == pos)
        {
            return true;
        }
        clicks.insert(player, HeadClick { world, dimension, pos, at });
        false
    })
}

fn protected(id: &str) -> bool {
    matches!(id, "minecraft:obsidian" | "minecraft:bedrock")
}

struct Cell {
    pos: [i32; 3],
    restore_at: i64,
    gold: bool,
    keep_collision: bool,
}

struct Trail {
    world: PathBuf,
    dimension: &'static str,
    start: i64,
    hidden: bool,
    viewers: Vec<PlayerRef>,
    cells: VecDeque<Cell>,
}

thread_local! {
    static TRAILS: RefCell<Vec<Trail>> = const { RefCell::new(Vec::new()) };
}

fn center(pos: [i32; 3]) -> [f64; 3] {
    pos.map(|coord| f64::from(coord) + 0.5)
}

fn squared_distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    a.into_iter().zip(b).map(|(a, b)| (a - b).powi(2)).sum()
}

fn start_trail(
    game: &mut Game<'_>, level: LevelRef, from: [f64; 3], exit: [f64; 3], face: [i32; 3],
    path: &[[i32; 3]], taoist: bool,
) {
    let viewers: Vec<_> = level.online_players(game).unwrap_or_default().into_iter()
        .filter(|player| player.entity().position(game)
            .is_some_and(|at| squared_distance(from, at) <= 64.0 * 64.0))
        .collect();
    if viewers.is_empty() {
        return;
    }
    let mut candidates = HashSet::new();
    for &[x, y, z] in path {
        candidates.insert([x, y, z]);
        candidates.insert([x, y + 1, z]);
        let offset = if game.world.random.next_int_bound(2).expect("positive bound") == 0 { -1 } else { 1 };
        if face[0] != 0 {
            candidates.insert([x, y + game.world.random.next_int_bound(2).expect("positive bound"), z + offset]);
        } else {
            candidates.insert([x + offset, y + game.world.random.next_int_bound(2).expect("positive bound"), z]);
        }
    }
    let mut cells: Vec<_> = candidates.into_iter().filter(|&pos| {
        let [x, y, z] = pos;
        game.world.block_entities.get(&(x, y, z)).is_none()
            && level.block(game, pos).is_some_and(|key| {
                let id = key.id(game);
                !is_air(&id) && !protected(&id)
                    && !matches!(id.as_str(), "minecraft:water" | "minecraft:lava")
            })
    }).collect();
    cells.sort_by(|a, b| squared_distance(from, center(*a)).total_cmp(&squared_distance(from, center(*b)))
        .then_with(|| a.cmp(b)));

    let start = game.world.game_time + 1;
    let slow = |ticks: i64| if taoist { ticks } else { (ticks * 5 + 1) / 3 };
    TRAILS.with_borrow_mut(|trails| {
        if trails.len() >= 64 {
            return;
        }
        let same_level = |trail: &&Trail| trail.world == game.world_root && trail.dimension == level.dimension_id();
        let occupied: HashSet<_> = trails.iter().filter(same_level)
            .flat_map(|trail| trail.cells.iter().map(|cell| cell.pos)).collect();
        cells.retain(|pos| !occupied.contains(pos));
        let exit_block = cells.iter().copied()
            .filter(|&pos| !game.block_collision_shape(pos).is_empty())
            .min_by(|a, b| squared_distance(exit, center(*a)).total_cmp(&squared_distance(exit, center(*b)))
                .then_with(|| a.cmp(b)));
        let mut restore_at = start + slow(8);
        let cells: VecDeque<_> = cells.into_iter().map(|pos| {
            let cell = Cell {
                pos,
                restore_at,
                gold: game.world.random.next_int_bound(3).expect("positive bound") == 0,
                keep_collision: exit_block == Some(pos),
            };
            restore_at += slow(i64::from(3 + game.world.random.next_int_bound(4).expect("positive bound")));
            cell
        }).collect();
        if !cells.is_empty() {
            trails.push(Trail { world: game.world_root.clone(), dimension: level.dimension_id(), start, hidden: false, viewers, cells });
        }
    });
}

fn show_block(game: &mut Game<'_>, level: LevelRef, viewers: &[PlayerRef], pos: [i32; 3], state: u32) {
    let mut body = Writer::new();
    Pos::write(&pos, &mut body);
    body.varint(state as i32);
    let packet = mod_api::ClientboundPlayPacket::new(
        mod_api::Identifier::parse("minecraft:block_update").unwrap(), body.data,
    );
    for viewer in viewers {
        if viewer.level(game).is_some_and(|current| current.dimension_id() == level.dimension_id()) {
            let _ = game.player_send_packet(*viewer, packet.clone());
        }
    }
}

pub(super) fn tick_trails(game: &mut Game<'_>, level: LevelRef) {
    let now = game.world.game_time;
    TRAILS.with_borrow_mut(|trails| {
        for trail in trails.iter_mut() {
            if trail.world != game.world_root || trail.dimension != level.dimension_id() || now < trail.start {
                continue;
            }
            if !trail.hidden {
                // Preview packets avoid editing the authoritative terrain, triggering
                // adjacent blocks, or saving a temporary hole if the server stops.
                let air = game.res.facts().air.0;
                let barrier = game.pack.assets.registry.default_state("minecraft:barrier");
                for cell in &trail.cells {
                    let state = if cell.keep_collision {
                        let shape = game.block_collision_shape(cell.pos);
                        if shape.boxes() != horizon_core::geometry::VoxelShape::block().boxes() {
                            // Keep partial shapes in place so a slab or stair never becomes a cube.
                            continue;
                        }
                        let Some(barrier) = barrier else { continue };
                        barrier.0
                    } else {
                        air
                    };
                    show_block(game, level, &trail.viewers, cell.pos, state);
                }
                trail.hidden = true;
            }
            while trail.cells.front().is_some_and(|cell| now >= cell.restore_at) {
                let cell = trail.cells.pop_front().unwrap();
                let [x, y, z] = cell.pos;
                let state = game.world.block(x, y, z).0;
                show_block(game, level, &trail.viewers, cell.pos, state);
                if cell.gold {
                    mod_lunatic::item_effects::smoke(game, level, center(cell.pos), 8);
                }
            }
            if (now - trail.start) % 8 == 0 {
                for cell in trail.cells.iter().filter(|cell| cell.gold) {
                    mod_lunatic::item_effects::gold(game, level, center(cell.pos));
                }
            }
        }
        trails.retain(|trail| trail.world == game.world_root && !trail.cells.is_empty());
    });
}

fn is_air(id: &str) -> bool {
    matches!(
        id,
        "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"
    )
}

fn accessories(player: PlayerRef) -> Option<AttachedItems> {
    AttachedItems::new(&ACCESSORIES, Holder::Player(player.uuid()), 9, 1, |_| true)
}

fn head_stack(host: &mut dyn Host, player: PlayerRef) -> Option<mod_api::ItemStack> {
    let holder = Holder::Player(player.uuid());
    let mask = ENABLED.get_existing(host, holder).ok()??;
    if mask & (1 << HEAD) == 0 {
        return None;
    }
    let items = ACCESSORIES.get_existing(host, holder).ok()??;
    let (item, count) = items.get(HEAD)?.as_ref()?;
    item.to_stack(*count)
}

thread_local! {
    pub(super) static HANDLING_USE_CLICKS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub(super) fn local_fallback(
    game: &mut Game<'_>,
    used: horizon_client::Result<Option<Hand>>,
) -> horizon_client::Result<Option<Hand>> {
    if HANDLING_USE_CLICKS.get()
        && matches!(&used, Ok(None))
        && game.guest_use.is_none()
        && game.head_chisel(false)
    {
        return Ok(Some(Hand::Main));
    }
    used
}
