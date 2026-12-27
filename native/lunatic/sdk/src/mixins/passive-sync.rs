// SPDX-License-Identifier: GPL-3.0-or-later
fn sync(game: &mut Game<'_>) {
    if game.remote.is_some() || !game.on("lunatic") || game.player.is_none() {
        return;
    }
    let uuid = game.native_acting_id();
    if let Some(player) = game.player(uuid) {
        // Starting mastery belongs to the selected character. Clear the effective
        // attachment while selection is pending, just as the spell ledger waits.
        if !game.character_choice_confirmed(uuid) {
            mod_lunatic::passive_spells::sync(game, player, None);
            return;
        }
        let character = game
            .character_for(uuid)
            .or_else(|| {
                game.lan_acting
                    .is_none()
                    .then_some(game.character.as_ref())
                    .flatten()
            })
            .map(|character| character.id.clone());
        let own = match character.as_deref() {
            Some("lunatic:yagokoro_eirin") => Some("lunatic:group_heal"),
            Some("lunatic:fujiwara_no_mokou") => Some("lunatic:fujiyama_volcano"),
            Some("lunatic:kudamaki_tsukasa") => Some("lunatic:lucky_rush"),
            Some("lunatic:komeiji_satori") => Some("lunatic:third_eye_sight"),
            Some("lunatic:yorigami_joon") => Some("lunatic:spend_wealth"),
            _ => None,
        };
        if let (Some(character), Some(spell)) = (character.as_deref(), own) {
            game.magic_grant_spell(uuid, character, spell);
        }
        if let Some(character @ ("lunatic:inaba_tewi" | "lunatic:reisen_udongein_inaba")) = character.as_deref() {
            game.magic_grant_spell(uuid, character, "lunatic:charged_leap");
        }
        if let Some(character @ "lunatic:inubashiri_momiji") = character.as_deref() {
            game.magic_grant_spell(uuid, character, "lunatic:wolf_shield");
        }
        if let Some(character @ "lunatic:cirno") = character.as_deref() {
            game.magic_grant_spell(uuid, character, "lunatic:freezing_danmaku");
        }
        if let Some(character @ "lunatic:kaku_seiga") = character.as_deref() {
            game.magic_grant_spell(uuid, character, "lunatic:jiang_shi_danmaku");
        }
        if mod_lunatic::passive_spells::sync(game, player, character.as_deref())
            && let Some(character) = character.as_deref()
        {
            game.magic_grant_spell(uuid, character, mod_lunatic::passive_spells::BROOM_MASTERY);
        }
    }
}
