fn promote(
    game: &mut crate::game::Game<'_>,
    context: &Context,
) -> core::ops::ControlFlow<super::commands::R<i32>> {
    use core::ops::ControlFlow::{Break, Continue};
    use horizon_client::{command::CommandError, text::Text};
    if context.literals.as_slice() != ["lunatic", "promote"] || !game.on("lunatic") {
        return Continue(());
    }
    let fail = |reason: &str| Break(Err(CommandError::new(Text::literal(reason))));
    if game.ui.registries.permission < 3 || game.remote.is_some() {
        return fail("Operator level 3 required.");
    }
    let Some(Arg::Str(name)) = context.args.first().map(|a| &a.value) else {
        return fail("Usage: /lunatic promote <player>");
    };
    match crate::game::character_sync::lunatic_promotion::promote(game, name.trim()) {
        Ok(message) => {
            game.feedback_unbroadcast(Text::literal(message));
            Break(Ok(1))
        }
        Err(reason) => fail(reason),
    }
}
