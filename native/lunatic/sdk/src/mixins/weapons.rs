// SPDX-License-Identifier: GPL-3.0-or-later
use crate::game::lunatic_orbs::GameLunaticRuntimeExt as _;
use crate::game::lunatic_races::GameLunaticRacesExt as _;
use super::{Game, lunatic_gourd_motion as gourd_motion, lunatic_projectile_motion as lunatic_motion, lunatic_yuuka_flight as lunatic_yuuka};
use horizon_client::projectiles::Projectile;
use horizon_core::geometry::Vec3;

#[derive(Clone, Copy)]
pub(super) struct Sound {
    event: &'static str,
    gain: f32,
}

impl Sound {
    pub(super) const fn new(event: &'static str, gain: f32) -> Self {
        Self { event, gain }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Action {
    pub(super) wear: u32,
    character: Option<&'static str>,
    sound: Option<Sound>,
}

impl Action {
    const NONE: Self = Self {
        character: None,
        wear: 0,
        sound: None,
    };

    const fn for_character(self, character: &'static str) -> Self {
        Self {
            character: Some(character),
            ..self
        }
    }

    const fn wearing(self, wear: u32) -> Self {
        Self { wear, ..self }
    }

    const fn sounding(event: &'static str, gain: f32) -> Self {
        Self {
            sound: Some(Sound::new(event, gain)),
            ..Self::NONE
        }
    }
}

pub(super) struct Weapon {
    pub(super) item: &'static str,
    pub(super) primary: Action,
    pub(super) alternate: Action,
    pub(super) passive: Action,
    pub(super) ignores_hurt_cooldown: bool,
    pub(super) break_effects: bool,
}

impl Weapon {
    const fn new(item: &'static str) -> Self {
        Self {
            item,
            primary: Action::NONE,
            alternate: Action::NONE,
            passive: Action::NONE,
            ignores_hurt_cooldown: true,
            break_effects: true,
        }
    }

    pub(super) fn attack(&self, alternate: bool) -> Action {
        if alternate {
            self.alternate
        } else {
            self.primary
        }
    }
}

pub(super) const PURIFICATION_ROD: Weapon = Weapon {
    primary: Action::sounding("item.purification_rod.activate", 0.6),
    ..Weapon::new("lunatic:purification_rod")
};
pub(super) const ROD_NO_TARGET: Sound = Sound::new("item.purification_rod.no_target", 0.6);

pub(super) const LAMPAD_TORCH: Weapon = Weapon {
    primary: Action::sounding("item.lampad_torch.shoot", 0.7),
    alternate: Action::sounding("item.lampad_torch.shoot", 0.7),
    ..Weapon::new("lunatic:lampad_torch")
};

pub(super) const IBUKI_GOURD: Weapon = Weapon {
    primary: Action::sounding("item.gourd.fire", 0.4).wearing(3),
    ..Weapon::new("lunatic:ibuki_gourd")
};
pub(super) const GOURD_REEL: Sound = Sound::new("item.gourd.reel", 0.8);

pub(super) const YUUKA_PARASOL: Weapon = Weapon {
    primary: Action::sounding("item.yuuka_parasol.fire", 0.55)
        .wearing(3)
        .for_character(super::lunatic_races::YUUKA),
    alternate: Action::sounding("item.yuuka_parasol.fire", 0.55)
        .wearing(3)
        .for_character(super::lunatic_races::YUUKA),
    passive: Action::sounding("item.yuuka_parasol.open", 0.5).wearing(3),
    ..Weapon::new("lunatic:yuuka_parasol")
};

pub(super) const KOISHI_KNIFE: Weapon = Weapon::new("lunatic:koishi_knife");
const WALL_PASSING_CHISEL: Weapon = Weapon::new(super::lunatic_chisel::ITEM);

pub(super) fn weapon(item: &str) -> Option<&'static Weapon> {
    [
        &PURIFICATION_ROD,
        &LAMPAD_TORCH,
        &IBUKI_GOURD,
        &YUUKA_PARASOL,
        &KOISHI_KNIFE,
        &WALL_PASSING_CHISEL,
    ]
    .into_iter()
    .find(|weapon| weapon.item == item)
}

pub(super) fn break_effects(item: &str) -> bool {
    weapon(item).is_none_or(|weapon| weapon.break_effects)
}

pub(super) fn projectile_weapon(projectile: &Projectile) -> Option<&'static Weapon> {
    if lunatic_motion::variant(projectile).is_some() {
        Some(&PURIFICATION_ROD)
    } else if lunatic_yuuka::ours(projectile) {
        Some(&YUUKA_PARASOL)
    } else if gourd_motion::ours(projectile) {
        Some(&IBUKI_GOURD)
    } else if projectile.kind.id().starts_with("lunatic:lampad_") {
        Some(&LAMPAD_TORCH)
    } else {
        None
    }
}

impl GameLunaticWeaponsExt for Game<'_> {
     fn lunatic_worn_stack(
        &mut self,
        stack: &horizon_client::items::ItemStack,
        amount: u32,
        hand: horizon_core::equipment_slot::EquipmentSlot,
    ) -> Option<horizon_client::items::ItemStack> {
        let mut next = stack.clone();
        if self.creative || amount == 0 {
            return Some(next);
        }
        let max = self
            .items()
            .get(&stack.item)
            .map_or(0, |item| item.max_damage);
        if max == 0 {
            return Some(next);
        }
        next.damage = next.damage.saturating_add(self.wear(stack, amount));
        if next.damage >= max {
            if break_effects(&next.item) {
                self.player_equipment_broke(hand, &next);
            } else {
                self.award_stat("broken", &next.item, 1);
            }
            None
        } else {
            Some(next)
        }
    }

     fn lunatic_wear_weapon(&mut self, weapon: &Weapon, action: Action, offhand: bool) {
        use horizon_core::equipment_slot::EquipmentSlot;
        let (slot, hand) = if offhand {
            (super::shield::OFFHAND_SLOT, EquipmentSlot::OffHand)
        } else {
            (self.selected, EquipmentSlot::MainHand)
        };
        if let Some(stack) = self
            .stack_in(slot)
            .filter(|s| s.item.as_ref() == weapon.item)
            .cloned()
        {
            *self.stack_in_mut(slot) = self.lunatic_worn_stack(&stack, action.wear, hand);
        }
    }

     fn lunatic_action_allowed(&self, action: Action) -> bool {
        action.character.is_none_or(|id| self.lunatic_is_character(id))
    }

     fn lunatic_weapon_sound(&mut self, sound: Sound, at: Vec3) {
        self.lunatic_sound(sound.event, at, sound.gain);
    }

     fn lunatic_action_sound(&mut self, action: Action, at: Vec3) {
        if let Some(sound) = action.sound {
            self.lunatic_weapon_sound(sound, at);
        }
    }
}

pub trait GameLunaticWeaponsExt {
    fn lunatic_worn_stack(
        &mut self,
        stack: &horizon_client::items::ItemStack,
        amount: u32,
        hand: horizon_core::equipment_slot::EquipmentSlot,
    ) -> Option<horizon_client::items::ItemStack>;
    fn lunatic_wear_weapon(&mut self, weapon: &Weapon, action: Action, offhand: bool);
    fn lunatic_action_allowed(&self, action: Action) -> bool;
    fn lunatic_weapon_sound(&mut self, sound: Sound, at: Vec3);
    fn lunatic_action_sound(&mut self, action: Action, at: Vec3);
}
