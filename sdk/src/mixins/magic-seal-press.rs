// SPDX-License-Identifier: GPL-3.0-or-later
fn seal_a_spell(game: &mut Game<'_>, right: bool) -> std::ops::ControlFlow<()> {
    if crate::game::magic::lunatic_magic_seal::press(game, right) {
        std::ops::ControlFlow::Break(())
    } else {
        std::ops::ControlFlow::Continue(())
    }
}
