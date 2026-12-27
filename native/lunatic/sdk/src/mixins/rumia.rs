// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Game, lunatic_races::GameLunaticRacesExt as _};
use horizon_client::{effects::EffectInstance, entities::Experience, items::ItemStack};
use horizon_core::random::RandomSource;

pub(super) const VISION: &str = "lunatic:rumia_night_vision";
const REGEN_COOLDOWN: &str = "lunatic:rumia_raw_meat_regeneration";

pub(super) enum Meal {
    Raw(&'static str),
    Rotten,
    Cooked,
    Other,
}

pub(super) fn meal(game: &Game<'_>, stack: &ItemStack) -> Option<Meal> {
    if !game.lunatic_is_character("lunatic:rumia") {
        return None;
    }
    Some(match stack.item.as_ref() {
        "minecraft:beef" => Meal::Raw("minecraft:cooked_beef"),
        "minecraft:porkchop" => Meal::Raw("minecraft:cooked_porkchop"),
        "minecraft:chicken" => Meal::Raw("minecraft:cooked_chicken"),
        "minecraft:mutton" => Meal::Raw("minecraft:cooked_mutton"),
        "minecraft:rabbit" => Meal::Raw("minecraft:cooked_rabbit"),
        "minecraft:cod" => Meal::Raw("minecraft:cooked_cod"),
        "minecraft:salmon" => Meal::Raw("minecraft:cooked_salmon"),
        "minecraft:tropical_fish" => Meal::Raw("minecraft:cooked_cod"),
        "minecraft:pufferfish" => Meal::Raw("minecraft:cooked_cod"),
        "minecraft:rotten_flesh" => Meal::Rotten,
        "minecraft:cooked_beef"
        | "minecraft:cooked_porkchop"
        | "minecraft:cooked_chicken"
        | "minecraft:cooked_mutton"
        | "minecraft:cooked_rabbit"
        | "minecraft:cooked_cod"
        | "minecraft:cooked_salmon" => Meal::Cooked,
        // Lunatic's all mode lends Rumia's diet without its price for other food.
        _ if super::lunatic_tooltip_data::acting_character(game).is_none_or(|c| c.id != "lunatic:rumia") => Meal::Cooked,
        _ => Meal::Other,
    })
}

impl Meal {
    pub(super) fn raw(&self) -> bool {
        matches!(self, Self::Raw(_) | Self::Rotten)
    }

    pub(super) fn nutrition(&self, game: &Game<'_>, original: u32) -> i32 {
        let cooked = |id| {
            game.items()
                .get(id)
                .and_then(|info| info.food)
                .map_or(original, |(n, _)| n)
        };
        let value = match *self {
            Self::Raw(id) => cooked(id) as f64 * 1.25,
            Self::Rotten => cooked("minecraft:cooked_beef") as f64 * 0.75,
            Self::Cooked => original as f64,
            Self::Other => original as f64 * 0.65,
        };
        value.round() as i32
    }

    pub(super) fn after_eating(&self, game: &mut Game<'_>) {
        if game.remote.is_some() || matches!(self, Self::Cooked) {
            return;
        }
        let raw = self.raw();
        let percent = 15 + game.world.random.next_int_bound(16).unwrap_or(0);
        let xp = (f64::from(Experience::needed(game.experience.level)) * f64::from(percent) / 100.0)
            .round() as i32;
        game.apply_experience_points(if raw { xp.max(1) } else { -xp.max(1) });
        if !raw {
            if game.world.random.next_int_bound(3) == Ok(0) {
                game.add_player_effect(EffectInstance::new("nausea", 600, 0));
                game.add_player_effect(EffectInstance::new("slowness", 200, 0));
            }
            return;
        }
        if !game
            .cooldowns
            .remaining()
            .any(|(key, _)| key.as_ref() == REGEN_COOLDOWN)
        {
            game.add_player_effect(EffectInstance::new("regeneration", 200, 0));
            game.add_cooldown(REGEN_COOLDOWN.into(), 1200);
        }
        let time = game.world.day_time.rem_euclid(24000);
        if game.world.shape.sky_light && time >= 13000 {
            let new = game.potions.effects.get(VISION).is_none();
            let mut effect = EffectInstance::new(VISION, -1, 0);
            effect.show_icon = true;
            game.add_player_effect(effect);
            if new {
                let uuid = game.native_acting_id();
                if let Some(player) = game.player(uuid) {
                    game.player_play_sound(
                        player,
                        "minecraft:block.amethyst_block.fall",
                        mod_api::SoundSource::Master,
                        2.0,
                        1.0,
                    );
                }
            }
        }
    }
}
