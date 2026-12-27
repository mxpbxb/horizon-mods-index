fn mods_search_keyboard(
    game: &mut crate::game::Game<'_>,
    text: Option<&str>,
) -> ::core::ops::ControlFlow<Result<()>> {
    use ::core::ops::ControlFlow;

    if game.ui.options.page() != horizon_client::options_ui::Page::Mods
        || !game.ui.options.typing()
    {
        return ControlFlow::Continue(());
    }
    // Mods has its own edit box. Options' generic key handler sends text to
    // the settings search, while Backspace and the arrows already reach Mods.
    let typed: String = text
        .unwrap_or_default()
        .chars()
        .filter(|character| !character.is_control())
        .collect();
    if typed.is_empty() {
        return ControlFlow::Continue(());
    }
    game.ui.options.type_text(&game.gui.atlas, &typed);
    ControlFlow::Break(Ok(()))
}
