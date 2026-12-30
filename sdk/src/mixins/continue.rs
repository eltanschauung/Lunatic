// SPDX-License-Identifier: GPL-3.0-or-later
fn held_attack(game: &mut crate::game::Game<'_>) -> std::ops::ControlFlow<()> {
    use crate::game::lunatic_orbs::GameLunaticRuntimeExt as _;
    use crate::game::lunatic_weapons::GameLunaticWeaponsExt as _;
    if game.held().is_some_and(|stack| game.lunatic_spent(stack)) {
        return std::ops::ControlFlow::Continue(());
    }
    if game.lunatic_continue() {
        std::ops::ControlFlow::Break(())
    } else {
        std::ops::ControlFlow::Continue(())
    }
}
