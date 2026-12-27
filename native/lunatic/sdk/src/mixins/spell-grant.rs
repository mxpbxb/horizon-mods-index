// SPDX-License-Identifier: GPL-3.0-or-later
// `/lunatic spell <spell>`: a spell from any character into the runner's own spell book, as their
// current character. A bat transformation brings its cancel with it.
use super::Game;

pub(super) fn grant(game: &mut Game<'_>, asked: &str) -> Result<(String, i32), String> {
    let asked = asked.trim().to_lowercase();
    let player = game.native_acting_id();
    let character = game
        .character_for(player)
        .or(game.lan_acting.is_none().then_some(game.character.as_ref()).flatten())
        .map(|c| c.id.clone())
        .ok_or_else(|| "Pick a character first.".to_owned())?;
    let spells = &game.pack.magic_catalog.spells;
    let mut ids: Vec<String> = if asked == "all" {
        spells.keys().cloned().collect()
    } else {
        spells
            .values()
            .filter(|s| {
                let id = s.id.to_lowercase();
                id == asked || id.rsplit(':').next() == Some(asked.as_str()) || s.name.to_lowercase() == asked
            })
            .map(|s| s.id.clone())
            .collect()
    };
    if ids.is_empty() {
        let mut known: Vec<&str> = spells.keys().map(|k| k.rsplit(':').next().unwrap_or(k)).collect();
        known.sort();
        return Err(format!("No spell \"{asked}\". Spells: {}", known.join(", ")));
    }
    let cancels: Vec<String> = ids
        .iter()
        .filter_map(|id| id.strip_suffix("_bat_transformation").map(|b| format!("{b}_bat_cancel")))
        .filter(|c| spells.contains_key(c))
        .collect();
    ids.extend(cancels);
    ids.sort();
    ids.dedup();
    let names: Vec<String> = ids.iter().filter_map(|id| spells.get(id)).map(|s| s.name.clone()).collect();
    for id in &ids {
        game.magic_grant_spell(player, &character, id);
    }
    Ok((
        format!("Granted to your spell book: {}. It stays with this character until you change character.", names.join(", ")),
        ids.len() as i32,
    ))
}
