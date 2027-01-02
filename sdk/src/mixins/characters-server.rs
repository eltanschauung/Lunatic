// SPDX-License-Identifier: GPL-3.0-or-later
// The same on a dedicated server, which never runs the client's character sync (`characters.rs`):
// without this its server half knows nobody's character.
fn lunatic_characters_server(game: &crate::game::Game<'_>) {
    if game.options.dedicated.is_none() {
        return;
    }
    for uuid in mod_lunatic::characters::wanted() {
        let character = game.character_for(uuid);
        let catalog = &game.pack.character_catalog;
        let named = character.and_then(|c| catalog.index(&c.id)).and_then(|i| catalog.get(i));
        mod_lunatic::characters::set(uuid, character.map(|c| c.id.clone()));
        mod_lunatic::characters::set_name(uuid, named.map(|c| c.name.clone()));
    }
}
