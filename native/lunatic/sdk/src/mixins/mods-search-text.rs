fn mods_search_text(
    game: &mut crate::game::Game<'_>,
    words: &[&str],
    line: &str,
) -> ::core::ops::ControlFlow<Result<Handled>> {
    if words.first() == Some(&"type")
        && game.title.is_some()
        && game.screen == crate::game::Screen::Options
        && game.ui.options.page() == horizon_client::options_ui::Page::Mods
        && game.ui.options.typing()
    {
        let text = line.trim_start().strip_prefix("type ").unwrap_or_default();
        if text == "\\b" {
            if let Err(error) = game.options_key(winit::keyboard::KeyCode::Backspace, None) {
                return ::core::ops::ControlFlow::Break(Err(error));
            }
        } else {
            game.ui.options.type_text(&game.gui.atlas, text);
        }
        return ::core::ops::ControlFlow::Break(Ok(Handled::Reply(serde_json::json!({
            "ok": true,
        }))));
    }
    ::core::ops::ControlFlow::Continue(())
}
