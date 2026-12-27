fn promote(
    game: &mut crate::game::Game<'_>,
    context: &Context,
) -> core::ops::ControlFlow<super::commands::R<i32>> {
    use core::ops::ControlFlow::{Break, Continue};
    use horizon_client::{command::CommandError, text::Text};
    let spell = context.literals.as_slice() == ["lunatic", "spell"];
    let all = context.literals.as_slice() == ["lunatic", "all"];
    if !(spell || all || context.literals.as_slice() == ["lunatic", "promote"]) || !game.on("lunatic") {
        return Continue(());
    }
    let fail = |reason: &str| Break(Err(CommandError::new(Text::literal(reason))));
    if all {
        if game.ui.registries.permission < 2 || game.remote.is_some() {
            return fail("Operator level 2 required.");
        }
        let on = match context.args.first().map(|a| &a.value) {
            Some(Arg::Str(s)) if s.trim().eq_ignore_ascii_case("on") => true,
            Some(Arg::Str(s)) if s.trim().eq_ignore_ascii_case("off") => false,
            _ => return fail("Usage: /lunatic all <on|off>"),
        };
        ::mod_lunatic::all_mode::ask(game.native_acting_id(), on);
        let mut message = if on {
            "You have every character's abilities and passives".to_owned()
        } else {
            "Back to your own character's abilities (granted spells stay)".to_owned()
        };
        if on && let Ok((granted, _)) = crate::game::lunatic_spell_grant::grant(game, "all") {
            message = format!("{message}. {granted}");
        }
        game.feedback_unbroadcast(Text::literal(message));
        return Break(Ok(1));
    }
    if spell {
        if game.ui.registries.permission < 2 || game.remote.is_some() {
            return fail("Operator level 2 required.");
        }
        let Some(Arg::Str(asked)) = context.args.first().map(|a| &a.value) else {
            return fail("Usage: /lunatic spell <spell id, name or all>");
        };
        return match crate::game::lunatic_spell_grant::grant(game, asked) {
            Ok((message, count)) => {
                game.feedback_unbroadcast(Text::literal(message));
                Break(Ok(count))
            }
            Err(reason) => fail(&reason),
        };
    }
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

