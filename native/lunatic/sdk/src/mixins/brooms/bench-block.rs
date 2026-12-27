fn bench_block(game: &mut Game<'_>, hit: &Hit) -> ::core::ops::ControlFlow<bool> {
    if broom_sdk::use_bench(game, hit) {
        ::core::ops::ControlFlow::Break(true)
    } else {
        ::core::ops::ControlFlow::Continue(())
    }
}
