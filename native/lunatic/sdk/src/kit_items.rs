//! Character items with a use of their own: Kaguya's Hourai Elixir (five seconds of Resistance V,
//! then a long recharge) and Patchouli's Grimoire: a use, and
//! Touhou Items fires its danmaku ([`TOME_FIRE_TAG`]); a sneaking use asks for a card
//! ([`TOME_CARD_TAG`]).

use mod_api::{HostSide, InteractionResult, ItemPart, ServerHost, Text, UseItemEvent};

pub const ELIXIR: &str = "lunatic:hourai_elixir";
pub const TOME: &str = "lunatic:patchouli_grimoire";
const KAGUYA: &str = "lunatic:houraisan_kaguya";
const PATCHOULI: &str = "lunatic:patchouli_knowledge";
pub const TOME_FIRE_TAG: &str = "thkaguyamod.tome_fire";
pub const TOME_CARD_TAG: &str = "thkaguyamod.tome_card";
pub const ELIXIR_TICKS: i32 = 100;
pub const ELIXIR_RECHARGE: i32 = 20 * 60 * 10;

fn is(host: &dyn ServerHost, player: u128, who: &str) -> bool {
    let _ = host;
    crate::all_mode::is(player) || crate::characters::of(player).as_deref() == Some(who)
}

pub struct Elixir;

impl ItemPart for Elixir {
    fn item_subscribed(&self) -> &'static [Option<mod_api::HookId>] {
        &[Some(mod_api::HookId::UseItem)]
    }

    fn use_item(&self, host: HostSide<'_>, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else { return Some(InteractionResult::Success) };
        let player = host.player(event.player)?;
        if !is(host, event.player, KAGUYA) {
            let _ = player.action_bar(host, Text::literal("Only Kaguya can drink this"));
            return Some(InteractionResult::Fail);
        }
        if player.has_item_cooldown(host, ELIXIR).unwrap_or(false) {
            return Some(InteractionResult::Fail);
        }
        if let (Some(living), Some(key)) = (host.living(player.entity()), host.effect_key("minecraft:resistance")) {
            living.add_effect(host, &mod_api::ActiveEffect::new(key, ELIXIR_TICKS, 4, false, true, true));
        }
        let _ = player.set_item_cooldown(host, ELIXIR, ELIXIR_RECHARGE);
        if let (Some(level), Some(at)) = (player.entity().level(host), player.entity().position(host)) {
            level.play_sound(host, "minecraft:entity.generic.drink", at, mod_api::SoundSource::Players, 1.0, 1.2);
        }
        let _ = player.action_bar(host, Text::literal("Hourai Elixir: nothing can touch you for 5 seconds"));
        Some(InteractionResult::Success)
    }
}

pub struct Tome;

impl ItemPart for Tome {
    fn item_subscribed(&self) -> &'static [Option<mod_api::HookId>] {
        &[Some(mod_api::HookId::UseItem)]
    }

    fn use_item(&self, host: HostSide<'_>, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else { return Some(InteractionResult::Success) };
        let player = host.player(event.player)?;
        if !is(host, event.player, PATCHOULI) {
            let _ = player.action_bar(host, Text::literal("Only Patchouli can read this"));
            return Some(InteractionResult::Fail);
        }
        if player.entity().is_crouching(host).unwrap_or(false) {
            let _ = player.entity().add_tag(host, TOME_CARD_TAG);
            return Some(InteractionResult::Success);
        }
        let _ = player.entity().add_tag(host, TOME_FIRE_TAG);
        Some(InteractionResult::Success)
    }
}
