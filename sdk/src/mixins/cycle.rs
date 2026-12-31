// SPDX-License-Identifier: GPL-3.0-or-later
fn cycle(game: &mut crate::game::Game<'_>, stack: &ItemStack) -> std::ops::ControlFlow<Option<bool>> {
    use crate::game::lunatic_orbs::GameLunaticRuntimeExt as _;
    use crate::game::lunatic_races::GameLunaticRacesExt as _;
    use crate::game::lunatic_broom_manual;
    use crate::game::lunatic_weapons::GameLunaticWeaponsExt as _;
    if game.lunatic_spent(stack) {
        if game.remote.is_none() {
            game.lunatic_notice(::mod_lunatic::wear::WORN_OUT);
        }
        return std::ops::ControlFlow::Break(Some(false));
    }
    if game.on("lunatic") && stack.item.as_ref() == lunatic_broom_manual::ITEM {
        return std::ops::ControlFlow::Break(Some(lunatic_broom_manual::read(game)));
    }
    if crate::game::lunatic_point_item::use_point(game, stack) {
        return std::ops::ControlFlow::Break(Some(true));
    }
    use crate::game::lunatic_parasol::GameLunaticParasolFloatExt as _;
    if game.on("lunatic") && stack.item.as_ref() == "lunatic:yuuka_parasol"
        && let Some(hand) = game.lunatic_parasol_attack_hand(true)
    {
        use crate::game::lunatic_yuuka::GameLunaticYuukaExt as _;
        if game.remote.is_none() && !game.lunatic_waits(crate::game::lunatic_yuuka::Charging::Parasol(hand, true)) {
            game.lunatic_yuuka_fire(hand, true);
        }
        return std::ops::ControlFlow::Break(Some(true));
    }
    let mut claimed = game.lunatic_fan_boost(stack);
    if !claimed {
        game.lunatic_cycle(stack, &mut claimed);
    }
    if claimed {
        std::ops::ControlFlow::Break(Some(true))
    } else {
        std::ops::ControlFlow::Continue(())
    }
}
