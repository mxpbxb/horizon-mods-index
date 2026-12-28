//! Discounts are evaluated privately for the acting Lunatic character.
pub mod discounts;
use mod_api::*;

pub mod sets;

pub const MOD_ID: &str = "character_recipes";
const PREFIX: &str = "character_recipes:";

/// Whom a set is for: any of these Lunatic characters, or anyone whose character has one of these
/// race tags.
pub struct Set {
    pub name: &'static str,
    pub characters: &'static [&'static str],
    pub races: &'static [&'static str],
}

/// One recipe a set makes cheaper: the original's ingredients and count, and the set's.
pub struct Made {
    pub set: &'static str,
    pub name: &'static str,
    pub original: &'static str,
    /// How the generator made it cheaper: double, swap, fewer or hand.
    pub how: &'static str,
    pub before: &'static [(&'static str, u32)],
    pub before_count: u32,
    pub after: &'static [(&'static str, u32)],
    pub after_count: u32,
}

/// The set a recipe id belongs to, if it is one of this mod's (`character_recipes:<set>/<name>`).
fn set_of(recipe: &str) -> Option<&str> {
    recipe.strip_prefix(PREFIX)?.split_once('/').map(|(set, _)| set)
}

/// Whether the recipe is one of a set's.
pub fn is_set_recipe(recipe: &str) -> bool {
    recipe.starts_with(PREFIX)
}

/// Whether a set is for someone playing `character` with the race tags `race` (comma-separated).
pub fn is_for(set: &Set, character: Option<&str>, race: &str) -> bool {
    character.is_some_and(|c| set.characters.contains(&c))
        || race
            .split(',')
            .map(str::trim)
            .any(|t| !t.is_empty() && set.races.iter().any(|r| r.eq_ignore_ascii_case(t)))
}

/// Whether set recipe `recipe` is someone's to make, who plays `character` (none: no character)
/// with the race tags `race`. A set recipe of no known set is no one's.
pub fn mine(recipe: &str, character: Option<&str>, race: &str) -> bool {
    set_of(recipe)
        .and_then(|name| sets::SETS.iter().find(|s| s.name == name))
        .is_some_and(|set| is_for(set, character, race))
}

/// The sets someone playing `character` with the tags `race` has.
pub fn sets_for(character: Option<&str>, race: &str) -> Vec<&'static str> {
    sets::SETS.iter().filter(|s| is_for(s, character, race)).map(|s| s.name).collect()
}

/// The cheaper recipe someone gets in place of `original` (`namespace:name`), if they have one.
pub fn cheaper_for(original: &str, character: Option<&str>, race: &str) -> Option<&'static Made> {
    let mine = sets_for(character, race);
    sets::MADE.iter().find(|m| m.original == original && mine.contains(&m.set))
}

/// What an ingredient is worth, in iron nuggets' worth of materials (a ninth of an ingot). Items
/// it doesn't know are worth [`UNKNOWN`]: the same on both sides of a comparison.
pub fn value(item: &str) -> f64 {
    match item.trim_start_matches("minecraft:") {
        "iron_nugget" | "gold_nugget" | "string" => 1.0,
        "glass_pane" => 6.0 / 16.0 * 2.0,
        "glass" => 2.0,
        "#minecraft:wool" | "white_wool" => 4.0,
        "iron_ingot" | "gold_ingot" | "redstone" | "lapis_lazuli" | "quartz" | "copper_ingot" => 9.0,
        "iron_block" | "gold_block" | "redstone_block" | "lapis_block" => 81.0,
        "quartz_block" => 36.0,
        "diamond" | "emerald" => 72.0,
        "diamond_block" | "emerald_block" => 648.0,
        "netherite_ingot" => 400.0,
        "diamond_pickaxe" => 3.0 * 72.0 + 2.0,
        "diamond_sword" => 2.0 * 72.0 + 1.0,
        "netherite_pickaxe" => 3.0 * 72.0 + 2.0 + 400.0,
        "netherite_sword" => 2.0 * 72.0 + 1.0 + 400.0,
        "obsidian" => 30.0,
        "book" => 10.0,
        "bucket" => 27.0,
        "furnace" => 8.0,
        _ => UNKNOWN,
    }
}
pub const UNKNOWN: f64 = 100.0;

/// What one item made by a recipe costs: its ingredients' worth over how many it makes.
pub fn cost(ingredients: &[(&str, u32)], count: u32) -> f64 {
    let total: f64 = ingredients.iter().map(|(i, n)| value(i) * f64::from(*n)).sum();
    total / f64::from(count.max(1))
}

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, _: &mut dyn Registrar, _: &RegistrationContext) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    const NITORI: &str = "lunatic:kawashiro_nitori";
    const ALICE: &str = "lunatic:alice_margatroid";

    #[test]
    fn a_set_recipe_is_only_its_characters() {
        let cell = "character_recipes:kawashiro_nitori/kappa_cell";
        assert!(is_set_recipe(cell));
        assert!(mine(cell, Some(NITORI), "youkai,kappa"));
        assert!(!mine(cell, Some(ALICE), "magician,youkai,puppeteer,former_human"));
        assert!(!mine(cell, None, ""));
        let doll = "character_recipes:alice_margatroid/shanghai_doll";
        assert!(mine(doll, Some(ALICE), ""));
        assert!(!mine(doll, Some(NITORI), "youkai,kappa"));
    }

    #[test]
    fn unknown_sets_and_plain_recipes_are_no_ones_set_recipes() {
        assert!(!mine("character_recipes:nobody/kappa_cell", Some(NITORI), "kappa"));
        assert!(!mine("character_recipes:no_slash", Some(NITORI), "kappa"));
        assert!(!is_set_recipe("kappa_tech:kappa_cell"));
        assert!(!mine("kappa_tech:kappa_cell", Some(NITORI), "kappa"));
    }

    #[test]
    fn races_count_too() {
        let set = Set { name: "x", characters: &[], races: &["Kappa"] };
        assert!(is_for(&set, None, "youkai, kappa"));
        assert!(!is_for(&set, None, "youkai"));
        assert!(!is_for(&set, None, ""));
        let none = Set { name: "y", characters: &[], races: &[] };
        assert!(!is_for(&none, Some(NITORI), "kappa"));
    }

    #[test]
    fn nitori_has_every_kappa_tech_recipe_and_alice_the_dolls() {
        assert_eq!(sets_for(Some(NITORI), "youkai,kappa"), vec!["kawashiro_nitori"]);
        assert_eq!(sets_for(Some(ALICE), ""), vec!["alice_margatroid"]);
        for name in ["kappa_cell", "kappa_alloy", "metallurgic_infuser", "kappa_item_pipe", "giga_kappa_drive"] {
            let id = format!("kappa_tech:{name}");
            assert!(cheaper_for(&id, Some(NITORI), "youkai,kappa").is_some(), "{name}");
            assert!(cheaper_for(&id, Some(ALICE), "").is_none(), "{name}");
        }
        for name in ["doll_core", "shanghai_doll", "goliath_doll", "horai_doll"] {
            let id = format!("alice_dolls:{name}");
            assert!(cheaper_for(&id, Some(ALICE), "").is_some(), "{name}");
            assert!(cheaper_for(&id, Some(NITORI), "kappa").is_none(), "{name}");
        }
        let kappa = sets::MADE.iter().filter(|m| m.set == "kawashiro_nitori").count();
        assert!(kappa >= 40, "{kappa}");
    }

    #[test]
    fn every_set_recipe_costs_less_than_the_one_it_replaces() {
        for m in sets::MADE {
            let (before, after) = (cost(m.before, m.before_count), cost(m.after, m.after_count));
            assert!(after < before, "{}/{} ({}): {after} is not less than {before}", m.set, m.name, m.how);
        }
    }

    #[test]
    fn the_cost_lookup_prices_materials() {
        assert_eq!(cost(&[("minecraft:iron_ingot", 1), ("minecraft:gold_ingot", 1)], 1), 18.0);
        assert_eq!(cost(&[("minecraft:iron_ingot", 1), ("minecraft:gold_ingot", 1)], 2), 9.0);
        assert!(value("minecraft:iron_block") > value("minecraft:iron_ingot"));
        assert!(value("#minecraft:wool") > value("minecraft:string"));
        assert_eq!(value("kappa_tech:kappa_alloy"), UNKNOWN);
        assert_eq!(cost(&[], 0), 0.0);
    }

    #[test]
    fn every_swap_in_the_sets_is_for_something_cheaper() {
        // The generator's swaps, as the sets name them.
        for (from, to) in [
            ("minecraft:iron_block", "minecraft:iron_ingot"),
            ("minecraft:gold_block", "minecraft:gold_ingot"),
            ("minecraft:redstone_block", "minecraft:redstone"),
            ("minecraft:diamond_block", "minecraft:diamond"),
            ("minecraft:lapis_block", "minecraft:lapis_lazuli"),
            ("minecraft:quartz_block", "minecraft:quartz"),
            ("#minecraft:wool", "minecraft:string"),
            ("minecraft:diamond_pickaxe", "minecraft:diamond"),
            ("minecraft:netherite_pickaxe", "minecraft:netherite_ingot"),
            ("minecraft:netherite_sword", "minecraft:netherite_ingot"),
        ] {
            assert!(value(to) < value(from), "{from} -> {to}");
        }
    }

    #[test]
    fn set_names_match_their_recipes() {
        for m in sets::MADE {
            assert!(sets::SETS.iter().any(|s| s.name == m.set), "{}", m.set);
            assert!(!m.after.is_empty() && m.after_count >= 1);
        }
    }

}
