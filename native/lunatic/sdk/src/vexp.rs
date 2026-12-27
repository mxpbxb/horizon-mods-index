//! Kappa Tech's Virtual Experience (VEXP), shared as `kappa_tech:virtual_experience` (an int
//! `tenths` of a level): Lunatic's items that cost experience take it from VEXP first, within the
//! shared rest ([`crate::vexp_rest`]), at twice the experience price ([`VEXP_RATE`]). A VEXP heart in
//! heart flight pays a quarter less.
use mod_api::{AttachmentCodec, AttachmentError, AttachmentType, Compound, Holder, ServerHost, Tag};

static TENTHS: AttachmentType<u32> = AttachmentType {
    namespace: "kappa_tech",
    name: "virtual_experience",
    default: || 0,
    codec: Some(AttachmentCodec { encode, decode }),
    copy_on_death: true,
    sync: false,
};

fn encode(tenths: &u32) -> Result<Compound, AttachmentError> {
    Ok([("tenths".into(), Tag::Int(i32::try_from(*tenths).unwrap_or(i32::MAX)))].into())
}

fn decode(data: &Compound) -> Result<u32, AttachmentError> {
    match data.get(&"tenths".into()) {
        Some(Tag::Int(n)) if *n >= 0 => Ok(*n as u32),
        _ => Err(AttachmentError::Decode),
    }
}

/// VEXP paid for each level of experience an item costs.
pub const VEXP_RATE: f32 = 2.0;

const VEXP_SPECIAL_TAG: &str = "gensokyo_flight.special.vexp";
const HEART_ON_TAG: &str = "gensokyo_flight.heart_on";

/// `tenths` with a flying VEXP heart's quarter off.
pub fn after_saving(tenths: u32, vexp_flying: bool) -> u32 {
    if vexp_flying { (tenths * 3).div_ceil(4) } else { tenths }
}

/// Pays `levels` of experience (fractions allowed) from `player`'s VEXP: whether it could.
pub fn pay(host: &mut dyn ServerHost, player: u128, levels: f32) -> bool {
    if !(levels > 0.0) {
        return false;
    }
    let tags = host.player(player).and_then(|p| p.entity().tags(host)).unwrap_or_default();
    let vexp_flying = tags.iter().any(|t| t == VEXP_SPECIAL_TAG) && tags.iter().any(|t| t == HEART_ON_TAG);
    let cost = after_saving((levels * VEXP_RATE * 10.0).ceil() as u32, vexp_flying);
    let holder = Holder::Player(player);
    let have = TENTHS.get_existing(host, holder).ok().flatten().unwrap_or(0);
    let Some(left) = have.checked_sub(cost) else { return false };
    crate::vexp_rest::may_spend(host, player, cost) && TENTHS.set(host, holder, left).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flying_vexp_heart_pays_a_quarter_less() {
        assert_eq!(after_saving(4, false), 4);
        assert_eq!(after_saving(4, true), 3);
        assert_eq!(after_saving(10, true), 8);
    }
}
