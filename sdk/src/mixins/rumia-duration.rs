// SPDX-License-Identifier: GPL-3.0-or-later
fn rumia_duration(
    game: &Game<'_>,
    batch: &mut HudBatch,
    origin: (f32, f32),
    image_width: i32,
) -> Option<Vec<(Text, u32)>> {
    let space = Game::effects_space(batch, [origin.0, origin.1], image_width as f32);
    let layout = game.built_container(batch).map_or_else(
        || inventory_effects::EffectsLayout::vanilla(space.available()),
        |layout| layout.effects_layout,
    );
    let mut panels = game.effect_panels(&space, &layout);
    for panel in &mut panels {
        if panel.effect.id == crate::game::lunatic_rumia::VISION {
            panel.duration = horizon_client::lang::get("effect.lunatic.rumia_until_dawn").to_string();
        }
    }
    let hovered = inventory_effects::paint(
        batch,
        &game.gui.atlas,
        &panels,
        [game.cursor.0 as i32, game.cursor.1 as i32],
    )?;
    Some(game.effect_tooltip(batch, hovered))
}
