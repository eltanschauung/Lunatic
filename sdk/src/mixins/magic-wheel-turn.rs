// SPDX-License-Identifier: GPL-3.0-or-later
fn turn_magic_page(game: &mut crate::game::Game<'_>, delta: f32) -> core::ops::ControlFlow<bool> {
    if crate::game::magic::lunatic_magic_wheel::turn(game, delta) {
        core::ops::ControlFlow::Break(true)
    } else {
        core::ops::ControlFlow::Continue(())
    }
}
