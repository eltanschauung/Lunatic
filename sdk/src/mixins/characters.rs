// SPDX-License-Identifier: GPL-3.0-or-later
// Runs with the engine's character sync: tells the server half which character each player is. The
// name is the character's own, without the letter a second player of the same one gets.
fn lunatic_characters(game: &crate::game::Game<'_>) {
    for uuid in mod_lunatic::characters::wanted() {
        let character = game.character_for(uuid);
        let catalog = &game.pack.character_catalog;
        let named = character.and_then(|c| catalog.index(&c.id)).and_then(|i| catalog.get(i));
        mod_lunatic::characters::set(uuid, character.map(|c| c.id.clone()));
        mod_lunatic::characters::set_name(uuid, named.map(|c| c.name.clone()));
    }
}
