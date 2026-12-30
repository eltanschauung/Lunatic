// SPDX-License-Identifier: GPL-3.0-or-later
fn purse_tooltip(game: &mut crate::game::Game<'_>, batch: &mut HudBatch, layout: &horizon_client::bundle::TooltipLayout) -> std::ops::ControlFlow<()> {
    let Some(full) = ::mod_lunatic::purse::take_shown().filter(|_| !layout.slots.is_empty()) else {
        return std::ops::ControlFlow::Continue(());
    };
    let mut layout = layout.clone();
    layout.fill = (full * 94.0).trunc().clamp(0.0, 94.0);
    layout.full = full >= 1.0;
    layout.label = layout.full.then_some("item.minecraft.bundle.full");
    game.draw_bundle_tooltip(batch, &layout);
    std::ops::ControlFlow::Break(())
}
