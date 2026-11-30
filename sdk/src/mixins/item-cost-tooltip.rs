// SPDX-License-Identifier: GPL-3.0-or-later
fn restore_item_cost_style(
    mut elements: Option<Vec<Element>>,
    game: &Game<'_>,
    stack: &ItemStack,
) -> Option<Vec<Element>> {
    if game.on("lunatic")
        && let Some((styled, _)) = crate::game::lunatic_orbs::item_cost_line(game, &stack.item)
        && let Some(elements) = &mut elements
    {
        // The public tooltip text round trip drops GUI-only styling, including the XP outline.
        let cost = styled.plain();
        for element in elements {
            if let Element::Text(text, _) = element
                && text.plain() == cost
            {
                *text = styled;
                break;
            }
        }
    }
    elements
}
