// SPDX-License-Identifier: GPL-3.0-or-later
fn end_clicks(repeat: bool) -> bool {
    crate::game::lunatic_chisel::HANDLING_USE_CLICKS.set(false);
    repeat
}
