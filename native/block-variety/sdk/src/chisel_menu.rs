//! The chisel's menu, after Chisel's own: right-click with the chisel and its menu opens, with one
//! slot that lives in the chisel itself (its `minecraft:container`), your inventory under it, and
//! the blocks of the group of what is in the slot as a grid beside it, with a search. Put blocks in
//! the slot, then click a block of the grid: the whole stack in the slot becomes it; right-click,
//! and one block of it does; Ctrl-click, and the stack and every stack of that block in your
//! inventory become it, all at once.
//!
//! The server tells the client what is in the slot (`HELD`: "id\ncount", count 0 for nothing) as
//! it changes; the client says what to make of it (`chisel_ui::CHOOSE`: "target\nwhole", "one" or
//! "all"). A click on the grid is the client's: the menu's own slots never see it.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

use mod_api::{
    DrawContext, Hand, Host, HostTransaction, ITEM_ITEMS, ItemPlace, ItemResource, ItemStack, MenuReplace,
    MenuSlotPlace, PlayerRef, ServerHost, Text,
};

use crate::chisel_ui::{How, encode_choose, name, send, shown, CHOOSE, HELD};

/// The menu, a native mod's (`data/block_variety_native/horizon/menu/chisel.json`).
pub const MENU: &str = "block_variety_native:chisel";
const FILTER_MAX: usize = 32;
/// The inventory's slots a Ctrl-click turns too: the main ones and the off hand.
const INVENTORY: [i32; 37] = {
    let mut s = [40; 37];
    let mut i = 0;
    while i < 36 {
        s[i] = i as i32;
        i += 1;
    }
    s
};

// ---- Server ----

/// Who has the chisel's menu open: player -> (window, what the client was last told).
static OPEN: LazyLock<Mutex<HashMap<u128, (i32, Option<(String, u32)>)>>> = LazyLock::new(Default::default);

fn inside(host: &mut dyn ServerHost, player: u128) -> Option<mod_api::Capability<dyn mod_api::ResourceHandler<ItemResource>>> {
    let place = ItemPlace::PlayerHand { player, hand: Hand::Main };
    if place.stack(host)?.item().id(host) != crate::CHISEL {
        return None;
    }
    place.capability(host, &ITEM_ITEMS)
}

/// What is in the chisel's slot: its block and how many.
fn content(host: &mut dyn ServerHost, player: u128) -> Option<(String, u32)> {
    let h = inside(host, player)?;
    let resource = h.resource(host, 0)?;
    let count = h.amount(host, 0);
    (count > 0).then(|| (resource.item().id(host), count))
}

fn tell(host: &mut dyn ServerHost, player: PlayerRef, held: Option<&(String, u32)>) {
    let (id, count) = held.map_or(("", 0), |(id, n)| (id.as_str(), *n));
    let _ = player.send_payload(
        host,
        &mod_api::PayloadId(HELD.into()),
        mod_api::PayloadBytes(crate::chisel_ui::encode_open(id, count)),
    );
}

/// When each player's chisel menu last opened, to tell a menu their game shut at once.
static OPENED_AT: LazyLock<Mutex<HashMap<u128, std::time::Instant>>> = LazyLock::new(Default::default);

/// Who clicked with the chisel, for their level's tick.
static ASKED: Mutex<Vec<u128>> = Mutex::new(Vec::new());

pub fn ask(player: u128) {
    if let Ok(mut asked) = ASKED.lock()
        && !asked.contains(&player)
    {
        asked.push(player);
    }
}

pub fn take_asked() -> Vec<u128> {
    ASKED.lock().map(|mut asked| std::mem::take(&mut *asked)).unwrap_or_default()
}

/// The chisel's menu for `player`, who holds it in their main hand; Err says which step refused.
pub fn open(host: &mut dyn ServerHost, player: PlayerRef) -> Result<(), String> {
    let uuid = player.uuid();
    // Put away since the click.
    let held = ItemPlace::PlayerHand { player: uuid, hand: Hand::Main }.stack(host);
    if held.is_none_or(|stack| stack.item().id(host) != crate::CHISEL) {
        return Ok(());
    }
    let Some(menu) = host.menu_keys().into_iter().find(|key| key.id(host) == MENU) else {
        return Err("the server has no chisel menu type".into());
    };
    let window = match player.open_mod_menu(host, menu, Text::literal("Chisel"), Vec::new(), None, MenuReplace::CloseFirst) {
        Ok(Some(window)) => window,
        Ok(None) => return Err("another mod stopped the menu".into()),
        Err(e) => return Err(format!("the server refused to open it ({e:?})")),
    };
    if let Err(e) = player.back_mod_menu_slots(host, window, vec![MenuSlotPlace::HeldItem { hand: Hand::Main, slot: 0 }]) {
        host.close_menu(uuid);
        return Err(format!("the chisel's slot could not join the menu ({e:?})"));
    }
    let held = content(host, uuid);
    tell(host, player, held.as_ref());
    if let Ok(mut open) = OPEN.lock() {
        open.insert(uuid, (window, held));
    }
    if let Ok(mut at) = OPENED_AT.lock() {
        at.insert(uuid, std::time::Instant::now());
    }
    Ok(())
}

/// Whether the player's chisel menu closed within a moment of opening: their game had no screen
/// for it, or shut it.
pub fn shut_at_once(player: u128) -> bool {
    OPENED_AT
        .lock()
        .ok()
        .and_then(|mut at| at.remove(&player))
        .is_some_and(|t| t.elapsed() < std::time::Duration::from_millis(400))
}

/// In each level's tick: `watch` for each open menu.
pub fn watch_all(host: &mut dyn ServerHost) {
    let open: Vec<u128> = OPEN.lock().map(|o| o.keys().copied().collect()).unwrap_or_default();
    for uuid in open {
        if let Some(player) = host.player(uuid) {
            watch(host, player);
        }
    }
}

/// The client hears what is in the slot whenever that changes. The menu's end is `closed`'s to
/// hear: during the player's own turn the game answers for no menu, open or not.
pub fn watch(host: &mut dyn ServerHost, player: PlayerRef) {
    let uuid = player.uuid();
    let Some((_, told)) = OPEN.lock().ok().and_then(|o| o.get(&uuid).cloned()) else { return };
    let held = content(host, uuid);
    if held != told {
        tell(host, player, held.as_ref());
        if let Ok(mut open) = OPEN.lock()
            && let Some(entry) = open.get_mut(&uuid)
        {
            entry.1 = held;
        }
    }
}

pub fn closed(player: u128) {
    OPEN.lock().ok().map(|mut o| o.remove(&player));
}

/// Whether `player` has the chisel's menu open.
pub fn is_open(player: u128) -> bool {
    OPEN.lock().is_ok_and(|o| o.contains_key(&player))
}

/// The client chose `target` for what is in the slot. Whether anything changed.
pub fn choose(host: &mut dyn ServerHost, player: PlayerRef, target: &str, how: How) -> bool {
    let uuid = player.uuid();
    let Some((id, count)) = content(host, uuid) else { return false };
    let Some(group) = crate::group_of(&id) else { return false };
    if id == target || !group.contains(&target) || crate::groups::ITEMLESS.contains(&target) {
        return false;
    }
    let Some(key) = crate::item_key(host, target) else { return false };
    let Some(h) = inside(host, uuid) else { return false };
    let Some(old) = h.resource(host, 0) else { return false };
    let new = ItemResource::of(&ItemStack::of(key));
    let take = if how == How::One { 1 } else { count };
    let changed = host
        .transaction(|host, tx| -> Result<(), ()> {
            if h.extract(host, tx, 0, &old, take) != take {
                return Err(());
            }
            if how == How::One && count > 1 {
                player.give_stack(host, ItemStack::of(key)).map_err(|_| ())?;
            } else if h.insert(host, tx, 0, &new, take) != take {
                return Err(());
            }
            Ok(())
        })
        .is_ok();
    if !changed {
        return false;
    }
    if how == How::All {
        for slot in INVENTORY {
            let place = ItemPlace::PlayerSlot { player: uuid, slot };
            let Some(stack) = place.stack(host) else { continue };
            if stack.item().id(host) != id || stack.components().is_some() {
                continue;
            }
            if let Some(next) = ItemStack::new(key, stack.count()) {
                let _ = player.set_inventory_slot(host, slot as u32, Some(next));
            }
        }
    }
    true
}

// ---- Client ----

#[derive(Debug, Default)]
struct View {
    held: String,
    count: u32,
    entries: Vec<&'static str>,
    filter: String,
    typing: bool,
    first_row: usize,
    dragging: bool,
}

static VIEW: Mutex<Option<View>> = Mutex::new(None);

/// The server said what is in the slot: the grid shows its group, keeping the search and scroll
/// while it is the same group.
pub fn set_held(held: String, count: u32) {
    let Ok(mut view) = VIEW.lock() else { return };
    let entries = (count > 0).then(|| crate::group_of(&held)).flatten().map(crate::entries).unwrap_or_default();
    match &mut *view {
        Some(v) if v.entries == entries => {
            v.held = held;
            v.count = count;
        }
        _ => *view = Some(View { held, count, entries, ..View::default() }),
    }
}

/// Whether the screen is the chisel's menu.
pub fn ours(menu: Option<&str>) -> bool {
    menu == Some(MENU)
}

/// The menu's screen: one slot at the top left, the grid beside it, the inventory under them.
pub fn screen(menu: &str) -> Option<mod_api::Screen> {
    (menu == MENU).then(|| mod_api::Screen {
        width: 176.0,
        height: 222.0,
        slots: vec![Some([8.0, 26.0])],
        inventory_y: 140.0,
        inventory_x: 8.0,
        own_labels: false,
        own_background: false,
        recipe_book: None,
        recipe_book_toggle: None,
    })
}

type Rect = [f32; 4];

fn inside_rect(r: Rect, p: [f32; 2]) -> bool {
    p[0] >= r[0] && p[0] < r[0] + r[2] && p[1] >= r[1] && p[1] < r[1] + r[3]
}

const TILE: f32 = 18.0;
const COLS: usize = 7;
const ROWS: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    field: Rect,
    view: Rect,
    track: Rect,
    rows: usize,
}

impl Layout {
    /// In the screen's panel `rect`, for `count` blocks shown.
    pub fn new(rect: Rect, count: usize) -> Self {
        let [x, y, _, _] = rect;
        Self {
            field: [x + 30.0, y + 4.0, 138.0, 11.0],
            view: [x + 30.0, y + 18.0, TILE * COLS as f32, TILE * ROWS as f32],
            track: [x + 30.0 + TILE * COLS as f32 + 2.0, y + 18.0, 6.0, TILE * ROWS as f32],
            rows: count.div_ceil(COLS),
        }
    }

    fn max_first_row(&self) -> usize {
        self.rows.saturating_sub(ROWS)
    }

    /// Where tile `index` is, when its row is in view.
    fn tile(&self, index: usize, first_row: usize) -> Option<Rect> {
        let (row, col) = (index / COLS, index % COLS);
        (row >= first_row && row < first_row + ROWS).then(|| {
            [self.view[0] + col as f32 * TILE, self.view[1] + (row - first_row) as f32 * TILE, TILE, TILE]
        })
    }

    fn thumb(&self, first_row: usize) -> Option<Rect> {
        (self.rows > ROWS).then(|| {
            let h = (self.track[3] * ROWS as f32 / self.rows as f32).max(8.0);
            let y = self.track[1] + (self.track[3] - h) * first_row as f32 / self.max_first_row().max(1) as f32;
            [self.track[0], y, self.track[2], h]
        })
    }

    fn row_at(&self, y: f32) -> usize {
        let t = ((y - self.track[1]) / self.track[3]).clamp(0.0, 1.0);
        ((t * self.max_first_row() as f32).round() as usize).min(self.max_first_row())
    }

    /// The part of the screen the grid takes: clicks there are the grid's.
    fn area(&self) -> Rect {
        [self.field[0], self.field[1], self.track[0] + self.track[2] - self.field[0], self.view[1] + self.view[3] - self.field[1]]
    }
}

const SLOT_DARK: u32 = 0xFF_37_37_37;
const SLOT_FILL: u32 = 0xFF_8B_8B_8B;
const SLOT_LIGHT: u32 = 0xFF_FF_FF_FF;
const HOVER: u32 = 0x80_FF_FF_FF;
const GOLD: u32 = 0xFF_E0_B0_4A;
const TEXT: u32 = 0xFF_40_40_40;

/// A vanilla-looking slot frame at `r`.
fn slot(draw: &mut dyn DrawContext, r: Rect) {
    draw.fill(r, SLOT_DARK);
    draw.fill([r[0] + 1.0, r[1] + 1.0, r[2] - 1.0, r[3] - 1.0], SLOT_LIGHT);
    draw.fill([r[0] + 1.0, r[1] + 1.0, r[2] - 2.0, r[3] - 2.0], SLOT_FILL);
}

pub fn draw(host: &dyn Host, draw: &mut dyn DrawContext, rect: Rect, mouse: [f32; 2], blink: bool) {
    let Ok(view) = VIEW.lock() else { return };
    let Some(v) = &*view else { return };
    let list = shown(&v.entries, &v.filter);
    let l = Layout::new(rect, list.len());

    // The search field.
    draw.fill(l.field, if v.typing { 0xFF_FF_FF_FF } else { 0xFF_A0_A0_A0 });
    draw.fill([l.field[0] + 1.0, l.field[1] + 1.0, l.field[2] - 2.0, l.field[3] - 2.0], 0xFF_00_00_00);
    let at = [l.field[0] + 3.0, l.field[1] + 2.0];
    if v.filter.is_empty() && !v.typing {
        draw.text("Search", at, 0xFF_70_70_70, false);
    } else {
        let cursor = if v.typing && blink { "_" } else { "" };
        draw.text(&format!("{}{cursor}", v.filter), at, 0xFF_FF_FF_FF, false);
    }

    if v.entries.is_empty() {
        draw.text("Put blocks to chisel", [l.view[0] + 2.0, l.view[1] + 4.0], TEXT, false);
        draw.text("in the slot", [l.view[0] + 2.0, l.view[1] + 14.0], TEXT, false);
        return;
    }
    let mut hovered = None;
    for (i, b) in list.iter().enumerate() {
        let Some(r) = l.tile(i, v.first_row) else { continue };
        slot(draw, r);
        if let Some(key) = crate::item_key(host, b) {
            draw.item(key, [r[0] + 1.0, r[1] + 1.0], 16.0);
        }
        if *b == v.held.as_str() {
            for edge in [[r[0], r[1], r[2], 1.0], [r[0], r[1] + r[3] - 1.0, r[2], 1.0], [r[0], r[1], 1.0, r[3]], [r[0] + r[2] - 1.0, r[1], 1.0, r[3]]] {
                draw.fill(edge, GOLD);
            }
        }
        if inside_rect(r, mouse) {
            draw.fill([r[0] + 1.0, r[1] + 1.0, 16.0, 16.0], HOVER);
            hovered = Some(*b);
        }
    }
    if list.is_empty() {
        draw.text("Nothing found", [l.view[0] + 2.0, l.view[1] + 4.0], TEXT, false);
    }
    if let Some(thumb) = l.thumb(v.first_row) {
        draw.fill(l.track, 0xFF_00_00_00);
        draw.fill(thumb, 0xFF_C6_C6_C6);
    }
    if let Some(b) = hovered {
        let lines = [
            name(b).to_owned(),
            "Click: the stack in the slot".to_owned(),
            "Right-click: one of it".to_owned(),
            "Ctrl-click: all of it in your inventory too".to_owned(),
        ];
        let w = lines.iter().map(|t| draw.text_width(t)).fold(0.0, f32::max) + 8.0;
        let [mx, my] = [mouse[0] + 10.0, mouse[1] - 12.0];
        draw.fill([mx - 1.0, my - 1.0, w + 2.0, 4.0 + 10.0 * lines.len() as f32 + 2.0], 0xF0_50_00_FF);
        draw.fill([mx, my, w, 4.0 + 10.0 * lines.len() as f32], 0xF0_10_00_10);
        for (k, t) in lines.iter().enumerate() {
            draw.text(t, [mx + 4.0, my + 3.0 + 10.0 * k as f32], if k == 0 { 0xFF_FF_FF_FF } else { 0xFF_A8_A8_A8 }, false);
        }
    }
}

/// A click on the screen: true when it was the grid's (the menu must not see it). Ctrl held with a
/// left click turns every stack of the block.
pub fn pressed(rect: Rect, mouse: [f32; 2], button: i32, ctrl: bool) -> bool {
    let Ok(mut view) = VIEW.lock() else { return false };
    let Some(v) = &mut *view else { return false };
    let list = shown(&v.entries, &v.filter);
    let l = Layout::new(rect, list.len());
    if !inside_rect(l.area(), mouse) {
        v.typing = false;
        return false;
    }
    v.typing = inside_rect(l.field, mouse);
    if v.typing {
        if button == 1 {
            v.filter.clear();
            v.first_row = 0;
        }
        return true;
    }
    if button == 0 && l.thumb(v.first_row).is_some() && inside_rect([l.track[0] - 1.0, l.track[1], l.track[2] + 2.0, l.track[3]], mouse) {
        v.dragging = true;
        v.first_row = l.row_at(mouse[1]);
        return true;
    }
    let chosen = list.iter().enumerate().find_map(|(i, b)| l.tile(i, v.first_row).filter(|r| inside_rect(*r, mouse)).map(|_| *b));
    if let Some(b) = chosen
        && b != v.held.as_str()
        && (button == 0 || button == 1)
    {
        let how = match (button, ctrl) {
            (1, _) => How::One,
            (_, true) => How::All,
            _ => How::Whole,
        };
        send(CHOOSE, encode_choose(b, how));
    }
    true
}

pub fn released() {
    if let Ok(mut view) = VIEW.lock()
        && let Some(v) = &mut *view
    {
        v.dragging = false;
    }
}

pub fn dragged(rect: Rect, mouse: [f32; 2]) -> bool {
    let Ok(mut view) = VIEW.lock() else { return false };
    let Some(v) = &mut *view else { return false };
    if !v.dragging {
        return false;
    }
    v.first_row = Layout::new(rect, shown(&v.entries, &v.filter).len()).row_at(mouse[1]);
    true
}

/// The wheel over the grid scrolls it.
pub fn scrolled(rect: Rect, mouse: [f32; 2], by: f64) -> bool {
    let Ok(mut view) = VIEW.lock() else { return false };
    let Some(v) = &mut *view else { return false };
    let l = Layout::new(rect, shown(&v.entries, &v.filter).len());
    if !inside_rect(l.area(), mouse) {
        return false;
    }
    if by > 0.0 {
        v.first_row = v.first_row.saturating_sub(1);
    } else if by < 0.0 {
        v.first_row = (v.first_row + 1).min(l.max_first_row());
    }
    true
}

/// Whether the search field takes the keyboard now.
pub fn typing() -> bool {
    VIEW.lock().is_ok_and(|v| v.as_ref().is_some_and(|v| v.typing))
}

pub fn typed(c: char) {
    if let Ok(mut view) = VIEW.lock()
        && let Some(v) = &mut *view
        && v.typing
        && !c.is_control()
        && v.filter.chars().count() < FILTER_MAX
    {
        v.filter.push(c);
        v.first_row = 0;
    }
}

pub fn key(key: &str) {
    if let Ok(mut view) = VIEW.lock()
        && let Some(v) = &mut *view
        && v.typing
    {
        match key {
            "key.keyboard.backspace" => {
                v.filter.pop();
                v.first_row = 0;
            }
            "key.keyboard.enter" | "key.keyboard.keypad.enter" | "key.keyboard.tab" => v.typing = false,
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The tests share the client's view.
    static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

    #[test]
    fn the_grid_sits_beside_the_slot_and_above_the_inventory() {
        let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
        let rect = [100.0, 20.0, 176.0, 222.0];
        let l = Layout::new(rect, 100);
        let s = screen(MENU).unwrap();
        let slot_right = rect[0] + s.slots[0].unwrap()[0] + 18.0;
        assert!(l.view[0] >= slot_right, "the grid clears the slot");
        assert!(l.track[0] + l.track[2] <= rect[0] + rect[2] - 2.0, "the grid fits the panel");
        assert!(l.view[1] + l.view[3] <= rect[1] + s.inventory_y - 11.0, "and clears the inventory's label");
        assert_eq!(l.tile(0, 0), Some([130.0, 38.0, 18.0, 18.0]));
        assert!(l.tile(COLS * ROWS, 0).is_none());
        assert!(l.tile(COLS * ROWS, 1).is_some());
        assert_eq!(l.max_first_row(), 100usize.div_ceil(COLS) - ROWS);
    }

    #[test]
    fn clicks_on_the_grid_choose_and_ctrl_takes_them_all() {
        let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
        set_held("minecraft:stone".into(), 32);
        let rect = [0.0, 0.0, 176.0, 222.0];
        let entries = VIEW.lock().unwrap().as_ref().unwrap().entries.clone();
        let l = Layout::new(rect, entries.len());
        let k = entries.iter().position(|b| *b != "minecraft:stone").unwrap();
        let r = l.tile(k, 0).unwrap();
        let at = [r[0] + 2.0, r[1] + 2.0];
        crate::chisel_ui::OUTBOX.lock().unwrap().clear();
        assert!(pressed(rect, at, 0, false));
        assert!(pressed(rect, at, 1, false));
        assert!(pressed(rect, at, 0, true));
        // A click on the slot or the inventory is the menu's.
        assert!(!pressed(rect, [12.0, 30.0], 0, false));
        let out: Vec<_> = std::mem::take(&mut *crate::chisel_ui::OUTBOX.lock().unwrap())
            .into_iter()
            .map(|(_, d)| crate::chisel_ui::decode_choose(&d).unwrap())
            .collect();
        assert_eq!(out, vec![(entries[k].to_owned(), How::Whole), (entries[k].to_owned(), How::One), (entries[k].to_owned(), How::All)]);
        // Nothing in the slot: no grid, and the search goes.
        set_held(String::new(), 0);
        assert!(VIEW.lock().unwrap().as_ref().unwrap().entries.is_empty());
    }

    #[test]
    fn a_click_asks_once_and_waits_for_the_tick() {
        ask(7);
        ask(7);
        assert_eq!(take_asked().iter().filter(|p| **p == 7).count(), 1);
        assert!(!take_asked().contains(&7));
    }

    #[test]
    fn typing_goes_to_the_search_only_once_it_is_clicked() {
        let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
        set_held("minecraft:stone".into(), 1);
        let rect = [0.0, 0.0, 176.0, 222.0];
        typed('x');
        assert_eq!(VIEW.lock().unwrap().as_ref().unwrap().filter, "");
        let l = Layout::new(rect, 1);
        assert!(pressed(rect, [l.field[0] + 2.0, l.field[1] + 2.0], 0, false));
        assert!(typing());
        typed('s');
        key("key.keyboard.enter");
        assert!(!typing());
        assert_eq!(VIEW.lock().unwrap().as_ref().unwrap().filter, "s");
    }
}
