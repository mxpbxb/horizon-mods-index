// SPDX-License-Identifier: GPL-3.0-or-later
fn center_rows(
    game: &mut Game<'_>,
    inputs: &mod_api::client::hud_layout::HealthInputs,
    width: i32,
    height: i32,
    result: &mut Option<Vec<GuiDraw>>,
) {
    if !game.on("lunatic") || (inputs.max_health <= 20.0 && inputs.max_food <= 20) {
        return;
    }
    let mut draws = game.health_hud.layout(inputs, width, height);
    let hearts = draws
        .iter()
        .filter(|draw| {
            matches!(draw,
        GuiDraw::Sprite { sprite, .. } if sprite.starts_with("hud/heart/container"))
        })
        .count() as i32;
    let food = (inputs.max_food + 1) / 2;
    let mut heart = hearts;
    let mut hunger = -1;
    for draw in &mut draws {
        let GuiDraw::Sprite { sprite, x, .. } = draw else {
            continue;
        };
        if sprite.starts_with("hud/heart/") {
            if sprite.starts_with("hud/heart/container") {
                heart -= 1;
            }
            if heart >= 10 {
                *x += (10 - (hearts - heart / 10 * 10).min(10)) * 4;
            }
        } else if sprite.starts_with("hud/food_") {
            if sprite.starts_with("hud/food_empty") {
                hunger += 1;
            }
            if hunger >= 10 {
                *x -= (10 - (food - hunger / 10 * 10).min(10)) * 4;
            }
        }
    }
    *result = Some(draws);
}
