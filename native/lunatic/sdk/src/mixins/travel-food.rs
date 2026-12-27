use horizon_client::lan::guest::Guest;
use horizon_world::food::FoodData;
use mod_api::{AttachmentType, Holder};

// The guest connection owns this handoff. It never persists or copies on death.
static TRAVEL_FOOD: AttachmentType<FoodData> = AttachmentType {
    namespace: "lunatic",
    name: "travel_food",
    default: FoodData::default,
    codec: None,
    copy_on_death: false,
    sync: false,
};

pub(in crate::game) fn capture(guest: &mut Guest) {
    if let Some(body) = guest.motion.as_ref() {
        let holder = Holder::Player(guest.uuid);
        let _ = TRAVEL_FOOD.set(&mut guest.attachments, holder, body.health.food);
    }
}

pub(in crate::game) fn prepare(guest: &mut Guest) {
    let holder = Holder::Player(guest.uuid);
    let saved = TRAVEL_FOOD
        .remove(&mut guest.attachments, holder)
        .ok()
        .flatten();
    // new_body(true) alone preserves the old body's tick count.
    if guest.carried_ticks.is_some() {
        let mut food = saved.unwrap_or_default();
        food.food = guest.food;
        food.saturation = guest.saturation;
        food.max_food = food.max_food.max(food.food);
        let _ = TRAVEL_FOOD.set(&mut guest.attachments, holder, food);
    }
}

pub(in crate::game) fn restore(guest: &mut Guest) {
    let holder = Holder::Player(guest.uuid);
    if let Some(body) = guest.motion.as_mut()
        && let Ok(Some(food)) = TRAVEL_FOOD.remove(&mut guest.attachments, holder)
    {
        // A newer SDK may already have restored nutrition itself.
        let current = body.health.food;
        let default = FoodData::default();
        if current.food == default.food
            && current.saturation == default.saturation
            && current.max_food == default.max_food
            && current.exhaustion == default.exhaustion
            && current.timer == default.timer
        {
            body.health.food = food;
        }
    }
}
