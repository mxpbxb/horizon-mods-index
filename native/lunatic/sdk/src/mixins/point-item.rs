// SPDX-License-Identifier: GPL-3.0-or-later
use super::Game;
use crate::game::lunatic_orbs::GameLunaticRuntimeExt as _;
use horizon_client::items::ItemStack;

pub(super) fn use_point(game: &mut Game<'_>, stack: &ItemStack) -> bool {
    let levels = match stack.item.as_ref() {
        "arcadiandream:power_item" => 0.25,
        "arcadiandream:big_power_item" => 3.0,
        _ => return false,
    };
    if !game.on("lunatic") || game.spectator() || game.magic_is_bat() {
        return false;
    }
    if game.remote.is_none() {
        let old = game.experience.level;
        let current = old as f32 + game.experience.progress;
        let taper = ((current - 15.0) / 15.0).clamp(0.0, 1.0);
        change_levels(game, levels * (1.0 - 0.66 * taper));
        game.consume_held();
        let (sound, volume) = if game.experience.level / 5 > old / 5 {
            ("lunatic:item.point_item.bonus", 0.5)
        } else {
            ("lunatic:item.point_item.use", 0.25)
        };
        let id = game.native_acting_id();
        if let Some(player) = game.player(id) {
            game.player_play_sound(player, sound, mod_api::SoundSource::Master, volume, 1.0);
        }
    }
    game.heights.item_used(game.hand);
    true
}

/// Pays `cost` levels for an item: from VEXP first (twice the price, within the shared rest),
/// else from experience. Whether it was paid; creative pays nothing.
pub(super) fn pay_levels(game: &mut Game<'_>, cost: f32) -> bool {
    if cost <= 0.0 || game.creative {
        return true;
    }
    let player = game.native_acting_id();
    if ::mod_lunatic::vexp::pay(game, player, cost) {
        return true;
    }
    if game.experience.level as f32 + game.experience.progress + 1e-6 < cost {
        return false;
    }
    change_levels(game, -cost);
    true
}

/// Half a hunger shank (one food point, saturation first) for a danmaku shot; refused while
/// starving. Creative pays nothing.
const SHOT_HUNGER: bool = true;

pub(super) fn pay_hunger(game: &mut Game<'_>) -> bool {
    if !SHOT_HUNGER || game.creative {
        return true;
    }
    let Some(player) = game.player.as_mut() else { return true };
    if player.health.food.food <= 0 {
        return false;
    }
    player.health.food.add_exhaustion(4.0);
    true
}

/// Half a saturation point for the Ibuki Gourd's left-click throw; creative pays nothing.
pub(super) fn pay_gourd_swing(game: &mut Game<'_>) {
    if game.creative {
        return;
    }
    if let Some(player) = game.player.as_mut() {
        player.health.food.add_exhaustion(2.0);
    }
}

pub(super) fn change_levels(game: &mut Game<'_>, delta: f32) {
    let old = game.experience.level;
    let progress = game.experience.progress + delta;
    let crossed = (progress + 1e-6).floor() as i32;
    game.experience.add_levels(crossed);
    game.experience.progress = (progress - crossed as f32).max(0.0);
    game.native_player_level_changed(old);
}
