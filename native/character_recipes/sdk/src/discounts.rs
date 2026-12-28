// Private inputs. Registering these as public recipes lets the vanilla menu,
// automation and other recipe pickers bypass the crafting player's eligibility.
use mod_api::serde_json::{self, Value};
use std::sync::LazyLock;

struct Pattern {
    id: &'static str,
    width: usize,
    cells: Vec<String>,
    result: String,
    count: u32,
}

impl Pattern {
    fn parse(id: &'static str, json: &str) -> Self {
        let v: Value = serde_json::from_str(json).expect("bundled character recipe");
        let mut cells = Vec::new();
        let mut width = 0;
        if let Some(rows) = v["pattern"].as_array() {
            for row in rows {
                let row = row.as_str().unwrap();
                width = row.len();
                cells.extend(row.chars().map(|c| {
                    if c == ' ' {
                        String::new()
                    } else {
                        v["key"][c.to_string()].as_str().unwrap().to_owned()
                    }
                }));
            }
        } else {
            cells.extend(
                v["ingredients"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|i| i.as_str().unwrap().to_owned()),
            );
        }
        Self {
            id,
            width,
            cells,
            result: v["result"]["id"].as_str().unwrap().into(),
            count: v["result"]["count"].as_u64().unwrap_or(1) as u32,
        }
    }

    fn matches(
        &self,
        grid: &[&str],
        n: usize,
        filled: usize,
        tag: &impl Fn(&str, &str) -> bool,
    ) -> bool {
        if self.width == 0 {
            // Both shapeless recipes have two exact item IDs.
            return filled == 2 && self.cells.iter().all(|key| grid.contains(&key.as_str()));
        }
        let w = self.width;
        let h = self.cells.len() / w;
        if w > n || h > n || self.cells.iter().filter(|s| !s.is_empty()).count() != filled {
            return false;
        }
        for y in 0..=n - h {
            for x in 0..=n - w {
                for flip in [false, true] {
                    if self.cells.iter().enumerate().all(|(i, key)| {
                        let col = if flip { w - 1 - i % w } else { i % w };
                        let item = grid[(y + i / w) * n + x + col];
                        key.strip_prefix('#')
                            .map_or_else(|| key == item, |k| !item.is_empty() && tag(k, item))
                    }) {
                        return true;
                    }
                }
            }
        }
        false
    }
}

pub fn lookup(
    character: &str,
    race: &str,
    grid: &[&str],
    n: usize,
    tag: impl Fn(&str, &str) -> bool,
) -> Option<(&'static str, &'static str, u32)> {
    if !(2..=3).contains(&n) || grid.len() != n * n {
        return None;
    }
    let filled = grid.iter().filter(|i| !i.is_empty()).count();
    if filled == 0 {
        return None;
    }
    for set in crate::sets::SETS {
        if !crate::is_for(set, Some(character), race) {
            continue;
        }
        for r in PATTERNS
            .iter()
            .filter(|p| crate::set_of(p.id) == Some(set.name))
        {
            if r.matches(grid, n, filled, &tag) {
                return Some((r.id, &r.result, r.count));
            }
        }
    }
    None
}

#[cfg(test)]
#[test]
fn all_discounts_are_private() {
    assert_eq!(PATTERNS.len(), crate::sets::MADE.len());
    for p in PATTERNS.iter() {
        let mut g = [""; 9];
        for (i, item) in p.cells.iter().enumerate() {
            let w = p.width.max(1);
            g[i / w * 3 + i % w] = if item == "#minecraft:wool" {
                "minecraft:red_wool"
            } else {
                item
            };
        }
        let run = |who, race| {
            lookup(who, race, &g, 3, |k, v| {
                k == "minecraft:wool" && v == "minecraft:red_wool"
            })
        };
        let kappa = p.id.contains(":kawashiro_nitori/");
        assert!(run("lunatic:cirno", "fairy").is_none());
        assert!(run("lunatic:other", "not_kappa").is_none());
        let owner = if kappa {
            run("lunatic:other", "youkai, Kappa")
        } else {
            run("lunatic:alice_margatroid", "magician")
        };
        assert_eq!(owner, Some((p.id, p.result.as_str(), p.count)));
    }
}

#[cfg(test)]
#[test]
fn shapeless_inventory_and_extra_inputs() {
    let check = |race, grid: &[&str]| lookup("lunatic:other", race, grid, 2, |_, _| false);
    let mut grid = ["minecraft:gold_ingot", "", "", "minecraft:iron_ingot"];
    assert_eq!(check("youkai,kappa", &grid).unwrap().2, 2);
    assert!(check("youkai", &grid).is_none());
    grid[1] = "minecraft:stone";
    assert!(check("kappa", &grid).is_none());
}

static PATTERNS: LazyLock<Vec<Pattern>> = LazyLock::new(|| {
    vec![
        Pattern::parse(
            "character_recipes:alice_margatroid/alice_doll",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["AWD","WHW","DWD"],"key":{"A":"minecraft:string","W":"minecraft:string","H":"alice_dolls:doll_core","D":"minecraft:diamond"},"result":{"id":"alice_dolls:alice_doll"}}"##,
        ),
        Pattern::parse(
            "character_recipes:alice_margatroid/aya_doll",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["AW ","WHW"," W "],"key":{"A":"minecraft:feather","W":"minecraft:string","H":"alice_dolls:doll_core"},"result":{"id":"alice_dolls:aya_doll"}}"##,
        ),
        Pattern::parse(
            "character_recipes:alice_margatroid/diamond_horai_doll",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["P "," D"],"key":{"P":"minecraft:diamond","D":"alice_dolls:horai_doll"},"result":{"id":"alice_dolls:diamond_horai_doll"}}"##,
        ),
        Pattern::parse(
            "character_recipes:alice_margatroid/doll_core",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["# $","#d$"," # "],"key":{"#":"minecraft:redstone","$":"minecraft:lapis_lazuli","d":"minecraft:diamond"},"result":{"id":"alice_dolls:doll_core","count":2}}"##,
        ),
        Pattern::parse(
            "character_recipes:alice_margatroid/eirin_doll",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["MMM","MHM","MM "],"key":{"M":"minecraft:glistering_melon_slice","H":"alice_dolls:doll_core"},"result":{"id":"alice_dolls:eirin_doll"}}"##,
        ),
        Pattern::parse(
            "character_recipes:alice_margatroid/germany_doll",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["AW ","WHW"," W "],"key":{"A":"minecraft:golden_axe","W":"minecraft:string","H":"alice_dolls:doll_core"},"result":{"id":"alice_dolls:germany_doll"}}"##,
        ),
        Pattern::parse(
            "character_recipes:alice_margatroid/goliath_doll",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["AW ","WHW"," W "],"key":{"A":"minecraft:diamond_sword","W":"minecraft:iron_ingot","H":"alice_dolls:doll_core"},"result":{"id":"alice_dolls:goliath_doll"}}"##,
        ),
        Pattern::parse(
            "character_recipes:alice_margatroid/grand_guignol_doll",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["AW ","WHW"," W "],"key":{"A":"minecraft:skeleton_skull","W":"minecraft:string","H":"alice_dolls:doll_core"},"result":{"id":"alice_dolls:grand_guignol_doll"}}"##,
        ),
        Pattern::parse(
            "character_recipes:alice_margatroid/horai_doll",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["SW ","WHW"," W "],"key":{"S":"minecraft:golden_pickaxe","W":"minecraft:string","H":"alice_dolls:doll_core"},"result":{"id":"alice_dolls:horai_doll"}}"##,
        ),
        Pattern::parse(
            "character_recipes:alice_margatroid/joon_doll",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["GEG","EHE","GEG"],"key":{"G":"minecraft:gold_ingot","E":"minecraft:emerald_block","H":"alice_dolls:doll_core"},"result":{"id":"alice_dolls:joon_doll"}}"##,
        ),
        Pattern::parse(
            "character_recipes:alice_margatroid/marisa_doll",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["AWD","WHW","DW "],"key":{"A":"minecraft:fire_charge","W":"minecraft:string","H":"alice_dolls:doll_core","D":"minecraft:diamond"},"result":{"id":"alice_dolls:marisa_doll"}}"##,
        ),
        Pattern::parse(
            "character_recipes:alice_margatroid/moscow_doll",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["DDD","DRD","DD "],"key":{"D":"minecraft:diamond","R":"alice_dolls:russia_doll"},"result":{"id":"alice_dolls:moscow_doll"}}"##,
        ),
        Pattern::parse(
            "character_recipes:alice_margatroid/netherite_goliath_doll",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["S "," G"],"key":{"S":"minecraft:netherite_ingot","G":"alice_dolls:goliath_doll"},"result":{"id":"alice_dolls:netherite_goliath_doll"}}"##,
        ),
        Pattern::parse(
            "character_recipes:alice_margatroid/netherite_horai_doll",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["P "," D"],"key":{"P":"minecraft:netherite_ingot","D":"alice_dolls:diamond_horai_doll"},"result":{"id":"alice_dolls:netherite_horai_doll"}}"##,
        ),
        Pattern::parse(
            "character_recipes:alice_margatroid/ooedo_doll",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["TW ","WHW"," W "],"key":{"T":"minecraft:tnt","W":"minecraft:string","H":"alice_dolls:doll_core"},"result":{"id":"alice_dolls:ooedo_doll"}}"##,
        ),
        Pattern::parse(
            "character_recipes:alice_margatroid/patchouli_doll",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["AWD","WHW","DWD"],"key":{"A":"minecraft:book","W":"minecraft:string","H":"alice_dolls:doll_core","D":"minecraft:diamond"},"result":{"id":"alice_dolls:patchouli_doll"}}"##,
        ),
        Pattern::parse(
            "character_recipes:alice_margatroid/reimu_doll",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["AWD","WHW","DW "],"key":{"A":"minecraft:paper","W":"minecraft:string","H":"alice_dolls:doll_core","D":"minecraft:diamond"},"result":{"id":"alice_dolls:reimu_doll"}}"##,
        ),
        Pattern::parse(
            "character_recipes:alice_margatroid/russia_doll",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["AW ","WHW"," W "],"key":{"A":"minecraft:chest","W":"minecraft:string","H":"alice_dolls:doll_core"},"result":{"id":"alice_dolls:russia_doll"}}"##,
        ),
        Pattern::parse(
            "character_recipes:alice_margatroid/shanghai_doll",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["SW ","WHW"," W "],"key":{"S":"minecraft:golden_sword","W":"minecraft:string","H":"alice_dolls:doll_core"},"result":{"id":"alice_dolls:shanghai_doll"}}"##,
        ),
        Pattern::parse(
            "character_recipes:alice_margatroid/wakasagi_doll",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["AW ","WHW"," W "],"key":{"A":"minecraft:tropical_fish","W":"minecraft:string","H":"alice_dolls:doll_core"},"result":{"id":"alice_dolls:wakasagi_doll"}}"##,
        ),
        Pattern::parse(
            "character_recipes:alice_margatroid/yukari_doll",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["AW ","WHW"," W "],"key":{"A":"minecraft:ender_pearl","W":"minecraft:string","H":"alice_dolls:doll_core"},"result":{"id":"alice_dolls:yukari_doll"}}"##,
        ),
        Pattern::parse(
            "character_recipes:alice_margatroid/yuuka_doll",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["AW ","WHW"," W "],"key":{"A":"minecraft:sunflower","W":"minecraft:string","H":"alice_dolls:doll_core"},"result":{"id":"alice_dolls:yuuka_doll"}}"##,
        ),
        Pattern::parse(
            "character_recipes:kawashiro_nitori/advanced_pipe_upgrade",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["DRD","RUR","DRD"],"key":{"D":"kappa_tech:upgraded_kappa_alloy","R":"minecraft:redstone_block","U":"kappa_tech:improved_pipe_upgrade"},"result":{"id":"kappa_tech:advanced_pipe_upgrade","count":2}}"##,
        ),
        Pattern::parse(
            "character_recipes:kawashiro_nitori/basic_pipe_upgrade",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["ANA","NRN","ANA"],"key":{"A":"kappa_tech:kappa_alloy","N":"minecraft:iron_nugget","R":"minecraft:redstone"},"result":{"id":"kappa_tech:basic_pipe_upgrade","count":2}}"##,
        ),
        Pattern::parse(
            "character_recipes:kawashiro_nitori/camera_extension",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["AGA","RSR","AA "],"key":{"A":"kappa_tech:kappa_alloy","G":"minecraft:glass_pane","S":"minecraft:glass","R":"minecraft:redstone"},"result":{"id":"kappa_tech:camera_extension","count":1}}"##,
        ),
        Pattern::parse(
            "character_recipes:kawashiro_nitori/diamond_to_obsidian_chest_upgrade",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["MMM","MUM","MMM"],"key":{"M":"minecraft:obsidian","U":"kappa_tech:upgraded_kappa_alloy"},"result":{"id":"kappa_tech:diamond_to_obsidian_chest_upgrade","count":2}}"##,
        ),
        Pattern::parse(
            "character_recipes:kawashiro_nitori/doll_charger",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["GAG","IRI","III"],"key":{"G":"minecraft:gold_ingot","A":"minecraft:golden_apple","I":"minecraft:iron_ingot","R":"minecraft:redstone"},"result":{"id":"kappa_tech:doll_charger","count":2}}"##,
        ),
        Pattern::parse(
            "character_recipes:kawashiro_nitori/fairy_jar",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["GNG","G G","GGG"],"key":{"G":"minecraft:glass","N":"minecraft:iron_nugget"},"result":{"id":"kappa_tech:fairy_jar","count":4}}"##,
        ),
        Pattern::parse(
            "character_recipes:kawashiro_nitori/giga_kappa_cell",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["GCG","RAR","GRG"],"key":{"G":"kappa_tech:giga_kappa_alloy","R":"minecraft:redstone_block","C":"kappa_tech:upgraded_kappa_cell","A":"kappa_tech:kappa_alloy"},"result":{"id":"kappa_tech:giga_kappa_cell","count":2}}"##,
        ),
        Pattern::parse(
            "character_recipes:kawashiro_nitori/giga_kappa_drive",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["CCC","CUC","CC "],"key":{"C":"kappa_tech:giga_kappa_cell","U":"kappa_tech:gold_to_diamond_chest_upgrade"},"result":{"id":"kappa_tech:giga_kappa_drive","count":1}}"##,
        ),
        Pattern::parse(
            "character_recipes:kawashiro_nitori/gold_to_diamond_chest_upgrade",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["MMM","MUM","MMM"],"key":{"M":"minecraft:diamond","U":"kappa_tech:upgraded_kappa_alloy"},"result":{"id":"kappa_tech:gold_to_diamond_chest_upgrade","count":2}}"##,
        ),
        Pattern::parse(
            "character_recipes:kawashiro_nitori/improved_pipe_upgrade",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["GRG","RUR","GRG"],"key":{"G":"minecraft:gold_ingot","R":"minecraft:redstone","U":"kappa_tech:basic_pipe_upgrade"},"result":{"id":"kappa_tech:improved_pipe_upgrade","count":2}}"##,
        ),
        Pattern::parse(
            "character_recipes:kawashiro_nitori/iron_to_gold_chest_upgrade",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["MMM","MUM","MMM"],"key":{"M":"minecraft:gold_ingot","U":"kappa_tech:upgraded_kappa_alloy"},"result":{"id":"kappa_tech:iron_to_gold_chest_upgrade","count":2}}"##,
        ),
        Pattern::parse(
            "character_recipes:kawashiro_nitori/kappa_alloy",
            r##"{"type":"minecraft:crafting_shapeless","category":"misc","ingredients":["minecraft:iron_ingot","minecraft:gold_ingot"],"result":{"id":"kappa_tech:kappa_alloy","count":2}}"##,
        ),
        Pattern::parse(
            "character_recipes:kawashiro_nitori/kappa_boiler",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["III","IFI","IRI"],"key":{"I":"minecraft:iron_ingot","F":"minecraft:furnace","R":"minecraft:redstone"},"result":{"id":"kappa_tech:kappa_boiler","count":2}}"##,
        ),
        Pattern::parse(
            "character_recipes:kawashiro_nitori/kappa_cell",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["GRG","RAR","GRG"],"key":{"G":"minecraft:gold_ingot","R":"minecraft:redstone_block","A":"kappa_tech:kappa_alloy"},"result":{"id":"kappa_tech:kappa_cell","count":2}}"##,
        ),
        Pattern::parse(
            "character_recipes:kawashiro_nitori/kappa_drive",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["CCC","CUC","CC "],"key":{"C":"kappa_tech:kappa_cell","U":"kappa_tech:gold_to_diamond_chest_upgrade"},"result":{"id":"kappa_tech:kappa_drive","count":1}}"##,
        ),
        Pattern::parse(
            "character_recipes:kawashiro_nitori/kappa_energy_pipe",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["IRI"],"key":{"I":"minecraft:iron_ingot","R":"minecraft:redstone"},"result":{"id":"kappa_tech:kappa_energy_pipe","count":16}}"##,
        ),
        Pattern::parse(
            "character_recipes:kawashiro_nitori/kappa_extractor",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["IGI","IPI","IRI"],"key":{"I":"minecraft:iron_ingot","G":"minecraft:glass","P":"minecraft:piston","R":"minecraft:redstone"},"result":{"id":"kappa_tech:kappa_extractor","count":2}}"##,
        ),
        Pattern::parse(
            "character_recipes:kawashiro_nitori/kappa_gas_pipe",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["IBI"],"key":{"I":"minecraft:iron_ingot","B":"minecraft:bucket"},"result":{"id":"kappa_tech:kappa_gas_pipe","count":16}}"##,
        ),
        Pattern::parse(
            "character_recipes:kawashiro_nitori/kappa_guide",
            r##"{"type":"minecraft:crafting_shapeless","category":"misc","ingredients":["minecraft:book","minecraft:iron_ingot"],"result":{"id":"kappa_tech:kappa_guide","count":1}}"##,
        ),
        Pattern::parse(
            "character_recipes:kawashiro_nitori/kappa_item_pipe",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["IAI"],"key":{"I":"minecraft:iron_ingot","A":"kappa_tech:upgraded_kappa_alloy"},"result":{"id":"kappa_tech:kappa_item_pipe","count":32}}"##,
        ),
        Pattern::parse(
            "character_recipes:kawashiro_nitori/kappa_network_cable",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":[" A ","RGR"," A "],"key":{"A":"kappa_tech:kappa_alloy","R":"minecraft:redstone","G":"minecraft:glass"},"result":{"id":"kappa_tech:kappa_network_cable","count":16}}"##,
        ),
        Pattern::parse(
            "character_recipes:kawashiro_nitori/kappa_server",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["QGQ","UCU","QGQ"],"key":{"Q":"minecraft:quartz_block","G":"minecraft:glass","U":"kappa_tech:upgraded_kappa_alloy","C":"kappa_tech:kappa_cell"},"result":{"id":"kappa_tech:kappa_server","count":2}}"##,
        ),
        Pattern::parse(
            "character_recipes:kawashiro_nitori/kappa_terminal",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["IGI","ACA","IRI"],"key":{"I":"minecraft:iron_ingot","G":"minecraft:glass","A":"kappa_tech:kappa_alloy","C":"minecraft:chest","R":"minecraft:redstone"},"result":{"id":"kappa_tech:kappa_terminal","count":2}}"##,
        ),
        Pattern::parse(
            "character_recipes:kawashiro_nitori/kappa_wrench",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["I I"," G "],"key":{"I":"minecraft:iron_ingot","G":"minecraft:green_dye"},"result":{"id":"kappa_tech:kappa_wrench","count":1}}"##,
        ),
        Pattern::parse(
            "character_recipes:kawashiro_nitori/metallurgic_infuser",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["IFI","RBR","IFI"],"key":{"I":"minecraft:iron_ingot","F":"minecraft:furnace","R":"minecraft:redstone","B":"minecraft:iron_block"},"result":{"id":"kappa_tech:metallurgic_infuser","count":2}}"##,
        ),
        Pattern::parse(
            "character_recipes:kawashiro_nitori/moisture_turbine",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["III","BRB","III"],"key":{"I":"minecraft:iron_ingot","B":"minecraft:bucket","R":"minecraft:redstone"},"result":{"id":"kappa_tech:moisture_turbine","count":2}}"##,
        ),
        Pattern::parse(
            "character_recipes:kawashiro_nitori/netherite_chest_upgrade",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["MMM","MUM","MMM"],"key":{"M":"minecraft:netherite_ingot","U":"kappa_tech:upgraded_kappa_alloy"},"result":{"id":"kappa_tech:netherite_chest_upgrade","count":2}}"##,
        ),
        Pattern::parse(
            "character_recipes:kawashiro_nitori/nitori_doll",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["UWU","WHW","UW "],"key":{"U":"kappa_tech:upgraded_kappa_alloy","W":"#minecraft:wool","H":"alice_dolls:doll_core"},"result":{"id":"alice_dolls:nitori_doll"}}"##,
        ),
        Pattern::parse(
            "character_recipes:kawashiro_nitori/pe_apple",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["PPP","PAP","PPP"],"key":{"P":"arcadiandream:big_power_item","A":"minecraft:golden_apple"},"result":{"id":"kappa_tech:pe_apple","count":2}}"##,
        ),
        Pattern::parse(
            "character_recipes:kawashiro_nitori/pe_generator_balanced",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["PXP","WCW","PXP"],"key":{"P":"thkaguyamod:point_item","X":"minecraft:gold_ingot","W":"arcadiandream:power_item","C":"kappa_tech:kappa_cell"},"result":{"id":"kappa_tech:pe_generator_balanced","count":1}}"##,
        ),
        Pattern::parse(
            "character_recipes:kawashiro_nitori/pe_generator_capacity",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["PXP","WCW","PXP"],"key":{"P":"thkaguyamod:point_item","X":"minecraft:diamond","W":"arcadiandream:power_item","C":"kappa_tech:kappa_cell"},"result":{"id":"kappa_tech:pe_generator_capacity","count":1}}"##,
        ),
        Pattern::parse(
            "character_recipes:kawashiro_nitori/pe_generator_recharge",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["PXP","WCW","PXP"],"key":{"P":"thkaguyamod:point_item","X":"minecraft:redstone","W":"arcadiandream:power_item","C":"kappa_tech:kappa_cell"},"result":{"id":"kappa_tech:pe_generator_recharge","count":1}}"##,
        ),
        Pattern::parse(
            "character_recipes:kawashiro_nitori/remote_controller",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":[" E ","ABA","AR "],"key":{"E":"minecraft:ender_pearl","A":"kappa_tech:kappa_alloy","B":"minecraft:stone_button","R":"minecraft:redstone"},"result":{"id":"kappa_tech:remote_controller","count":1}}"##,
        ),
        Pattern::parse(
            "character_recipes:kawashiro_nitori/remote_receiver",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":[" E","RA"," A"],"key":{"E":"minecraft:ender_pearl","A":"kappa_tech:kappa_alloy","R":"minecraft:redstone"},"result":{"id":"kappa_tech:remote_receiver","count":1}}"##,
        ),
        Pattern::parse(
            "character_recipes:kawashiro_nitori/solar_generator",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["DDD","UBU","URU"],"key":{"D":"minecraft:daylight_detector","U":"kappa_tech:upgraded_kappa_alloy","B":"minecraft:diamond_block","R":"minecraft:redstone_block"},"result":{"id":"kappa_tech:solar_generator","count":2}}"##,
        ),
        Pattern::parse(
            "character_recipes:kawashiro_nitori/ultimate_pipe_upgrade",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["NRN","RUR","NRN"],"key":{"N":"minecraft:netherite_ingot","R":"minecraft:redstone_block","U":"kappa_tech:advanced_pipe_upgrade"},"result":{"id":"kappa_tech:ultimate_pipe_upgrade","count":2}}"##,
        ),
        Pattern::parse(
            "character_recipes:kawashiro_nitori/upgraded_kappa_cell",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["UCU","RAR","URU"],"key":{"U":"kappa_tech:upgraded_kappa_alloy","R":"minecraft:redstone_block","C":"kappa_tech:kappa_cell","A":"kappa_tech:kappa_alloy"},"result":{"id":"kappa_tech:upgraded_kappa_cell","count":2}}"##,
        ),
        Pattern::parse(
            "character_recipes:kawashiro_nitori/upgraded_kappa_drive",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["CCC","CUC","CC "],"key":{"C":"kappa_tech:upgraded_kappa_cell","U":"kappa_tech:gold_to_diamond_chest_upgrade"},"result":{"id":"kappa_tech:upgraded_kappa_drive","count":1}}"##,
        ),
        Pattern::parse(
            "character_recipes:kawashiro_nitori/vexp_converter",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["AGA","LCL","AGA"],"key":{"A":"kappa_tech:upgraded_kappa_alloy","G":"minecraft:glass","L":"minecraft:lapis_block","C":"kappa_tech:kappa_cell"},"result":{"id":"kappa_tech:vexp_converter","count":2}}"##,
        ),
        Pattern::parse(
            "character_recipes:kawashiro_nitori/wind_generator",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":[" U ","UNU","BRB"],"key":{"U":"kappa_tech:upgraded_kappa_alloy","N":"minecraft:netherite_ingot","B":"minecraft:iron_block","R":"minecraft:redstone_block"},"result":{"id":"kappa_tech:wind_generator","count":2}}"##,
        ),
        Pattern::parse(
            "character_recipes:kawashiro_nitori/wood_to_iron_chest_upgrade",
            r##"{"type":"minecraft:crafting_shaped","category":"misc","pattern":["MMM","MUM","MMM"],"key":{"M":"minecraft:iron_ingot","U":"kappa_tech:upgraded_kappa_alloy"},"result":{"id":"kappa_tech:wood_to_iron_chest_upgrade","count":2}}"##,
        ),
    ]
});
