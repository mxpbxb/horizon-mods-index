//! Jo'on's Purse: a bundle that says what Spend Wealth may spend. The things put in it are the
//! list. As it comes it spends only what is on the list; sneak and use it to switch to spending
//! everything but what is on the list, and back. Only what she carries in her own inventory is
//! ever spent: never anything in a backpack, a bundle or the purse itself. With no purse on her,
//! Spend Wealth spends whatever valuables she carries, as before.

use std::collections::HashSet;

use mod_api::{Compound, HostSide, HostTransaction, InteractionResult, ItemPart, ItemPlace, ItemStack, PlayerRef, ServerHost, Tag, Text, UseItemEvent};

pub const PURSE: &str = "lunatic:joon_purse";
const KEEP: &str = "lunatic:joon_keep";

/// What the purse lets her spend.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Filter {
    pub listed: HashSet<String>,
    /// Everything but the list, instead of only the list.
    pub keep: bool,
}

impl Filter {
    pub fn allows(&self, id: &str) -> bool {
        self.listed.contains(id) != self.keep
    }
}

fn custom(c: &Compound) -> Option<&Compound> {
    match c.get(&"minecraft:custom_data".into()) {
        Some(Tag::Compound(d)) => Some(d),
        _ => None,
    }
}

fn keeps(stack: &ItemStack) -> bool {
    stack.components().and_then(|c| custom(c.as_nbt()).map(|d| matches!(d.get(&KEEP.into()), Some(Tag::Byte(1)) | Some(Tag::Int(1))))).unwrap_or(false)
}

fn listed(stack: &ItemStack) -> HashSet<String> {
    let Some(c) = stack.components() else { return HashSet::new() };
    let Some(Tag::List(items)) = c.as_nbt().get(&"minecraft:bundle_contents".into()) else { return HashSet::new() };
    items
        .iter()
        .filter_map(|t| match t {
            Tag::Compound(i) => match i.get(&"id".into()) {
                Some(Tag::String(id)) => id.to_string().ok(),
                _ => None,
            },
            _ => None,
        })
        .collect()
}

/// The first purse in `p`'s inventory, as a filter.
pub fn of(host: &mut dyn ServerHost, p: PlayerRef) -> Option<Filter> {
    let slots = p.inventory_slots(host).unwrap_or_default();
    slots.into_iter().find(|(_, s)| s.item().id(host) == PURSE).map(|(_, s)| Filter { listed: listed(&s), keep: keeps(&s) })
}

fn mode_line(keep: bool) -> &'static str {
    if keep { "Spends everything but what is in it" } else { "Spends only what is in it" }
}

pub struct Purse;

impl ItemPart for Purse {
    fn item_subscribed(&self) -> &'static [Option<mod_api::HookId>] {
        &[Some(mod_api::HookId::UseItem)]
    }

    fn use_item(&self, host: HostSide<'_>, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else { return Some(InteractionResult::Success) };
        let player = host.player(event.player)?;
        let sneaking = player.entity().is_crouching(host).unwrap_or(false);
        let place = ItemPlace::PlayerHand { player: event.player, hand: event.hand };
        let stack = place.stack(host)?;
        let mut keep = keeps(&stack);
        if sneaking {
            keep = !keep;
            let _ = host.transaction(|host, tx| {
                place
                    .edit(host, tx, |s| {
                        let mut patch = s.components().map(|c| c.as_nbt().clone()).unwrap_or_default();
                        let mut data = custom(&patch).cloned().unwrap_or_default();
                        data.insert(KEEP.into(), Tag::Byte(i8::from(keep)));
                        patch.insert("minecraft:custom_data".into(), Tag::Compound(data));
                        let _ = s.set_components(patch);
                    })
                    .then_some(())
                    .ok_or(())
            });
        }
        let _ = player.action_bar(host, Text::literal(mode_line(keep)));
        Some(InteractionResult::Success)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_or_all_but_it() {
        let f = Filter { listed: ["minecraft:gold_ingot".to_string()].into(), keep: false };
        assert!(f.allows("minecraft:gold_ingot") && !f.allows("minecraft:diamond"));
        let k = Filter { keep: true, ..f };
        assert!(!k.allows("minecraft:gold_ingot") && k.allows("minecraft:diamond"));
    }
}
