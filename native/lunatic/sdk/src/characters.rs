//! Which character each player is, for the server half (perks and abilities). The engine knows;
//! its character sync tick tells us (`src/mixins/characters.rs`), for the players we ask about.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{LazyLock, Mutex};

static ONLINE: LazyLock<Mutex<Vec<u128>>> = LazyLock::new(Default::default);
static CHARACTERS: LazyLock<Mutex<HashMap<u128, String>>> = LazyLock::new(Default::default);
static CALLS: AtomicU32 = AtomicU32::new(0);

/// The server half: these players are online.
pub fn online(players: Vec<u128>) {
    if let Ok(mut o) = ONLINE.lock() {
        *o = players;
    }
}

/// The engine's tick: whom to look up, once a second (none in between).
pub fn wanted() -> Vec<u128> {
    if CALLS.fetch_add(1, Ordering::Relaxed) % 20 != 0 {
        return Vec::new();
    }
    ONLINE.lock().map(|o| o.clone()).unwrap_or_default()
}

/// The engine's answer for one player.
pub fn set(player: u128, character: Option<String>) {
    if let Ok(mut c) = CHARACTERS.lock() {
        match character {
            Some(id) => c.insert(player, id),
            None => c.remove(&player),
        };
    }
}

pub fn of(player: u128) -> Option<String> {
    CHARACTERS.lock().ok()?.get(&player).cloned()
}

static NAMES: LazyLock<Mutex<HashMap<u128, String>>> = LazyLock::new(Default::default);

/// The engine's answer for one player: their character's name, as the game shows it.
pub fn set_name(player: u128, name: Option<String>) {
    if let Ok(mut n) = NAMES.lock() {
        match name {
            Some(name) => n.insert(player, name),
            None => n.remove(&player),
        };
    }
}

pub fn name_of(player: u128) -> Option<String> {
    NAMES.lock().ok()?.get(&player).cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers_are_kept_and_asked_once_a_second() {
        online(vec![5]);
        let asked = (0..20).filter(|_| !wanted().is_empty()).count();
        assert_eq!(asked, 1);
        set(5, Some("lunatic:cirno".into()));
        assert_eq!(of(5).as_deref(), Some("lunatic:cirno"));
        set(5, None);
        assert_eq!(of(5), None);
    }
}
