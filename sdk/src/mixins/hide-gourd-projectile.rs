// Horizon adds every registered item to Creative search, even render-only items
// omitted from the mod's tab. Keep search metadata and permission flags aligned.
fn hook(creative: &mut Creative) {
    const HIDDEN: &str = "lunatic:gourd_projectile";
    creative
        .exported_search
        .retain(|(stack, _, _)| stack.item.as_ref() != HIDDEN);
    for exported in &mut creative.exported {
        while let Some(index) = exported
            .tab
            .items
            .iter()
            .position(|s| s.item.as_ref() == HIDDEN)
        {
            exported.tab.items.remove(index);
            exported.operator.remove(index);
        }
    }
}
