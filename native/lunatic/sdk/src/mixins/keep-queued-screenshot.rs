// SPDX-License-Identifier: GPL-3.0-or-later
fn keep_queued_screenshot(
    game: &crate::game::Game<'_>,
) -> std::ops::ControlFlow<Option<std::path::PathBuf>> {
    if let Some(request) = game
        .renderer
        .as_ref()
        .and_then(|renderer| renderer.screenshot.as_ref())
        && game.ui.screenshot_messages.contains(&request.path)
    {
        // Two key events in one frame must leave the original capture queued.
        return std::ops::ControlFlow::Break(Some(request.path.clone()));
    }
    std::ops::ControlFlow::Continue(())
}
