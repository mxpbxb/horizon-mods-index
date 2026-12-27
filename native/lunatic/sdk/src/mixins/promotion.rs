use super::Game;
use horizon_client::characters::reservations::{Reservations, suffix};
use std::{collections::BTreeMap, path::Path};

// Swap only the two claims, preserving join history and all other suffixes.
fn swap_primary(
    claims: &mut BTreeMap<String, u32>,
    target: u128,
) -> Result<Option<(u128, u32)>, &'static str> {
    let key = format!("{target:032x}");
    let slot = *claims
        .get(&key)
        .ok_or("Player has no saved name reservation.")?;
    let mut owners = claims.iter().filter(|(_, n)| **n == 0);
    let owner = owners
        .next()
        .ok_or("No primary reservation for this character.")?
        .0;
    if owners.next().is_some()
        || claims.values().filter(|n| **n == slot).count() != 1
        || slot == u32::MAX
    {
        return Err("Invalid character reservations. No names changed.");
    }
    if slot == 0 {
        return Ok(None);
    }
    let old = u128::from_str_radix(owner, 16).map_err(|_| "Invalid primary account.")?;
    if format!("{old:032x}") != *owner {
        return Err("Invalid primary account.");
    }
    claims.insert(owner.clone(), slot);
    claims.insert(key, 0);
    Ok(Some((old, slot)))
}

pub fn promote(game: &mut Game<'_>, name: &str) -> Result<String, &'static str> {
    let server = &game.character_sync.server;
    let mut candidates = server.peers.keys().copied().filter(|&id| {
        server.selection_confirmed(id)
            && (game.command_player_alias(id, "").eq_ignore_ascii_case(name)
                || game
                    .character_for(id)
                    .is_some_and(|c| c.name.eq_ignore_ascii_case(name)))
    });
    let target = candidates
        .next()
        .ok_or("No online player with that character name.")?;
    if candidates.next().is_some() {
        return Err("Ambiguous character name. Use the exact command alias.");
    }
    let base = game
        .pack
        .character_catalog
        .get(server.peers[&target])
        .cloned()
        .ok_or("Unknown character.")?;
    let path = Path::new("character-name-reservations.json");
    let mut names =
        Reservations::load(path).map_err(|_| "Could not read character reservations.")?;
    let claims = names
        .characters
        .get_mut(&base.id)
        .ok_or("No reservations for that character.")?;
    let Some((old, slot)) = swap_primary(claims, target)? else {
        return Ok(format!("{} already holds the primary name.", base.name));
    };
    let mut previous = base.clone();
    previous.name.push_str(&suffix(slot));
    let message = format!(
        "Promoted {} to {}. Previous holder now has {}.",
        previous.name, base.name, previous.name
    );
    // Publish only after Horizon's atomic save succeeds. The old holder may
    // be offline or using a different character at the time of the swap.
    names
        .save(path)
        .map_err(|_| "Could not save reservations. No names changed.")?;
    if server.peers.get(&old) == server.peers.get(&target) {
        game.character_sync.resolved.insert(old, previous);
    }
    game.character_sync.resolved.insert(target, base);
    // Request a full roster delivery so the normal flush sends CHARACTER_NAMES
    // even though neither player's character index changed.
    let server = &mut game.character_sync.server;
    for id in server.peers.keys().copied().collect::<Vec<_>>() {
        server.delivery_failed(id);
    }
    Ok(message)
}
