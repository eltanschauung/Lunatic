// SPDX-License-Identifier: GPL-3.0-or-later
fn visible_recipe_book_rect(game: &Game<'_>) -> std::ops::ControlFlow<Option<[f32; 4]>> {
    // Magic replaces the personal inventory's vanilla recipe book. A saved
    // book-open flag still applies at the crafting table, where the book is visible.
    if game.magic_available() {
        std::ops::ControlFlow::Break(None)
    } else {
        std::ops::ControlFlow::Continue(())
    }
}
