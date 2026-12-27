fn chat_url(content: horizon_client::text::Text) -> horizon_client::text::Text {
    use horizon_client::text::{ClickEvent, Text};

    let mut spans = Vec::new();
    let mut changed = false;
    for span in &content.spans {
        if span.style.click.is_some() || span.style.inline_object.is_some() {
            spans.push(span.clone());
            continue;
        }
        let mut tail = span.text.as_str();
        for word in span.text.split_whitespace() {
            let candidate = word.trim_start_matches(['(', '[', '<', '"', '\'']);
            let Some(address) = candidate.strip_prefix("https://").or_else(|| candidate.strip_prefix("http://")) else {
                continue;
            };
            let url = candidate.trim_end_matches(['.', ',', '!', '?', ';', ')', ']', '>', '"', '\'']);
            let host = address.split(['/', '?', '#']).next().unwrap_or_default();
            if host.is_empty() || !host.bytes().next().is_some_and(|b| b.is_ascii_alphanumeric() || b == b'[')
                || url.chars().any(char::is_control)
            {
                continue;
            }
            let start = candidate.as_ptr() as usize - tail.as_ptr() as usize;
            if start > 0 {
                spans.push(span.with_text(&tail[..start]));
            }
            let mut link = span.with_text(url);
            link.style.click = Some(ClickEvent::OpenUrl(url.to_owned()));
            link.style.underlined = Some(true);
            spans.push(link);
            changed = true;
            tail = &tail[start + url.len()..];
        }
        if !tail.is_empty() {
            spans.push(span.with_text(tail));
        }
    }
    if changed { Text::from_spans(spans) } else { content }
}
