// SPDX-License-Identifier: GPL-3.0-or-later
fn restore_chisel_xp_style(
    mut elements: Option<Vec<Element>>,
    game: &Game<'_>,
    stack: &ItemStack,
) -> Option<Vec<Element>> {
    use crate::game::lunatic_chisel::{ITEM, LEVEL_COST};
    if stack.item.as_ref() == ITEM
        && game.on("lunatic")
        && let Some(elements) = &mut elements
    {
        // The public tooltip text round trip drops GUI-only styling, including the XP outline.
        let styled = game.xp_cost_tooltip(LEVEL_COST);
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
