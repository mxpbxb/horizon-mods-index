// SPDX-License-Identifier: GPL-3.0-or-later
fn reject_passive_cast(request: &Request) -> std::ops::ControlFlow<()> {
    if matches!(request, Request::Cast { id } if mod_lunatic::passive_spells::is_passive(id)) {
        std::ops::ControlFlow::Break(())
    } else {
        std::ops::ControlFlow::Continue(())
    }
}
