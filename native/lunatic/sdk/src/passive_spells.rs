// SPDX-License-Identifier: GPL-3.0-or-later
//! Character-granted and learned passive spell levels.
use mod_api::{
    AttachmentCodec, AttachmentError, AttachmentType, Compound, Holder, Host, PlayerRef, Tag,
};
use std::{collections::BTreeMap, sync::OnceLock};

pub const BROOM_MASTERY: &str = "lunatic:broom_mastery";
const PASSIVES: &[&str] = &[BROOM_MASTERY];
type Levels = BTreeMap<String, u8>;

pub static LEVELS: AttachmentType<Levels> = AttachmentType {
    namespace: "lunatic",
    name: "passive_spells",
    default: Levels::new,
    codec: Some(AttachmentCodec {
        encode: |levels| {
            Ok(levels
                .iter()
                .map(|(id, &level)| (id.as_str().into(), Tag::Byte(level as i8)))
                .collect())
        },
        decode: |data: &Compound| {
            data.iter()
                .map(|(id, value)| {
                    let id = id.to_string().map_err(|_| AttachmentError::Decode)?;
                    match value {
                        Tag::Byte(level @ 1..=5) if is_passive(&id) => Ok((id, *level as u8)),
                        _ => Err(AttachmentError::Decode),
                    }
                })
                .collect()
        },
    }),
    copy_on_death: true,
    sync: true,
};

// Manual training stays with the character that used it, even when switching characters.
static BROOM_TRAINING: AttachmentType<Levels> = AttachmentType {
    namespace: "lunatic",
    name: "broom_training",
    default: Levels::new,
    codec: Some(AttachmentCodec {
        encode: |levels| Ok(levels.iter().map(|(id, &level)| {
            (id.as_str().into(), Tag::Byte(level as i8))
        }).collect()),
        decode: |raw| raw.iter().map(|(key, tag)| {
            let Tag::Byte(level @ 1..=5) = *tag else { return Err(AttachmentError::Decode) };
            Ok((key.to_string().map_err(|_| AttachmentError::Decode)?, level as u8))
        }).collect(),
    }),
    copy_on_death: true,
    sync: false,
};

pub fn train_broom_mastery(
    host: &mut dyn Host,
    player: PlayerRef,
    character: &str,
) -> Result<Option<u8>, AttachmentError> {
    let holder = Holder::Player(player.uuid());
    let mut training = BROOM_TRAINING.get_existing(host, holder)?.unwrap_or_default();
    let trained = training.entry(character.to_owned()).or_default();
    let base = starting_level(character, BROOM_MASTERY);
    let level = base + *trained;
    if level >= 5 {
        return Ok(None);
    }
    *trained += 1;
    BROOM_TRAINING.set(host, holder, training)?;
    sync(host, player, Some(character));
    Ok(Some(level + 1))
}

pub fn is_passive(id: &str) -> bool {
    PASSIVES.contains(&id)
}

/// Returns 0 if the player doesn't know this passive, or its level from 1 to 5.
/// The server publishes the same attachment to the client.
pub fn level(host: &mut dyn Host, player: PlayerRef, id: &str) -> u8 {
    let holder = Holder::Player(player.uuid());
    if let Ok(Some(value)) = LEVELS.with_decoded(host, holder, |levels| {
        levels.map(|levels| levels.get(id).copied().unwrap_or(0))
    }) {
        return value;
    }
    LEVELS
        .get_existing(host, holder)
        .ok()
        .flatten()
        .and_then(|levels| levels.get(id).copied())
        .unwrap_or(0)
}

fn known(character: &str) -> Option<&'static Levels> {
    static ROSTER: OnceLock<BTreeMap<String, Levels>> = OnceLock::new();
    ROSTER
        .get_or_init(|| {
            let roster: mod_api::serde_json::Value = mod_api::serde_json::from_str(include_str!(
                "../assets/lunatic/horizon/characters.json"
            ))
            .expect("Lunatic character catalog");
            roster["characters"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|entry| {
                    let id = entry["id"].as_str()?;
                    let starters = entry["starting_spells"].as_array()?;
                    let passives = entry["passive_spells"].as_object()?;
                    let levels: Levels = passives
                        .iter()
                        .filter_map(|(spell, value)| {
                            let level = value.as_u64()?;
                            (is_passive(spell)
                                && (1..=5).contains(&level)
                                && starters
                                    .iter()
                                    .any(|starter| starter.as_str() == Some(spell)))
                            .then(|| (spell.clone(), level as u8))
                        })
                        .collect();
                    (!levels.is_empty()).then(|| (id.to_owned(), levels))
                })
                .collect()
        })
        .get(character)
}

pub fn starting_level(character: &str, spell: &str) -> u8 {
    known(character)
        .and_then(|levels| levels.get(spell).copied())
        .unwrap_or(0)
}

pub fn sync(host: &mut dyn Host, player: PlayerRef, character: Option<&str>) -> bool {
    let holder = Holder::Player(player.uuid());
    let learned = character.and_then(|id| {
        let trained = |levels: Option<&Levels>| levels.and_then(|levels| levels.get(id)).copied();
        BROOM_TRAINING.with_decoded(host, holder, trained).ok().flatten().or_else(|| {
            BROOM_TRAINING.get_existing(host, holder).ok().flatten()
                .and_then(|levels| levels.get(id).copied())
        })
    });
    // Rebuild the effective set from this character's Soulbound grants and
    // training. Nothing from the previous character's attachment carries over.
    let mut want = character.and_then(known).cloned().unwrap_or_default();
    if let Some(learned) = learned {
        let level = want.entry(BROOM_MASTERY.into()).or_default();
        *level = (*level + learned).min(5);
    }
    let want = (!want.is_empty()).then_some(want);
    if LEVELS.with_decoded(host, holder, |stored| stored == want.as_ref()).unwrap_or(false)
        || LEVELS.get_existing(host, holder).ok().flatten() == want
    {
        return learned.is_some();
    }
    if let Some(levels) = want {
        let _ = LEVELS.set(host, holder, levels);
    } else {
        let _ = LEVELS.remove(host, holder);
    }
    learned.is_some()
}

pub fn numeral(level: u8) -> Option<&'static str> {
    level
        .checked_sub(1)
        .and_then(|i| ["I", "II", "III", "IV", "V"].get(i as usize).copied())
}
