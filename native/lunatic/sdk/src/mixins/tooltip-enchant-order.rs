// SPDX-License-Identifier: GPL-3.0-or-later
fn soulbound_last(
    mut lines: Vec<(String, bool)>,
    game: &Game<'_>,
    stack: &ItemStack,
) -> Vec<(String, bool)> {
    let level = stack.enchantment_level("lunatic:soulbound");
    if game.on("lunatic") && level > 0 {
        let soulbound = game
            .active_enchantment_definitions()
            .full_name("lunatic:soulbound", level);
        if let Some(index) = lines.iter().position(|line| *line == soulbound) {
            let line = lines.remove(index);
            lines.push(line);
        }
    }
    lines
}
