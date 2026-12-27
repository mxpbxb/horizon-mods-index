// SPDX-License-Identifier: GPL-3.0-or-later
fn quiet_starter_kit(after: &After) -> std::ops::ControlFlow<()> {
    if matches!(after, After::GivePickup(_))
        && crate::game::lunatic_races::GIVING_STARTER_KIT.get()
    {
        std::ops::ControlFlow::Break(())
    } else {
        std::ops::ControlFlow::Continue(())
    }
}
