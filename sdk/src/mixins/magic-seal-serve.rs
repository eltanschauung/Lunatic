// SPDX-License-Identifier: GPL-3.0-or-later
fn serve_seals(game: &mut Game<'_>) {
    if game.on("lunatic") {
        crate::game::magic::lunatic_magic_seal::serve(game);
    }
}
