// SPDX-License-Identifier: GPL-3.0-or-later
fn draw_magic_page(game: &mut Game<'_>, batch: &mut HudBatch, ox: f32, oy: f32) {
    let atlas = &game.gui.atlas;
    // Equipment, offhand, output and crafting are visible but disabled.
    for (x, y, w, h) in [
        (6., 6., 20., 74.),
        (75., 60., 20., 20.),
        (96., 14., 65., 45.),
    ] {
        batch.fill(atlas, ox + x, oy + y, w, h, rgba(30, 24, 40, 185));
    }
    batch.fill(atlas, ox + 96., oy + 5., 65., 10., rgba(198, 198, 198, 255));
    batch.text(
        atlas,
        "Magic",
        ox + 98.,
        oy + 6.,
        rgba(112, 63, 153, 255),
        false,
    );
    batch.text(
        atlas,
        "Locked",
        ox + 104.,
        oy + 30.,
        rgba(170, 160, 180, 255),
        false,
    );
    let hovered = game.magic_slot_at(batch);
    for i in 0..magic::PAGE_SIZE {
        let slot = i + game.magic.ui.page * magic::PAGE_SIZE;
        let (x, y) = game.slot_position(visual_slot(i));
        if hovered == Some(slot) {
            batch.fill(atlas, ox + x, oy + y, 16., 16., rgba(208, 180, 255, 80));
        }
        if game
            .magic
            .ui
            .drag
            .as_ref()
            .is_some_and(|(from, _)| *from == slot)
        {
            continue;
        }
        if let Some(id) = &game.magic.ui.inventory.ledger.slots[slot]
            && let Some(spell) = game.pack.magic_catalog.spells.get(id)
        {
            game.draw_spell_icon(batch, spell, ox + x, oy + y);
        }
    }
    let pages = game.magic_pages();
    if pages > 1 {
        batch.text(atlas, "<", ox + 126., oy + 65., u32::MAX, false);
        batch.text(atlas, ">", ox + 150., oy + 65., u32::MAX, false);
    }
    if !game.magic.ui.ready {
        batch.text(
            atlas,
            "Loading spells...",
            ox + 8.,
            oy + 73.,
            rgba(90, 63, 110, 255),
            false,
        );
    }
    game.draw_recipe_book(batch);
    if let Some((slot, _)) = &game.magic.ui.drag {
        if let Some(spell) = game.magic.ui.inventory.ledger.slots[*slot]
            .as_ref()
            .and_then(|id| game.pack.magic_catalog.spells.get(id))
        {
            game.draw_spell_icon(batch, spell, game.cursor.0 - 8., game.cursor.1 - 8.);
        }
    } else if let Some(spell) = hovered
        .and_then(|slot| game.magic.ui.inventory.ledger.slots[slot].as_ref())
        .and_then(|id| game.pack.magic_catalog.spells.get(id))
    {
        let level = game.character.as_ref().map_or(0, |character| {
            mod_lunatic::passive_spells::starting_level(&character.id, &spell.id)
        });
        if mod_lunatic::passive_spells::is_passive(&spell.id) {
            if let Some(numeral) = mod_lunatic::passive_spells::numeral(level) {
                game.draw_tooltip_lines(
                    batch,
                    &[
                        (spell.name.clone(), rgb(spell.color)),
                        (
                            format!("Level {numeral}"),
                            if level > 2 {
                                rgba(255, 255, 85, 255)
                            } else {
                                u32::MAX
                            },
                        ),
                    ],
                    game.cursor.0,
                    game.cursor.1,
                );
            }
        } else {
            let atlas = &game.gui.atlas;
            let cost = format!("Cost: {}", spell.hunger);
            let cost_width = atlas.font.width(&cost);
            let mut lines = vec![
                (
                    horizon_client::text::Text::literal(&spell.name),
                    rgb(spell.color),
                ),
                (
                    horizon_client::text::Text::literal(&cost),
                    rgba(170, 170, 170, 255),
                ),
            ];
            let width = (batch.width - 24.0).min(250.0).max(80.0);
            for text in atlas.font.split_formatted(
                &horizon_client::text::Text::literal(&spell.description),
                width,
            ) {
                lines.push((text, rgba(170, 170, 170, 255)));
            }
            let (tx, ty, tw, th) = Game::tooltip_geometry(
                atlas,
                &lines,
                game.cursor,
                (batch.width, batch.height),
                [cost_width + 12.0, 0.0],
            );
            game.tooltip_box(batch, None, tx, ty, tw, th);
            Game::tooltip_text(batch, atlas, &lines, tx, ty);
            if let Some(icon) = atlas.sprites.get("gui/sprites/hud/food_full").copied() {
                batch.rect_uv(tx + cost_width + 3.0, ty + 11.0, 9.0, 9.0, icon, u32::MAX);
            }
        }
    }
    if let Some(error) = &game.magic.ui.error {
        game.draw_tooltip_lines(
            batch,
            &[(error.clone(), rgba(255, 110, 110, 255))],
            ox + 8.,
            oy + 166.,
        );
    }
}
