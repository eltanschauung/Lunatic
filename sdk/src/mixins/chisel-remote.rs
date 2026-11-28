// SPDX-License-Identifier: GPL-3.0-or-later
fn hook(used: bool, game: &mut Game<'_>) -> bool {
    use crate::game::lunatic_chisel::Chisel as _;
    used || game.head_chisel(true)
}
