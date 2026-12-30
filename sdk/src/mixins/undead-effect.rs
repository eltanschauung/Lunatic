// SPDX-License-Identifier: GPL-3.0-or-later
fn undead_effect(
    game: &mut Game<'_>,
    action: &horizon_client::effects::EffectAction,
) -> core::ops::ControlFlow<()> {
    use horizon_client::effects::EffectAction;
    use mod_lunatic::undead::Doing;
    let doing = match action {
        EffectAction::Heal(n) => Doing::Heal(*n),
        EffectAction::Hurt("minecraft:magic" | "minecraft:indirect_magic", n) => Doing::Harm(*n),
        EffectAction::Poison => Doing::Poison,
        _ => return core::ops::ControlFlow::Continue(()),
    };
    let Some(id) = game.player.as_ref().map(|p| p.entity_id as u32) else {
        return core::ops::ControlFlow::Continue(());
    };
    let Some(instead) = mod_lunatic::undead::effect(id, doing) else {
        return core::ops::ControlFlow::Continue(());
    };
    let instead = match instead {
        Doing::Heal(n) => EffectAction::Heal(n),
        Doing::Harm(n) => EffectAction::Hurt("minecraft:magic", n),
        Doing::Poison => EffectAction::Poison,
    };
    mod_lunatic::undead::plainly(|| game.apply_effect_action(instead));
    core::ops::ControlFlow::Break(())
}
