// SPDX-License-Identifier: GPL-3.0-or-later
fn reject_passive_cast(bytes: &[u8]) -> std::ops::ControlFlow<()> {
    if matches!(Request::decode(bytes), Some(Request::Cast { id }) if mod_lunatic::passive_spells::is_passive(&id))
    {
        std::ops::ControlFlow::Break(())
    } else {
        std::ops::ControlFlow::Continue(())
    }
}
