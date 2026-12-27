//! Characters' perks, kept by the server half: Tewi's and Reisen's rabbit gifts, Kaguya's and
//! Mokou's regeneration, Momiji's swords, Shion's poverty, Reisen's stunning shots, and what
//! [`crate::abilities`] adds. Gensokyo Flight held these once: the attribute ids and the
//! `gensokyo_flight.perk.*` tags keep its names, so what it gave is taken over, not doubled, and
//! Alice Dolls still reads the tags.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{LazyLock, Mutex};

use mod_api::{AttributeModifier, AttributeOperation, ModifierLifetime, PlayerRef, ServerHost, Text};

use crate::{abilities, characters, value};

const ARMOR: &str = "minecraft:armor";
const MAX_HEALTH: &str = "minecraft:max_health";
const HEALTH_ID: &str = "gensokyo_flight_native:character_health";
/// Gensokyo Flight's focus armour, not counted against Shion's poverty.
const FOCUS_ARMOR_ID: &str = "gensokyo_flight_native:focus_armor";

/// What a character gets beyond her Lunatic stats.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Perk {
    #[default]
    None,
    Tewi,
    Reisen,
    Kaguya,
    Mokou,
    Momiji,
    Shion,
    Yukari,
}

/// Extra melee damage a character does with a kind of weapon: (character, the item id ends with,
/// damage added). Add a row to give someone more.
pub const WEAPON_BONUS: &[(Perk, &str, f32)] = &[(Perk::Momiji, "_sword", 2.0), (Perk::Momiji, "momiji_scimitar", 2.0)];

/// Health a character heals on her own, and how often (ticks), over any other regeneration.
/// Kaguya's is what a full saturation bar gives; Mokou's half of it.
pub const REGEN: &[(Perk, f32, u64)] = &[(Perk::Kaguya, 1.0, 10), (Perk::Mokou, 1.0, 20)];

/// Max health a character has over her Lunatic health (2 is a heart).
pub const EXTRA_HEALTH: &[(Perk, f64)] = &[(Perk::Tewi, 2.0)];

pub fn extra_health_of(perk: Perk) -> f64 {
    EXTRA_HEALTH.iter().filter(|r| r.0 == perk).map(|r| r.1).sum()
}

/// The melee bonus `perk` gets with `item` in hand.
pub fn weapon_bonus(perk: Perk, item: &str) -> f32 {
    WEAPON_BONUS.iter().filter(|(p, end, _)| *p == perk && item.ends_with(end)).map(|r| r.2).sum()
}

impl Perk {
    pub fn of(character: Option<&str>) -> Self {
        match character {
            Some("lunatic:inaba_tewi") => Perk::Tewi,
            Some("lunatic:reisen_udongein_inaba") => Perk::Reisen,
            Some("lunatic:houraisan_kaguya") => Perk::Kaguya,
            Some("lunatic:fujiwara_no_mokou") => Perk::Mokou,
            Some("lunatic:inubashiri_momiji") => Perk::Momiji,
            Some("lunatic:yorigami_shion") => Perk::Shion,
            Some("lunatic:yakumo_yukari") => Perk::Yukari,
            _ => Perk::None,
        }
    }

    pub fn rabbit(self) -> bool {
        matches!(self, Perk::Tewi | Perk::Reisen)
    }

    pub fn tag(self) -> Option<&'static str> {
        match self {
            Perk::Tewi => Some("gensokyo_flight.perk.tewi"),
            Perk::Reisen => Some("gensokyo_flight.perk.reisen"),
            Perk::Kaguya => Some("gensokyo_flight.perk.kaguya"),
            Perk::Mokou => Some("gensokyo_flight.perk.mokou"),
            Perk::Momiji => Some("gensokyo_flight.perk.momiji"),
            Perk::Shion => Some("gensokyo_flight.perk.shion"),
            Perk::Yukari => Some("gensokyo_flight.perk.yukari"),
            Perk::None => None,
        }
    }
}

/// Gensokyo Flight's tag on a player whose heart is awake (it has been full once and fills by
/// itself): their perks and abilities are stronger, by the `AWAKE_*` numbers here and in
/// [`crate::abilities`].
pub const AWAKE_TAG: &str = "gensokyo_flight.heart_awake";
/// Awake: regeneration comes this much sooner, a sword bonus grows by this, Tewi's luck and extra
/// health.
const AWAKE_REGEN: f32 = 0.8;
const AWAKE_SWORD: f32 = 1.0;
const AWAKE_HEALTH: f64 = 2.0;
/// Awake: Reisen's shots and how long they stun, and how long Shion's misfortune lasts.
const AWAKE_REISEN_SHOT: f32 = 1.2;
const AWAKE_STUN_TICKS: u64 = 30;
const AWAKE_MISFORTUNE_FOR: u64 = 15 * 20;

/// Players whose heart is awake, by entity id.
static AWAKE: LazyLock<Mutex<HashSet<i32>>> = LazyLock::new(Default::default);

/// Whether the player with entity id `id` has an awake heart.
pub fn awake(id: i32) -> bool {
    AWAKE.lock().is_ok_and(|a| a.contains(&id))
}

static TICKS: AtomicU64 = AtomicU64::new(0);
static PERKS: LazyLock<Mutex<HashMap<i32, Perk>>> = LazyLock::new(Default::default);
/// Each player's melee bonus from what they hold ([`WEAPON_BONUS`]), by entity id.
static WEAPON: LazyLock<Mutex<HashMap<i32, f32>>> = LazyLock::new(Default::default);
/// Struck by Reisen's danmaku since the last tick, and for how long: a mob loses its wits a moment,
/// a player sees black.
static STUNNED: LazyLock<Mutex<Vec<(i32, u64)>>> = LazyLock::new(Default::default);
/// Mobs Reisen stunned, and the tick they wake.
static FROZEN: LazyLock<Mutex<Vec<(u32, u64)>>> = LazyLock::new(Default::default);
/// Shion: each level of poverty (0 to 5) a little faster and quicker to heal; every 90 seconds her
/// danmaku is charged with misfortune for 10.
static POOR: LazyLock<Mutex<HashMap<u128, Poor>>> = LazyLock::new(Default::default);
/// Charged Shions by entity id, and their poverty.
static CHARGED: LazyLock<Mutex<HashMap<i32, u8>>> = LazyLock::new(Default::default);
/// Struck by charged danmaku since the last tick, and the striker's poverty.
static CURSED: LazyLock<Mutex<Vec<(i32, u8)>>> = LazyLock::new(Default::default);
const SHION_SPEED: f64 = 0.04;
const SHION_SPEED_ID: &str = "gensokyo_flight_native:shion_speed";
const SHION_HEAL_EVERY: [u64; 6] = [0, 80, 60, 50, 40, 30];
const MISFORTUNE_EVERY: u64 = 90 * 20;
const MISFORTUNE_FOR: u64 = 10 * 20;
const MISFORTUNE_HARM: f32 = 0.08;
const MISFORTUNE_TICKS: i32 = 40;

#[derive(Clone, Copy, Default)]
struct Poor {
    level: u8,
    ready: u64,
    until: u64,
}
const REISEN_SHOT: f32 = 1.1;
const STUN_TICKS: u64 = 20;
const BLIND_TICKS: i32 = 60;

/// A rabbit's constant gifts, as effects you can see: Jump Boost I (its lift and safe fall), and
/// for Tewi Luck I (II when her heart is awake). The old hidden attribute bonuses are taken off.
fn rabbit_effects(host: &mut dyn ServerHost, entity: mod_api::EntityRef, perk: Perk, awake: bool) {
    let Some(living) = host.living(entity) else { return };
    for (name, attribute) in [
        ("gensokyo_flight_native:rabbit_jump", "minecraft:jump_strength"),
        ("gensokyo_flight_native:rabbit_fall", "minecraft:safe_fall_distance"),
        ("gensokyo_flight_native:tewi_luck", "minecraft:luck"),
    ] {
        let Some(id) = mod_api::Identifier::parse_namespaced(name) else { continue };
        if living.attribute_modifiers(host, attribute).unwrap_or_default().iter().any(|m| m.id == id) {
            let _ = living.remove_attribute_modifier(host, attribute, &id);
        }
    }
    let luck = if awake { 1 } else { 0 };
    for (effect, amp, on) in [("minecraft:jump_boost", 0, perk.rabbit()), ("minecraft:luck", luck, perk == Perk::Tewi)] {
        if on && let Some(key) = host.effect_key(effect) {
            living.add_effect(host, &mod_api::ActiveEffect::new(key, RABBIT_TICKS, amp, true, true, true));
        }
    }
}

/// How long each rabbit effect is put on for: past the next second's refresh.
const RABBIT_TICKS: i32 = 60;

/// The player's perk as a tag (for other mods: Alice Dolls' hearts wait less for Tewi); others' gone.
fn tag_perk(host: &mut dyn ServerHost, entity: mod_api::EntityRef, perk: Perk) {
    let want = perk.tag();
    let tags = entity.tags(host).unwrap_or_default();
    for t in tags.iter().filter(|t| t.starts_with("gensokyo_flight.perk.") && Some(t.as_str()) != want) {
        let _ = entity.remove_tag(host, t);
    }
    if let Some(w) = want
        && !tags.iter().any(|t| t == w)
    {
        let _ = entity.add_tag(host, w);
    }
}

/// Every perk's tag, for a player with every character's abilities.
fn tag_all_perks(host: &mut dyn ServerHost, entity: mod_api::EntityRef) {
    let tags = entity.tags(host).unwrap_or_default();
    for perk in [Perk::Tewi, Perk::Reisen, Perk::Kaguya, Perk::Mokou, Perk::Momiji, Perk::Shion, Perk::Yukari] {
        if let Some(w) = perk.tag()
            && !tags.iter().any(|t| t == w)
        {
            let _ = entity.add_tag(host, w);
        }
    }
}

/// The player's character's name as a tag, spaces as `_` (for other mods: Alice Dolls names the
/// body a player leaves when they step into Nitori); an old one gone.
const CHARACTER_TAG: &str = "lunatic.character.";

fn character_tag(name: Option<&str>) -> Option<String> {
    let name = name?.trim();
    (!name.is_empty()).then(|| format!("{CHARACTER_TAG}{}", name.replace(' ', "_")))
}

fn tag_character(host: &mut dyn ServerHost, entity: mod_api::EntityRef, name: Option<String>) {
    let want = character_tag(name.as_deref());
    let tags = entity.tags(host).unwrap_or_default();
    for t in tags.iter().filter(|t| t.starts_with(CHARACTER_TAG) && Some(*t) != want.as_ref()) {
        let _ = entity.remove_tag(host, t);
    }
    if let Some(w) = want
        && !tags.iter().any(|t| *t == w)
    {
        let _ = entity.add_tag(host, &w);
    }
}

fn curse(host: &mut dyn ServerHost) {
    let hit: Vec<(i32, u8)> = CURSED.lock().map(|mut s| std::mem::take(&mut *s)).unwrap_or_default();
    for (id, level) in hit {
        let Some(living) = u32::try_from(id).ok().and_then(|id| host.entity(id)).and_then(|e| host.living(e)) else {
            continue;
        };
        let ticks = MISFORTUNE_TICKS * i32::from(level.max(1));
        let strong = i32::from(level >= 4);
        for (effect, amp) in [("minecraft:unluck", strong), ("minecraft:weakness", 0), ("minecraft:slowness", strong)] {
            if let Some(key) = host.effect_key(effect) {
                living.add_effect(host, &mod_api::ActiveEffect::new(key, ticks, amp, false, true, true));
            }
        }
    }
}

fn stun(host: &mut dyn ServerHost, tick: u64) {
    curse(host);
    let hit: Vec<(i32, u64)> = STUNNED.lock().map(|mut s| std::mem::take(&mut *s)).unwrap_or_default();
    let players = host.players().server_players();
    for (id, ticks) in hit {
        let Ok(id) = u32::try_from(id) else { continue };
        let Some(e) = host.entity(id) else { continue };
        if players.iter().any(|p| p.entity().id() == id) {
            if let (Some(living), Some(key)) = (host.living(e), host.effect_key("minecraft:blindness")) {
                living.add_effect(host, &mod_api::ActiveEffect::new(key, BLIND_TICKS, 0, false, true, true));
            }
        } else if let Some(mob) = host.mob(e) {
            let already = FROZEN.lock().is_ok_and(|f| f.iter().any(|(m, _)| *m == id));
            if already {
                FROZEN.lock().ok().map(|mut f| f.iter_mut().filter(|(m, _)| *m == id).for_each(|(_, t)| *t = tick + ticks));
            } else if mob.no_ai(host) == Some(false) && mob.set_no_ai(host, true) {
                FROZEN.lock().ok().map(|mut f| f.push((id, tick + ticks)));
            }
        }
    }
    let woke: Vec<u32> = FROZEN
        .lock()
        .map(|mut f| {
            let (due, keep): (Vec<_>, Vec<_>) = f.drain(..).partition(|(_, t)| *t <= tick);
            *f = keep;
            due.into_iter().map(|(m, _)| m).collect()
        })
        .unwrap_or_default();
    for id in woke {
        if let Some(mob) = host.entity(id).and_then(|e| host.mob(e)) {
            let _ = mob.set_no_ai(host, false);
        }
    }
}

/// Extra hearts ([`EXTRA_HEALTH`]), saved with the player; gone when the character changes.
fn extra_health(host: &mut dyn ServerHost, entity: mod_api::EntityRef, perk: Perk, awake: bool) {
    let Some(living) = host.living(entity) else { return };
    let Some(id) = mod_api::Identifier::parse_namespaced(HEALTH_ID) else { return };
    let extra = extra_health_of(perk) * if awake { AWAKE_HEALTH } else { 1.0 };
    let has = living
        .attribute_modifiers(host, MAX_HEALTH)
        .unwrap_or_default()
        .iter()
        .find(|m| m.id == id)
        .map(|m| m.amount);
    if extra > 0.0 {
        if has != Some(extra) {
            let m = AttributeModifier::new(id, extra, AttributeOperation::AddValue);
            let _ = living.replace_attribute_modifier(host, MAX_HEALTH, m, ModifierLifetime::Permanent);
        }
    } else if has.is_some() {
        let _ = living.remove_attribute_modifier(host, MAX_HEALTH, &id);
    }
}

/// What a player carries is worth: every slot, armour and off hand too, backpacks with what is in them.
fn carried_coins(host: &dyn ServerHost, p: PlayerRef) -> f32 {
    let mut by = HashMap::new();
    for n in p.inventory_slots(host).unwrap_or_default().iter().filter_map(|(_, s)| s.to_nbt(host)) {
        value::tally(&n, &mut by);
    }
    value::counted(&by)
}

fn carried_items(host: &dyn ServerHost, p: PlayerRef) -> u32 {
    p.inventory_slots(host).unwrap_or_default().iter().filter_map(|(_, s)| s.to_nbt(host)).map(|n| value::stack_items(&n)).fold(0, u32::saturating_add)
}

fn shion(host: &mut dyn ServerHost, p: PlayerRef, tick: u64, awake: bool) -> Option<u8> {
    let uuid = p.uuid();
    let living = host.living(p.entity())?;
    let mut poor = POOR.lock().ok()?.get(&uuid).copied().unwrap_or_default();
    if tick % 20 == 0 {
        let focus = mod_api::Identifier::parse_namespaced(FOCUS_ARMOR_ID).and_then(|id| {
            living.attribute_modifiers(host, ARMOR).unwrap_or_default().iter().find(|m| m.id == id).map(|m| m.amount)
        });
        let armor = living.attribute_value(host, ARMOR).unwrap_or(0.0) - focus.unwrap_or(0.0);
        poor.level = value::poverty(carried_coins(host, p), armor, carried_items(host, p));
        if let Some(id) = mod_api::Identifier::parse_namespaced(SHION_SPEED_ID) {
            let speed = SHION_SPEED * f64::from(poor.level);
            let m = AttributeModifier::new(id, speed, AttributeOperation::AddMultipliedBase);
            let _ = living.replace_attribute_modifier(host, "minecraft:movement_speed", m, ModifierLifetime::Transient);
        }
    }
    let every = SHION_HEAL_EVERY[usize::from(poor.level.min(5))];
    if every > 0 && tick % every == 0 && living.health(host).is_some_and(|h| h > 0.0) {
        living.heal(host, 1.0);
    }
    if poor.level > 0 && tick >= poor.ready {
        poor.ready = tick + MISFORTUNE_EVERY;
        poor.until = tick + if awake { AWAKE_MISFORTUNE_FOR } else { MISFORTUNE_FOR };
        let _ = p.action_bar(host, Text::literal("Misfortune gathers in your danmaku"));
    }
    POOR.lock().ok()?.insert(uuid, poor);
    (tick < poor.until).then_some(poor.level)
}

/// Jo'on: her wealth level (1 to 5) and the tick it wears off, set only by spending
/// ([`crate::arts`]); each level makes her luckier and hit harder. An awake heart counts as one
/// level more.
static RICH: LazyLock<Mutex<HashMap<u128, (u8, u64)>>> = LazyLock::new(Default::default);
const JOON_LUCK: f64 = 1.0;
const JOON_HARM: f64 = 0.05;
const JOON_LUCK_ID: &str = "lunatic:joon_luck";
const JOON_HARM_ID: &str = "lunatic:joon_harm";
const JOON_STATS: [(&str, &str); 2] = [("minecraft:luck", JOON_LUCK_ID), ("minecraft:attack_damage", JOON_HARM_ID)];

/// Jo'on's wealth level now (0 when none is bought, it wore off, or she is someone else).
pub fn wealth_of(player: u128) -> u8 {
    let now = TICKS.load(Ordering::Relaxed);
    RICH.lock().ok().and_then(|r| r.get(&player).copied()).filter(|(_, until)| now < *until).map_or(0, |(l, _)| l)
}

/// Spending bought her `level` until tick `until`.
pub fn set_wealth(player: u128, level: u8, until: u64) {
    RICH.lock().ok().map(|mut r| r.insert(player, (level, until)));
}

fn joon(host: &mut dyn ServerHost, p: PlayerRef, awake: bool) {
    let level = wealth_of(p.uuid());
    let Some(living) = host.living(p.entity()) else { return };
    if level == 0 {
        RICH.lock().ok().map(|mut r| r.remove(&p.uuid()));
        for (stat, id) in JOON_STATS {
            if let Some(id) = mod_api::Identifier::parse_namespaced(id) {
                let _ = living.remove_attribute_modifier(host, stat, &id);
            }
        }
        return;
    }
    let shown = f64::from(level + u8::from(awake));
    for ((stat, id), (amount, op)) in JOON_STATS.iter().zip([(JOON_LUCK * shown, AttributeOperation::AddValue), (JOON_HARM * shown, AttributeOperation::AddMultipliedBase)]) {
        if let Some(id) = mod_api::Identifier::parse_namespaced(id) {
            let _ = living.replace_attribute_modifier(host, stat, AttributeModifier::new(id, amount, op), ModifierLifetime::Transient);
        }
    }
}

fn unjoon(host: &mut dyn ServerHost, p: PlayerRef) {
    if RICH.lock().ok().and_then(|mut r| r.remove(&p.uuid())).is_some()
        && let Some(living) = host.living(p.entity())
    {
        for (stat, id) in JOON_STATS {
            if let Some(id) = mod_api::Identifier::parse_namespaced(id) {
                let _ = living.remove_attribute_modifier(host, stat, &id);
            }
        }
    }
}

/// Shion's speed, gone when she is someone else.
fn unshion(host: &mut dyn ServerHost, p: PlayerRef) {
    if POOR.lock().ok().and_then(|mut m| m.remove(&p.uuid())).is_some()
        && let (Some(living), Some(id)) = (host.living(p.entity()), mod_api::Identifier::parse_namespaced(SHION_SPEED_ID))
    {
        let _ = living.remove_attribute_modifier(host, "minecraft:movement_speed", &id);
    }
}

/// Each server tick, for everyone online.
pub fn server_tick(host: &mut dyn ServerHost) {
    let tick = TICKS.fetch_add(1, Ordering::Relaxed);
    let players = host.players().server_players();
    characters::online(players.iter().map(|p| p.uuid()).collect());
    crate::all_mode::tick(host, &players);
    let with_characters: Vec<_> = players.iter().map(|p| (*p, characters::of(p.uuid()))).collect();
    let woke: HashSet<i32> = players
        .iter()
        .filter(|p| p.entity().tags(host).unwrap_or_default().iter().any(|t| t == AWAKE_TAG))
        .map(|p| p.entity().id() as i32)
        .collect();
    if let Ok(mut a) = AWAKE.lock() {
        *a = woke;
    }
    abilities::tick(host, &with_characters, tick);
    stun(host, tick);
    let mut perks = HashMap::new();
    let mut weapon = HashMap::new();
    let mut charged = HashMap::new();
    for (p, character) in &with_characters {
        let p = *p;
        let entity = p.entity();
        let id = entity.id() as i32;
        let perk = Perk::of(character.as_deref());
        let all = crate::all_mode::is(p.uuid());
        let as_if = |best: Perk| if all { best } else { perk };
        let strong = awake(id);
        perks.insert(id, as_if(Perk::Reisen));
        if perk == Perk::Shion {
            if let Some(level) = shion(host, p, tick, strong) {
                charged.insert(id, level);
            }
        } else if tick % 20 == 0 {
            unshion(host, p);
        }
        if tick % 20 == 0 {
            if all || character.as_deref() == Some(crate::arts::JOON) || wealth_of(p.uuid()) > 0 {
                joon(host, p, strong);
            } else {
                unjoon(host, p);
            }
        }
        if WEAPON_BONUS.iter().any(|r| r.0 == as_if(Perk::Momiji)) {
            let held = host
                .living(entity)
                .and_then(|l| l.equipment(host, mod_api::EquipmentSlot::MainHand))
                .map(|s| s.item().id(host))
                .unwrap_or_default();
            let bonus = weapon_bonus(as_if(Perk::Momiji), &held);
            let bonus = if strong && bonus > 0.0 { bonus + AWAKE_SWORD } else { bonus };
            if bonus != 0.0 {
                weapon.insert(id, bonus);
            }
        }
        for &(_, heal, every) in REGEN.iter().filter(|r| r.0 == as_if(Perk::Kaguya)) {
            let every = if strong { ((every as f32 * AWAKE_REGEN).round() as u64).max(1) } else { every };
            if tick % every == 0
                && let Some(living) = host.living(entity)
                && living.health(host).is_some_and(|h| h > 0.0)
            {
                living.heal(host, heal);
            }
        }
        if tick % 20 == 0 {
            if all {
                tag_all_perks(host, entity);
            } else {
                tag_perk(host, entity, perk);
            }
            tag_character(host, entity, characters::name_of(p.uuid()));
            rabbit_effects(host, entity, as_if(Perk::Tewi), strong);
            extra_health(host, entity, as_if(Perk::Tewi), strong);
        }
    }
    if let Ok(mut g) = PERKS.lock() {
        *g = perks;
    }
    if let Ok(mut g) = WEAPON.lock() {
        *g = weapon;
    }
    if let Ok(mut g) = CHARGED.lock() {
        *g = charged;
    }
}

fn is_melee(damage_type: &str, direct: i32, causing: i32) -> bool {
    let t = damage_type.rsplit(':').next().unwrap_or(damage_type);
    direct == causing
        && matches!(t, "player_attack" | "mob_attack" | "mob_attack_no_aggro" | "sting" | "mace_smash" | "spear")
}

/// A hit by a player: their perks and abilities on it.
pub fn damage(event: &mut mod_api::LivingIncomingDamageEvent<'_>) {
    let causing = event.source.causing;
    if causing == 0 || causing == event.entity {
        return;
    }
    let melee = is_melee(event.source.damage_type, event.source.direct, causing);
    let mut k = 1.0;
    let perk = PERKS.lock().ok().and_then(|p| p.get(&causing).copied()).unwrap_or_default();
    if !melee && let Some(level) = CHARGED.lock().ok().and_then(|c| c.get(&causing).copied()) {
        k *= 1.0 + MISFORTUNE_HARM * f32::from(level);
        CURSED.lock().ok().map(|mut s| if s.len() < 64 { s.push((event.entity, level)) });
    }
    if !melee && perk == Perk::Reisen {
        let strong = awake(causing);
        k *= if strong { AWAKE_REISEN_SHOT } else { REISEN_SHOT };
        let ticks = if strong { AWAKE_STUN_TICKS } else { STUN_TICKS };
        STUNNED.lock().ok().map(|mut s| if s.len() < 64 { s.push((event.entity, ticks)) });
    }
    let bonus = if melee {
        WEAPON.lock().ok().and_then(|w| w.get(&causing).copied()).unwrap_or(0.0) + abilities::melee_hit(causing, event.entity)
    } else {
        0.0
    };
    let short = event.source.damage_type.rsplit(':').next().unwrap_or(event.source.damage_type);
    k *= abilities::lucky(causing, melee, short == "arrow", short == "thrown" && event.source.direct == 0);
    if !melee {
        abilities::shot_hit(causing, event.entity);
    }
    if k != 1.0 || bonus != 0.0 {
        let d = event.container.new_damage();
        event.container.set_new_damage((d + bonus) * k);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_perks_are_where_they_were() {
        assert_eq!(Perk::of(Some("lunatic:inaba_tewi")), Perk::Tewi);
        assert!(Perk::of(Some("lunatic:reisen_udongein_inaba")).rabbit());
        assert!(!Perk::of(Some("lunatic:cirno")).rabbit());
        assert_eq!(extra_health_of(Perk::Tewi), 2.0);
        assert_eq!(extra_health_of(Perk::Reisen), 0.0);
        assert_eq!(weapon_bonus(Perk::Momiji, "minecraft:iron_sword"), 2.0);
        assert_eq!(weapon_bonus(Perk::Momiji, "minecraft:iron_axe"), 0.0);
        assert_eq!(weapon_bonus(Perk::Momiji, "thkaguyamod:momiji_scimitar"), 2.0);
        assert_eq!(weapon_bonus(Perk::Tewi, "minecraft:iron_sword"), 0.0);
        assert_eq!(Perk::Shion.tag(), Some("gensokyo_flight.perk.shion"));
        assert!(is_melee("minecraft:player_attack", 5, 5) && !is_melee("minecraft:arrow", 6, 5));
    }
}

/// Bodies that have had Yoshika's second chance: a respawn is a new body, so it comes back each life.
static SECOND_CHANCE: std::sync::LazyLock<std::sync::Mutex<std::collections::HashSet<u32>>> = std::sync::LazyLock::new(Default::default);

/// Yoshika, about to die, lives on at 1 health once a life. `/kill` and the void still take her.
pub fn second_chance(host: &mut dyn mod_api::ServerHost, entity: u32, damage_type: &str) -> bool {
    if matches!(damage_type, "minecraft:generic_kill" | "minecraft:out_of_world") {
        return false;
    }
    let Some(e) = host.entity(entity) else { return false };
    let Some(uuid) = e.uuid(host) else { return false };
    if crate::characters::of(uuid).as_deref() != Some("lunatic:miyako_yoshika") && !crate::all_mode::is(uuid) {
        return false;
    }
    if !SECOND_CHANCE.lock().is_ok_and(|mut s| s.insert(entity)) {
        return false;
    }
    let Some(living) = host.living(e) else { return false };
    living.set_health(host, 1.0);
    if let (Some(level), Some(at)) = (e.level(host), e.position(host)) {
        level.play_sound(host, "minecraft:item.totem.use", at, mod_api::SoundSource::Players, 0.8, 0.7);
    }
    if let Some(p) = host.player(uuid) {
        let _ = p.action_bar(host, mod_api::Text::literal("Your body refuses to die. Not twice, though"));
    }
    true
}
