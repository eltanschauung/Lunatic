// SPDX-License-Identifier: GPL-3.0-or-later
// The mouse wheel turns the Magic page, once there are more spells than one page holds.
use super::Game;

thread_local! {
    /// What a smooth wheel has turned so far of a page.
    static TURNED: std::cell::Cell<f32> = const { std::cell::Cell::new(0.0) };
}

/// Whether the wheel was the page's.
pub(in crate::game) fn turn(game: &mut Game<'_>, delta: f32) -> bool {
    if !game.magic_page_open() {
        return false;
    }
    let last = game.magic_pages() - 1;
    if last == 0 {
        return false;
    }
    let turned = TURNED.get() + delta;
    TURNED.set(turned.fract());
    let page = game.magic.ui.page;
    let to = if turned >= 1.0 {
        page.saturating_sub(1)
    } else if turned <= -1.0 {
        (page + 1).min(last)
    } else {
        page
    };
    if to != page {
        game.magic.ui.page = to;
        game.magic.ui.drag = None;
    }
    true
}
