// SPDX-License-Identifier: GPL-3.0-or-later
fn draw_spell_tooltip(game: &Game<'_>, batch: &mut HudBatch, spell: &Spell) {
    use crate::game::lunatic_tooltip_data::{GRAY, cost_text, ranked_description, spell_price};
    use horizon_client::text::Text;
    use mod_lunatic::passive_spells::{LEVELS, is_passive, numeral};

    let mut title = spell.name.clone();
    let mut description = spell.description.clone();
    let passive = is_passive(&spell.id);
    if passive {
        let holder = game
            .remote
            .as_ref()
            .map(|remote| mod_api::Holder::Player(remote.profile()));
        let attachments = match (&game.remote, holder) {
            (Some(remote), Some(holder)) => remote.attachments.get(&holder),
            _ => Some(&game.player_state.attachments),
        };
        let level = attachments
            .and_then(|map| map.entry(LEVELS.namespace, LEVELS.name).ok().flatten())
            .and_then(|entry| entry.read(&LEVELS).ok())
            .and_then(|levels| levels.get(&spell.id).copied())
            .unwrap_or(0);
        if let Some(rank) = numeral(level) {
            title.push(' ');
            title.push_str(rank);
        }
        if let Some(rank_description) = ranked_description(game, &spell.id, level) {
            description = rank_description;
        }
    }

    let atlas = &game.gui.atlas;
    let mut lines = vec![(Text::literal(title), rgb(spell.color))];
    if !passive {
        let mut price = spell_price(game, &spell.id).unwrap_or_else(|| cost_text(game, spell.price()));
        if let Some(more) = ::mod_lunatic::spell_prices::also(&spell.id) {
            price = price.append(Text::literal(more));
        }
        lines.push((price, GRAY));
    }
    let width =
        (batch.width - 24.0).clamp(1.0, crate::game::lunatic_tooltip_data::MAX_WIDTH as f32);
    lines.extend(
        atlas
            .font
            .split_formatted(&Text::literal(description), width)
            .into_iter()
            .map(|text| (text, GRAY)),
    );
    if ::mod_lunatic::company::told(&spell.id) {
        use mod_lunatic::company::{COMPANY, under};
        let holder = game.remote.as_ref().map(|remote| mod_api::Holder::Player(remote.profile()));
        let attachments = match (&game.remote, holder) {
            (Some(remote), Some(holder)) => remote.attachments.get(&holder),
            _ => Some(&game.player_state.attachments),
        };
        let told = attachments
            .and_then(|map| map.entry(COMPANY.namespace, COMPANY.name).ok().flatten())
            .and_then(|entry| entry.read(&COMPANY).ok()).cloned();
        for line in under(&spell.id, told) {
            lines.extend(atlas.font.split_formatted(&Text::literal(line), width).into_iter().map(|text| (text, 0xFFFF_FFFF)));
        }
    }
    let (x, y, width, height) = Game::tooltip_geometry(
        atlas,
        &lines,
        game.cursor,
        (batch.width, batch.height),
        [0.0, 0.0],
    );
    game.tooltip_box(batch, None, x, y, width, height);
    Game::tooltip_text(batch, atlas, &lines, x, y);
}
