// SPDX-License-Identifier: GPL-3.0-or-later
fn sync(game: &mut Game<'_>) {
    if game.remote.is_some() || !game.on("lunatic") || game.player.is_none() {
        return;
    }
    let uuid = game.native_acting_id();
    if let Some(player) = game.player(uuid) {
        // Starting mastery belongs to the selected character. Clear the effective
        // attachment while selection is pending, just as the spell ledger waits.
        if !game.character_choice_confirmed(uuid) {
            mod_lunatic::passive_spells::sync(game, player, None);
            return;
        }
        let character = game
            .character_for(uuid)
            .or_else(|| {
                game.lan_acting
                    .is_none()
                    .then_some(game.character.as_ref())
                    .flatten()
            })
            .map(|character| character.id.clone());
        if mod_lunatic::passive_spells::sync(game, player, character.as_deref())
            && let Some(character) = character.as_deref()
        {
            game.magic_grant_spell(uuid, character, mod_lunatic::passive_spells::BROOM_MASTERY);
        }
    }
}
