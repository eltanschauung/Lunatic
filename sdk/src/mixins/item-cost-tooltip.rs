// SPDX-License-Identifier: GPL-3.0-or-later
fn restore_item_tooltip_style(
    converted: horizon_client::text::Text,
    game: &Game<'_>,
    stack: &ItemStack,
) -> horizon_client::text::Text {
    use crate::game::lunatic_tooltip_data::item_lines;

    // The public component supports ordinary colors but drops the GUI-only XP outline.
    // Compare the API projection so tooltip hooks can still edit or replace a line.
    for (original, _) in item_lines(game, &stack.item) {
        if original
            .clone()
            .into_spans()
            .iter()
            .any(|span| span.style.outline_color.is_some())
            && original
                .try_into_api()
                .ok()
                .and_then(|projected| {
                    let simplified: horizon_client::text::Text =
                        projected.try_into_engine(&()).ok()?;
                    Some(simplified.into_spans() == converted.clone().into_spans())
                })
                .unwrap_or(false)
        {
            return original;
        }
    }
    converted
}
