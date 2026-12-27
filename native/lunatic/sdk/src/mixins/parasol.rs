// SPDX-License-Identifier: GPL-3.0-or-later
pub(super) fn normalize(stack: &mut horizon_client::items::ItemStack) {
    if stack.item.as_ref() == "lunatic:yuuka_parasol"
        && stack.enchantment_level("minecraft:knockback") == 3
    {
        stack
            .data_mut()
            .enchantments
            .retain(|(id, _)| id.as_ref() != "minecraft:knockback");
    }
}
