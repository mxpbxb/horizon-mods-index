// SPDX-License-Identifier: GPL-3.0-or-later
use super::Game;
use crate::game::recipe_book::custom_books::{self, Appearance, Book};

pub(super) fn register() {
    static REGISTER: std::sync::Once = std::sync::Once::new();
    REGISTER.call_once(|| {
        custom_books::register(
            "lunatic:magic",
            Book {
                appearance,
                press: |game| game.magic_button_press(),
                is_open: |game| game.magic_page_open(),
                close: |game| game.magic_close(),
            },
        );
    });
}

fn appearance(game: &Game<'_>) -> Option<Appearance> {
    if !game.magic_available() {
        return None;
    }
    let page = game.pack.magic_catalog.page.as_ref()?;
    let character = game.character.as_ref();
    let icon = character
        .and_then(|character| character.spellbook_sprite())
        .filter(|key| game.gui.atlas.sprites.contains_key(key))
        .unwrap_or_else(|| page.icon.clone());
    Some(Appearance {
        icon,
        label: character
            .and_then(|character| character.spellbook_name.as_deref())
            .unwrap_or("Magic")
            .to_owned(),
        color: page.color,
    })
}
