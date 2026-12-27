// SPDX-License-Identifier: GPL-3.0-or-later
fn preserve_links(
    line: Text,
    message: &Message,
    font: &crate::font::Font,
    content: &Text,
    width: i32,
) -> Text {
    if message.source == ChatSource::Client
        && content.spans.iter().any(|span| {
            matches!(
                span.click_event(),
                Some(crate::text::ClickEvent::OpenFile(_))
            )
        })
    {
        // This line came from the client. Keep its original wrapped spans so
        // decoded chat metadata cannot strip the local file-link provenance.
        return font
            .wrap_components(content, width)
            .into_iter()
            .next()
            .unwrap_or(line);
    }
    line
}
