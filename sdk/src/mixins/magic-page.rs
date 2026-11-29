// SPDX-License-Identifier: GPL-3.0-or-later
fn draw_magic_page(game: &mut Game<'_>, batch: &mut HudBatch, ox: f32, oy: f32) {
    let atlas = &game.gui.atlas;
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
            game.draw_spell_tooltip(batch, spell);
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
