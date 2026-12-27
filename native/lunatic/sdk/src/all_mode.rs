//! `/lunatic all on|off`: an operator who has every character's abilities and passives at once,
//! whatever character they are (their body and size stay their own). Kept as a player tag so it
//! lasts; the game's character and race checks read [`is`].
use mod_api::{PlayerRef, ServerHost};
use std::collections::HashSet;
use std::sync::{LazyLock, Mutex};

pub const TAG: &str = "lunatic.all_characters";

static ON: LazyLock<Mutex<HashSet<u128>>> = LazyLock::new(Default::default);
static ASKED: LazyLock<Mutex<Vec<(u128, bool)>>> = LazyLock::new(Default::default);

/// Whether `player` has every character's abilities now.
pub fn is(player: u128) -> bool {
    ON.lock().is_ok_and(|s| s.contains(&player))
}

/// The command: `player` turns it on or off. Takes effect at once, and on their tag next tick.
pub fn ask(player: u128, on: bool) {
    if let Ok(mut s) = ON.lock() {
        if on {
            s.insert(player);
        } else {
            s.remove(&player);
        }
    }
    if let Ok(mut a) = ASKED.lock() {
        a.push((player, on));
    }
}

/// Each tick: asked changes onto the tags, and who has it read back from them.
pub(crate) fn tick(host: &mut dyn ServerHost, players: &[PlayerRef]) {
    let asked: Vec<(u128, bool)> = ASKED.lock().map(|mut a| std::mem::take(&mut *a)).unwrap_or_default();
    for (uuid, on) in asked {
        let Some(p) = players.iter().find(|p| p.uuid() == uuid) else { continue };
        let tagged = p.entity().tags(host).unwrap_or_default().iter().any(|t| t == TAG);
        if on && !tagged {
            let _ = p.entity().add_tag(host, TAG);
        } else if !on && tagged {
            let _ = p.entity().remove_tag(host, TAG);
        }
    }
    let on: HashSet<u128> = players
        .iter()
        .filter(|p| p.entity().tags(host).unwrap_or_default().iter().any(|t| t == TAG))
        .map(|p| p.uuid())
        .collect();
    if let Ok(mut s) = ON.lock() {
        *s = on;
    }
}
