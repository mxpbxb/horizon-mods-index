// SPDX-License-Identifier: GPL-3.0-or-later
fn gather_tooltip_components(
    game: &Game<'_>,
    stack: &ItemStack,
    lines: Vec<(horizon_client::text::Text, u32)>,
    images: Vec<TooltipImage>,
    width: f32,
    height: f32,
) -> Option<Vec<Element>> {
    use crate::game::lunatic_tooltip_data::{MAX_WIDTH, has_item_tooltip, item_lines};

    // ItemTooltip already projected these lines through the SDK before gathering.
    // Recover Lunatic's renderer-only styles by matching the data-driven originals
    // against their projections. Keep any lines that tooltip hooks changed.
    let mut styled: Vec<_> = item_lines(game, &stack.item)
        .into_iter()
        .filter(|(text, _)| text.spans.iter().any(|span| span.style.outline_color.is_some()))
        .filter_map(|(text, tint)| Some((text.try_into_api().ok()?, tint, text)))
        .collect();
    let mut originals = Vec::with_capacity(lines.len());
    let mut elements = Vec::with_capacity(lines.len());
    for (text, color) in lines {
        let projected = text.try_into_api().ok()?;
        originals.push((projected.clone(), color, text));
        elements.push(TooltipElement::Text(projected, color));
    }
    let index = usize::from(!elements.is_empty());
    let bundle = horizon_client::item_tooltip::bundle_tooltip(
        game.items(),
        stack,
        0.0,
        0.0,
        96.0,
        game.bundle_description_lines(),
    );
    let bundle = bundle
        .map(|layout| {
            stack.try_into_api().map(|stack| TooltipImage {
                source: mod_api::TooltipImageSource::Bundle(stack),
                size: [96.0, layout.height],
            })
        })
        .transpose()
        .ok()?;
    elements.splice(
        index..index,
        bundle.into_iter().chain(images).map(TooltipElement::Image),
    );
    let (mut max_width, mut cancel) = (-1, false);
    game.native_render_tooltip_gather_components(
        stack,
        width as i32,
        height as i32,
        &mut elements,
        &mut max_width,
        &mut cancel,
    );
    if cancel {
        return None;
    }
    if has_item_tooltip(game, &stack.item) {
        let available = (width as i32 - 16).clamp(1, MAX_WIDTH);
        max_width = if max_width < 0 {
            available
        } else {
            max_width.min(available)
        };
    }
    let font = &game.gui.atlas.font;
    let mut result = Vec::new();
    for element in elements {
        match element {
            TooltipElement::Text(text, color) => {
                let matches = |(original, tint, _): &(mod_api::Text, u32, _)| {
                    *tint == color && *original == text
                };
                let text = if let Some(index) = styled.iter().position(matches) {
                    styled.remove(index).2
                } else if let Some(index) = originals
                    .iter()
                    .position(matches)
                {
                    originals.remove(index).2
                } else {
                    text.try_into_engine(&()).ok()?
                };
                if max_width < 0 {
                    result.push(Element::Text(text.resolve_legacy(), color));
                } else {
                    result.extend(
                        font.split(&text.resolve_legacy(), max_width as f32)
                            .into_iter()
                            .map(|line| Element::Text(line, color)),
                    );
                }
            }
            TooltipElement::Image(image) => {
                if let Some(size) = tooltip_component_size(Some(image.size)) {
                    result.push(Element::Image(TooltipImage { size, ..image }));
                }
            }
        }
    }
    Some(result)
}
