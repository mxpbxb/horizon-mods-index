// SPDX-License-Identifier: GPL-3.0-or-later
use mod_api::serde_json::{Value, json};

const MANUAL: &str = "lunatic:magic_broom_manual";
const DUNGEON: &str = "minecraft:chests/simple_dungeon";
const HOUSES: [&str; 2] = [
    "gensouworks:chests/marisa_house",
    "gensouworks:chests/alice_house",
];

pub fn extend(id: &str, table: &mut Value) {
    // A manual is slightly more common than a golden apple in the vanilla
    // chests that contain both, with better odds at specialist locations.
    let percent = match id {
        DUNGEON | "arcadiandream:chests/abandoned_shrine_supply" => 22,
        "minecraft:chests/shipwreck_treasure" => 21,
        "minecraft:chests/pillager_outpost" => 23,
        "minecraft:chests/desert_pyramid" => 24,
        "minecraft:chests/end_city_treasure" => 25,
        "arcadiandream:chests/abandoned_shrine_treasure" => 26,
        "minecraft:chests/stronghold_library" | "minecraft:chests/woodland_mansion" => 28,
        id if HOUSES.contains(&id) => 30,
        _ => return,
    };
    let chance = f64::from(percent) / 100.0;
    let Some(table) = table.as_object_mut() else {
        return;
    };
    let Some(pools) = table
        .entry("pools")
        .or_insert_with(|| json!([]))
        .as_array_mut()
    else {
        return;
    };
    if HOUSES.contains(&id) {
        // Houses keep all dungeon rewards except the inherited manual roll.
        // The house-exclusive roll supplies its own chance.
        for entry in pools
            .iter_mut()
            .filter_map(|pool| pool.get_mut("entries")?.as_array_mut())
            .flatten()
            .filter(|entry| entry["type"] == "minecraft:loot_table" && entry["value"] == DUNGEON)
        {
            let filter = json!({
                "type": "minecraft:filtered",
                "item_filter": { "items": MANUAL },
                "on_pass": { "type": "minecraft:discard" }
            });
            let modifier = &mut entry["modifier"];
            match modifier {
                Value::Null => *modifier = json!([filter]),
                Value::Array(chain) => chain.push(filter),
                other => *other = json!([std::mem::take(other), filter]),
            }
        }
    }
    pools.push(json!({
        "rolls": 1,
        "condition": { "type": "minecraft:random_chance", "chance": chance },
        "entries": [{ "type": "minecraft:item", "name": MANUAL }]
    }));
}
