// SPDX-License-Identifier: GPL-3.0-or-later
fn tooltip(game: &crate::game::Game<'_>, stack: &ItemStack, lines: &mut Vec<(Text, u32)>) {
    lines.extend(crate::game::lunatic_tooltip_data::item_lines(game, &stack.item));
}
