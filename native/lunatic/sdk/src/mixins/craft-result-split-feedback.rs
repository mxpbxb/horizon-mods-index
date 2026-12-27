fn skip_craft_result_split_feedback(
    ops: &[(Option<usize>, i32, horizon_client::menu::Input)],
) -> ::core::ops::ControlFlow<Option<(usize, u32, u32)>> {
    // Slot 200 is a computed crafting result. The click can take it,
    // but there is no mutable inventory stack for split feedback to inspect.
    if let [(Some(200), 1, horizon_client::menu::Input::Pickup)] = ops {
        return ::core::ops::ControlFlow::Break(None);
    }
    ::core::ops::ControlFlow::Continue(())
}
