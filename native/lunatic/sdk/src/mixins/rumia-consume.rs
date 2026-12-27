// SPDX-License-Identifier: GPL-3.0-or-later
fn finish_consuming(
    game: &mut Game<'_>,
    info: &ItemInfo,
    consumable: &ItemConsumable,
    stack: &ItemStack,
) {
    use crate::game::lunatic_rumia::{Meal, meal};

    let meal = meal(game, stack);
    let mut adjusted;
    let consumable = if let Some(meal) = &meal {
        adjusted = consumable.clone();
        if meal.raw() {
            adjusted.sound = "minecraft:entity.fox.eat".into();
        }
        if matches!(meal, Meal::Rotten) {
            adjusted.effects.clear();
        } else if meal.raw() {
            adjusted.effects.retain_mut(|effect| {
                if let ConsumeEffect::ApplyEffects { effects, .. } = effect {
                    effects.retain(|spec| {
                        !matches!(
                            spec.id.strip_prefix("minecraft:").unwrap_or(&spec.id),
                            "nausea" | "hunger"
                        )
                    });
                    return !effects.is_empty();
                }
                true
            });
        }
        &adjusted
    } else {
        consumable
    };
    game.emit_consume(consumable, stack, 16);
    // ServerPlayer: the used statistic and the consume_item trigger.
    game.award_stat("used", &stack.item, 1);
    game.trigger_item("minecraft:consume_item", stack);
    // FoodProperties.onConsume, the player's one ConsumableListener.
    if let Some((nutrition, saturation)) = horizon_client::item_sync::food(stack, info.food) {
        let nutrition = meal
            .as_ref()
            .map_or(nutrition as i32, |meal| meal.nutrition(game, nutrition));
        let at = game.feet();
        let pitch = game.world.random.triangle_float(1.0, 0.4);
        game.audio.play(&consumable.sound, at, 1.0, pitch);
        if let Some(p) = game.player.as_mut() {
            // FoodData.eat(nutrition, saturation)
            let food = &mut p.health.food;
            food.food = (food.food + nutrition).clamp(0, food.max_food);
            food.saturation = (food.saturation + saturation).clamp(0.0, food.food as f32);
        }
        if let Some(meal) = &meal {
            meal.after_eating(game);
        }
        // Mth.randomBetween(random, 0.9, 1.0)
        let pitch = game.world.random.next_float() * (1.0f32 - 0.9f32) + 0.9;
        game.audio
            .play("minecraft:entity.player.burp", game.feet(), 0.5, pitch);
    }
    // SuspiciousStewEffects.onConsume, a ConsumableListener: each entry is
    // added as a `MobEffectInstance(effect, duration)` (amplifier 0).
    if let Some(data) = stack.extra.as_deref() {
        for (id, duration) in &data.stew_effects {
            if let Some(def) = horizon_client::brewing::effect(id) {
                game.add_player_effect(horizon_client::effects::EffectInstance::new(
                    def.id, *duration, 0,
                ));
            }
        }
    }
    // Consumable.onConsume applies these entries on the logical server only;
    // the client's listener, particles and sounds above still run there.
    if game.is_logical_server() {
        for effect in &consumable.effects {
            game.apply_consume_effect(stack, effect, None);
        }
    }
    let event = if consumable.animation == UseAnimation::Drink {
        "minecraft:drink"
    } else {
        "minecraft:eat"
    };
    game.post_entity_event(event, Who::Player);
    // ItemStack.consume, then UseRemainder.convertIntoRemainder: nothing
    // with infinite materials, the hand when emptied, else the inventory
    // (ServerPlayer.handleExtraItemsCreatedOnUse) or a drop.
    game.consume_held();
    let remainder = horizon_client::item_sync::use_remainder(stack, info.use_remainder.clone());
    game.apply_use_remainder(remainder.as_deref(), stack.count);
}
