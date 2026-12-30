// SPDX-License-Identifier: GPL-3.0-or-later
fn attack(game: &mut crate::game::Game<'_>) -> std::ops::ControlFlow<bool> {
    use crate::game::lunatic_orbs::GameLunaticRuntimeExt as _;
    use crate::game::lunatic_weapons::GameLunaticWeaponsExt as _;
    if game.magic_is_bat() {
        crate::game::lunatic_bat_bite::clicked_remote(game);
        return std::ops::ControlFlow::Break(false);
    }
    if game.held().is_some_and(|stack| game.lunatic_spent(stack)) {
        return std::ops::ControlFlow::Continue(());
    }
    if game.lunatic_input() {
        std::ops::ControlFlow::Break(true)
    } else {
        std::ops::ControlFlow::Continue(())
    }
}
