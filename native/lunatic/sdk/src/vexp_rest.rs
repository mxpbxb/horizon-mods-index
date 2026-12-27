//! The VEXP rest every mod that spends Virtual Experience keeps to, shared as the attachment
//! `kappa_tech:vexp_rest`: outside heart flight, more than [`CAP_TENTHS`] spent within a minute
//! rests VEXP for [`REST_SECS`], and what it would have paid for falls back to experience. In heart
//! flight (the `gensokyo_flight.heart_on` tag) nothing is counted.

use mod_api::{AttachmentCodec, AttachmentError, AttachmentType, Compound, Holder, ServerHost, Tag};

/// Ten VEXP levels a minute, in tenths.
pub const CAP_TENTHS: u32 = 100;
pub const WINDOW_SECS: i64 = 60;
pub const REST_SECS: i64 = 30;
const HEART_ON_TAG: &str = "gensokyo_flight.heart_on";

/// (tenths spent this window, when the window began, resting until), in seconds since 1970.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rest {
    pub spent: u32,
    pub since: i64,
    pub until: i64,
}

static REST: AttachmentType<Rest> = AttachmentType {
    namespace: "kappa_tech",
    name: "vexp_rest",
    default: Rest::default,
    codec: Some(AttachmentCodec { encode, decode }),
    copy_on_death: true,
    sync: false,
};

fn encode(r: &Rest) -> Result<Compound, AttachmentError> {
    Ok([
        ("spent".into(), Tag::Int(i32::try_from(r.spent).unwrap_or(i32::MAX))),
        ("since".into(), Tag::Long(r.since)),
        ("until".into(), Tag::Long(r.until)),
    ]
    .into())
}

fn decode(data: &Compound) -> Result<Rest, AttachmentError> {
    match (data.get(&"spent".into()), data.get(&"since".into()), data.get(&"until".into())) {
        (Some(Tag::Int(s)), Some(Tag::Long(a)), Some(Tag::Long(u))) => Ok(Rest { spent: (*s).max(0) as u32, since: *a, until: *u }),
        _ => Err(AttachmentError::Decode),
    }
}

/// Whether `tenths` more may be spent now, and the rest after: pure, for the tests.
pub fn allow(r: Rest, now: i64, tenths: u32, flying: bool) -> (bool, Rest) {
    if flying {
        return (true, r);
    }
    if now < r.until {
        return (false, r);
    }
    let mut r = if now - r.since >= WINDOW_SECS { Rest { spent: 0, since: now, until: 0 } } else { r };
    if r.spent + tenths > CAP_TENTHS {
        return (false, Rest { spent: 0, since: now, until: now + REST_SECS });
    }
    r.spent += tenths;
    (true, r)
}

fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

fn flying(host: &dyn ServerHost, player: u128) -> bool {
    host.player(player)
        .and_then(|p| p.entity().tags(host))
        .is_some_and(|t| t.iter().any(|t| t == HEART_ON_TAG))
}

/// Counts `tenths` against `player`'s minute: whether VEXP may pay them (false while resting).
pub fn may_spend(host: &mut dyn ServerHost, player: u128, tenths: u32) -> bool {
    let holder = Holder::Player(player);
    let r = REST.get_existing(host, holder).ok().flatten().unwrap_or_default();
    let (ok, next) = allow(r, now(), tenths, flying(host, player));
    if next != r {
        let _ = REST.set(host, holder, next);
    }
    ok
}

#[cfg(test)]
mod rest_tests {
    use super::*;

    #[test]
    fn ten_a_minute_then_a_rest_and_none_counted_in_flight() {
        let mut r = Rest::default();
        let mut paid = 0;
        for i in 0..12 {
            let (ok, n) = allow(r, 1000 + i, 10, false);
            r = n;
            if ok {
                paid += 1;
            }
        }
        assert_eq!(paid, 10);
        assert!(!allow(r, 1020, 1, false).0);
        assert!(allow(r, 1020, 1, true).0);
        assert!(allow(r, 1041, 10, false).0);
        let (_, fresh) = allow(Rest { spent: 90, since: 0, until: 0 }, 100, 10, false);
        assert_eq!(fresh.spent, 10);
    }
}
