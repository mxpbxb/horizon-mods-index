use super::{Game, ItemStack};
pub(super) fn chosen(
    game: &Game<'_>,
    grid: &[Option<ItemStack>],
    n: usize,
    character: Option<&str>,
    race: &str,
) -> Option<(String, ItemStack)> {
    if !(2..=3).contains(&n) || grid.len() != n * n {
        return None;
    }
    let mut cells = [""; 9];
    for (dst, stack) in cells.iter_mut().zip(grid) {
        if let Some(stack) = stack {
            *dst = stack.item.as_ref();
        }
    }
    let (id, item, count) = ::mod_character_recipes::discounts::lookup(
        character?,
        race,
        &cells[..n * n],
        n,
        |tag, item| game.items().item_in_tag(tag, item),
    )?;
    game.items().get(item)?;
    Some((id.to_owned(), ItemStack::new(item, count)))
}
