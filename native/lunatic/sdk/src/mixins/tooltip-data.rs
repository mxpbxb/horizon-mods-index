// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Game, lunatic_chisel, lunatic_orbs, lunatic_parasol, lunatic_yuuka_flight};
use horizon_assets::resource_source::ResourceSource;
use horizon_client::{
    characters::Character,
    magic::Cost,
    projectiles::thrown_type,
    text::{InlineObject, Style, Text},
};
use serde::Deserialize;
use std::{cell::RefCell, collections::BTreeMap, rc::Rc};

pub(super) const MAX_WIDTH: i32 = 188;

pub(super) const GRAY: u32 = 0xffaaaaaa;

#[derive(Default)]
pub(super) struct Catalog {
    tooltips: Tooltips,
    races: BTreeMap<String, Label>,
    faiths: BTreeMap<String, Label>,
    factions: BTreeMap<String, Label>,
    characters: BTreeMap<String, CharacterOptions>,
}

#[derive(Default, Deserialize)]
struct Tooltips {
    items: BTreeMap<String, ItemTooltip>,
    spells: BTreeMap<String, RankedSpell>,
}

#[derive(Deserialize)]
struct ItemTooltip {
    slot: Option<String>,
    #[serde(default)]
    primary: Vec<Vec<Part>>,
    primary_cost: Option<Price>,
    #[serde(default)]
    secondary: Vec<Vec<Part>>,
    secondary_cost: Option<Price>,
    #[serde(default)]
    description: Vec<Vec<Part>>,
    cost: Option<Price>,
    #[serde(default)]
    passive: Vec<Vec<Part>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Price {
    Levels(i32),
    Hunger(i32),
    FractionalLevels(f32),
}

impl Price {
    fn render(&self, game: &Game<'_>) -> Text {
        match *self {
            Self::Levels(value) => cost_text(game, Cost::Levels(value)),
            Self::Hunger(value) => cost_text(game, Cost::Hunger(value)),
            Self::FractionalLevels(value) => xp_price(game, value),
        }
    }
}

#[derive(Deserialize)]
struct RankedSpell {
    levels: Vec<Rank>,
}

#[derive(Deserialize)]
struct Rank {
    description: String,
}

#[derive(Deserialize)]
struct Label {
    name: String,
    color: String,
    parent: Option<String>,
}

#[derive(Deserialize)]
struct CharacterOptions {
    id: String,
    #[serde(default)]
    vanilla_hunger: bool,
    #[serde(default)]
    hourai_immortal: bool,
    #[serde(default = "no_faith")]
    faith: String,
    #[serde(default)]
    factions: String,
}

fn no_faith() -> String {
    "none".into()
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Part {
    Literal(String),
    Styled { text: String, color: String },
    Race { race: String },
    Faith { faith: String },
    Faction { faction: String },
    Character { character: String, label: String },
    Spell { spell: String },
    Value { value: Value },
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Value {
    RodVolley,
    ParasolPrimaryDamage,
    ParasolPrimaryRange,
    ParasolAlternateDamage,
    ParasolFallDistance,
    ChiselRange,
    ChiselOtherRange,
    GourdRange,
    GourdCooldown,
    OniDurationMin,
    OniDurationMax,
    OniHungerMin,
    OniHungerMax,
}

impl Value {
    fn number(&self) -> f64 {
        match self {
            Self::RodVolley => (1 + lunatic_orbs::ROD_SHOT_DELAYS.len()) as f64,
            Self::ParasolPrimaryDamage => {
                thrown_type(lunatic_yuuka_flight::PRIMARY).map_or(6.0, |kind| kind.damage) as f64
            }
            Self::ParasolPrimaryRange => lunatic_yuuka_flight::PRIMARY_RANGE as f64,
            Self::ParasolAlternateDamage => {
                thrown_type(lunatic_yuuka_flight::FLOWERS[0]).map_or(5.0, |kind| kind.damage) as f64
            }
            Self::ParasolFallDistance => lunatic_parasol::FALL_DISTANCE,
            Self::ChiselRange => f64::from(lunatic_chisel::RANGE),
            Self::ChiselOtherRange => f64::from(lunatic_chisel::OTHER_RANGE),
            Self::GourdRange => mod_lunatic::gourd_physics::LENGTH,
            Self::GourdCooldown => mod_lunatic::gourd_physics::COOLDOWN_TICKS as f64 / 20.0,
            Self::OniDurationMin => f64::from(mod_lunatic::gourd_physics::ONI_DURATION.0),
            Self::OniDurationMax => f64::from(mod_lunatic::gourd_physics::ONI_DURATION.1),
            Self::OniHungerMin => f64::from(mod_lunatic::gourd_physics::ONI_HUNGER.0),
            Self::OniHungerMax => f64::from(mod_lunatic::gourd_physics::ONI_HUNGER.1),
        }
    }
}

fn read<T: for<'a> Deserialize<'a>>(source: &ResourceSource, file: &str) -> Option<T> {
    let path = format!("assets/lunatic/horizon/{file}.json");
    let bytes = source.read_limited(&path, 512 * 1024).ok()?;
    match serde_json::from_slice(&bytes) {
        Ok(value) => Some(value),
        Err(error) => {
            eprintln!("Lunatic: {path}: {error}");
            None
        }
    }
}

thread_local! {
    static CACHE: RefCell<Option<(ResourceSource, Rc<Catalog>)>> = const { RefCell::new(None) };
}

pub(super) fn catalog(game: &Game<'_>) -> Rc<Catalog> {
    let source = &game.pack.source;
    CACHE.with_borrow_mut(|cache| {
        if let Some((previous, catalog)) = cache
            && previous.same_generation(source)
        {
            return Rc::clone(catalog);
        }
        #[derive(Deserialize)]
        struct Roster {
            characters: Vec<CharacterOptions>,
        }
        let characters = read::<Roster>(source, "characters")
            .into_iter()
            .flat_map(|roster| roster.characters)
            .map(|character| (character.id.clone(), character))
            .collect();
        let catalog = Rc::new(Catalog {
            characters,
            tooltips: read(source, "tooltips").unwrap_or_default(),
            races: read(source, "race").unwrap_or_default(),
            faiths: read(source, "faith").unwrap_or_default(),
            factions: read(source, "faction").unwrap_or_default(),
        });
        *cache = Some((source.clone(), Rc::clone(&catalog)));
        catalog
    })
}

pub(super) fn acting_character<'a>(game: &'a Game<'_>) -> Option<&'a Character> {
    let uuid = game
        .lan_acting_uuid
        .or_else(|| game.remote.as_ref().map(|remote| remote.profile()));
    match uuid {
        Some(uuid) => game.character_for(uuid),
        None => game.character.as_ref(),
    }
}

fn has_group(tags: &str, groups: &BTreeMap<String, Label>, required: &str) -> bool {
    tags.split(',')
        .map(str::trim)
        .filter(|tag| !tag.is_empty())
        .any(|tag| {
            let tag = tag.to_ascii_lowercase();
            let mut current = tag.as_str();
            for _ in 0..=groups.len() {
                if current.eq_ignore_ascii_case(required) {
                    return true;
                }
                let Some(parent) = groups
                    .get(current)
                    .and_then(|label| label.parent.as_deref())
                else {
                    break;
                };
                current = parent;
            }
            false
        })
}

pub(super) fn has_faith(game: &Game<'_>, faith: &str) -> bool {
    // `/lunatic all on`: every faith.
    if super::lunatic_races::lunatic_all_acting(game) {
        return true;
    }
    let catalog = catalog(game);
    let tags = acting_character(game)
        .and_then(|character| catalog.characters.get(&character.id))
        .map_or("none", |options| options.faith.as_str());
    has_group(tags, &catalog.faiths, faith)
}

/// Check a comma-separated faction ID on the acting character, including inherited factions.
pub(super) fn has_faction(game: &Game<'_>, faction: &str) -> bool {
    // `/lunatic all on`: every faction.
    if super::lunatic_races::lunatic_all_acting(game) {
        return true;
    }
    let catalog = catalog(game);
    let tags = acting_character(game)
        .and_then(|character| catalog.characters.get(&character.id))
        .map_or("", |options| options.factions.as_str());
    has_group(tags, &catalog.factions, faction)
}

fn group_label(groups: &BTreeMap<String, Label>, id: &str) -> Text {
    groups.get(&id.to_ascii_lowercase()).map_or_else(
        || Text::literal(id),
        |entry| styled(&entry.name, &entry.color),
    )
}

fn group_required(game: &mut Game<'_>, translation: &str, label: Text) -> bool {
    use crate::game::lunatic_orbs::GameLunaticRuntimeExt as _;
    game.lunatic_notice_text(Text::translate(translation, &[label]));
    false
}

pub(super) fn require_faith(game: &mut Game<'_>, faith: &str) -> bool {
    if has_faith(game, faith) {
        return true;
    }
    let label = group_label(&catalog(game).faiths, faith);
    group_required(game, "lunatic.faith.required", label)
}

/// Gate an action and tell the player which faction it requires.
pub(super) fn require_faction(game: &mut Game<'_>, faction: &str) -> bool {
    if has_faction(game, faction) {
        return true;
    }
    let label = group_label(&catalog(game).factions, faction);
    group_required(game, "lunatic.faction.required", label)
}

pub(super) fn has_item_tooltip(game: &Game<'_>, item: &str) -> bool {
    game.on("lunatic") && catalog(game).tooltips.items.contains_key(item)
}

/// Character-owned entitlement consumed by Arcadian Dream. Keep it separate from
/// the elixir doses the player actually drank and saved.
pub(super) fn sync_hourai_immortality(game: &mut Game<'_>) {
    use mod_api::{AttachmentType, Holder};

    static TRAIT: AttachmentType<()> = AttachmentType {
        namespace: "lunatic",
        name: "hourai_immortal",
        default: || (),
        codec: None,
        copy_on_death: false,
        sync: false,
    };
    if game.remote.is_some() {
        return;
    }
    let uuid = game.native_acting_id();
    let holder = Holder::Player(uuid);
    let enabled = game.on("lunatic")
        && game.character_choice_confirmed(uuid)
        && acting_character(game).is_some_and(|character| {
            catalog(game).characters.get(&character.id).is_some_and(|options| options.hourai_immortal)
        });
    match TRAIT.has(game, holder) {
        Ok(false) if enabled => { let _ = TRAIT.set(game, holder, ()); }
        Ok(true) if !enabled => { let _ = TRAIT.remove(game, holder); }
        _ => {}
    }
}

pub(super) fn vanilla_hunger(game: &Game<'_>) -> bool {
    acting_character(game).is_some_and(|character| {
        catalog(game)
            .characters
            .get(&character.id)
            .is_some_and(|options| options.vanilla_hunger)
    })
}

pub(super) fn item_xp_cost(game: &Game<'_>, item: &str) -> Option<i32> {
    match catalog(game).tooltips.items.get(item)?.cost.as_ref()? {
        Price::Levels(levels) if *levels > 0 => Some(*levels),
        _ => None,
    }
}

pub(super) fn action_xp_cost(game: &Game<'_>, item: &str, secondary: bool) -> Option<f32> {
    let catalog = catalog(game);
    let item = catalog.tooltips.items.get(item)?;
    let price = if secondary {
        &item.secondary_cost
    } else {
        &item.primary_cost
    };
    match price.as_ref()? {
        Price::FractionalLevels(value) if value.is_finite() && *value >= 0.0 => Some(*value),
        Price::Levels(value) if *value >= 0 => Some(*value as f32),
        _ => None,
    }
}

fn xp_price(game: &Game<'_>, value: impl ToString) -> Text {
    let mut style = horizon_client::hud_layout::xp_level_style(game.pack.polytone_colors.xp_bar);
    // Component colors serialize as RGB. The HUD supplies an opaque ARGB tint.
    style.color = style.color.map(|color| color & 0x00ff_ffff);
    Text::tr("horizon.magic.cost", &[]).append(Text::styled(value.to_string(), style))
}

pub(super) fn cost_text(game: &Game<'_>, cost: Cost) -> Text {
    match cost {
        Cost::Levels(levels) => xp_price(game, levels),
        Cost::Hunger(points) => Text::tr("horizon.magic.cost", &[])
            .append(Text::literal(format!("{points} ")))
            .append(Text::styled(
                "\u{fffc}",
                Style {
                    // The HUD alias also serves the Gap menu and other hunger tooltips.
                    inline_object: Some(InlineObject::Atlas {
                        atlas: "minecraft:gui".into(),
                        sprite: "minecraft:hud/food_full".into(),
                        fallback: "hunger".into(),
                    }),
                    ..Style::default()
                },
            )),
    }
}

fn styled(text: &str, color: &str) -> Text {
    let rgb = color
        .strip_prefix('#')
        .and_then(|hex| u32::from_str_radix(hex, 16).ok());
    rgb.map_or_else(|| Text::literal(text), |value| Text::colored(text, value))
}

impl Part {
    fn render(&self, game: &Game<'_>, catalog: &Catalog) -> Option<Text> {
        let label = |entry: &Label| styled(&entry.name, &entry.color);
        Some(match self {
            Self::Literal(text) => Text::literal(text),
            Self::Styled { text, color } => styled(text, color),
            Self::Race { race } => label(catalog.races.get(race)?),
            Self::Faith { faith } => label(catalog.faiths.get(faith)?),
            Self::Faction { faction } => group_label(&catalog.factions, faction),
            Self::Character { character, label } => {
                let roster = &game.pack.character_catalog;
                let entry = roster.get(roster.index(character)?)?;
                let style = entry.display_name().into_spans().into_iter().next()?.style;
                Text::styled(label, style)
            }
            Self::Spell { spell } => {
                let spell = game.pack.magic_catalog.spells.get(spell)?;
                Text::colored(&spell.name, spell.color)
            }
            Self::Value { value } => Text::literal(value.number().to_string()),
        })
    }
}

pub(super) fn item_lines(game: &Game<'_>, item: &str) -> Vec<(Text, u32)> {
    if !game.on("lunatic") {
        return Vec::new();
    }
    let catalog = catalog(game);
    let Some(tooltip) = catalog.tooltips.items.get(item) else {
        return Vec::new();
    };
    let render = |lines: &[Vec<Part>], prefix: &Text| {
        lines
            .iter()
            .filter_map(|line| {
                line.iter()
                    .map(|part| part.render(game, &catalog))
                    .try_fold(prefix.clone(), |text, part| Some(text.append(part?)))
                    .map(|text| (text, GRAY))
            })
            .collect::<Vec<_>>()
    };
    let mut lines = Vec::new();
    if let Some(slot) = &tooltip.slot {
        lines.push((Text::literal(format!("Slot: {slot}")), GRAY));
    }
    for (action, cost) in [
        (&tooltip.primary, &tooltip.primary_cost),
        (&tooltip.secondary, &tooltip.secondary_cost),
        (&tooltip.description, &tooltip.cost),
    ] {
        lines.extend(render(action, &Text::empty()));
        if let Some(cost) = cost {
            lines.push((cost.render(game), GRAY));
        }
    }
    let passive = Text::colored("Passive", 0xffaa00).append(Text::literal(": "));
    lines.extend(render(&tooltip.passive, &passive));
    lines
}

pub(super) fn ranked_description(game: &Game<'_>, spell: &str, level: u8) -> Option<String> {
    let catalog = catalog(game);
    let index = usize::from(level.checked_sub(1)?);
    Some(
        catalog
            .tooltips
            .spells
            .get(spell)?
            .levels
            .get(index)?
            .description
            .clone(),
    )
}
