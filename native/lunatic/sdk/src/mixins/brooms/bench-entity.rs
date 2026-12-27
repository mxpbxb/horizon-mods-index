fn bench_entity(game: &mut Game<'_>, index: usize) -> ::core::ops::ControlFlow<bool> {
    if broom_sdk::use_bench_broom(game, index) {
        ::core::ops::ControlFlow::Break(true)
    } else {
        ::core::ops::ControlFlow::Continue(())
    }
}
