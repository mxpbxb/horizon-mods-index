// SPDX-License-Identifier: GPL-3.0-or-later
use super::Game;
use crate::game::lunatic_orbs::GameLunaticRuntimeExt as _;
use horizon_client::text::Text;
use mod_lunatic::passive_spells::{BROOM_MASTERY, numeral, train_broom_mastery};

pub(super) const ITEM: &str = "lunatic:magic_broom_manual";

pub(super) fn read(game: &mut Game<'_>) -> bool {
    if game.remote.is_some() {
        // The server owns the item, the training and the XP payment.
        return true;
    }
    if game.spectator() || game.magic_is_bat() {
        return false;
    }
    let player = game.native_acting_id();
    let Some(character) = game
        .character_for(player)
        .or_else(|| {
            game.lan_acting
                .is_none()
                .then_some(game.character.as_ref())
                .flatten()
        })
        .map(|character| character.id.clone())
    else {
        game.lunatic_notice_text(Text::tr(
            "item.lunatic.magic_broom_manual.choose_character",
            &[],
        ));
        return false;
    };
    if !game.magic_can_grant_spell(player, &character, BROOM_MASTERY) {
        game.lunatic_notice_text(Text::tr("item.lunatic.magic_broom_manual.unavailable", &[]));
        return false;
    }
    let Some(cost) = super::lunatic_tooltip_data::item_xp_cost(game, ITEM) else {
        return false;
    };
    if game.experience.level < cost {
        game.lunatic_notice_text(Text::tr("horizon.magic.requires_levels", &[&cost]));
        return false;
    }
    let Some(player_ref) = game.player(player) else {
        return false;
    };
    let level = match train_broom_mastery(game, player_ref, &character) {
        Ok(Some(level)) => level,
        Ok(None) => {
            game.lunatic_notice_text(Text::tr("item.lunatic.magic_broom_manual.maximum", &[]));
            return false;
        }
        Err(_) => {
            game.lunatic_notice_text(Text::tr("item.lunatic.magic_broom_manual.unavailable", &[]));
            return false;
        }
    };
    game.give_levels(-cost);
    game.edit_block_use_stack(|slot| {
        if let Some(stack) = slot.as_mut() {
            stack.count = stack.count.saturating_sub(1);
            if stack.count == 0 {
                *slot = None;
            }
        }
    });
    game.magic_grant_spell(player, &character, BROOM_MASTERY);
    game.swing_arm();
    game.player_play_sound(
        player_ref,
        "minecraft:block.enchantment_table.use",
        mod_api::SoundSource::Master,
        0.6,
        1.10,
    );
    let spell = &game.pack.magic_catalog.spells[BROOM_MASTERY];
    let name = Text::colored(&spell.name, spell.color);
    let message = if let Some(numeral) = numeral(level).filter(|_| level > 1) {
        let rank = Text::tr("item.lunatic.magic_broom_manual.level", &[&numeral])
            .with_style(&horizon_client::text::Style::color(spell.color));
        Text::translate("item.lunatic.magic_broom_manual.increased", &[name, rank])
    } else {
        Text::translate("item.lunatic.magic_broom_manual.learned", &[name])
    };
    game.lunatic_notice_text(message);
    true
}
