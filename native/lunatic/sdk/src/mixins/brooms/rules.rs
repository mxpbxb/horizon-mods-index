use std::time::{Duration, Instant};

const TAP_WINDOW: Duration = Duration::from_millis(350);
const BRAKE_TIME: Duration = Duration::from_secs(1);

/// The hover gesture and brake belong to the current ride and are never saved.
#[derive(Clone, Copy, Debug)]
pub enum Hover {
    Ready,
    Pressed(Instant),
    Braking { until: Instant, last: Instant },
    Holding,
    AwaitingRelease,
}

impl Hover {
    pub fn new(sprinting: bool) -> Self {
        if sprinting {
            Self::AwaitingRelease
        } else {
            Self::Ready
        }
    }

    /// Observe the rider's sprint key. A transition returns the new mode for rider feedback.
    pub fn input(&mut self, mastery: u8, sprinting: bool, now: Instant) -> Option<bool> {
        if mastery < 3 {
            *self = Self::new(sprinting);
            return None;
        }
        match (*self, sprinting) {
            (Self::Ready, true) => *self = Self::Pressed(now),
            (Self::Pressed(pressed), false) => {
                if now.saturating_duration_since(pressed) < TAP_WINDOW {
                    *self = Self::Braking {
                        until: now + BRAKE_TIME,
                        last: now,
                    };
                    return Some(true);
                }
                *self = Self::Ready;
            }
            (Self::Braking { .. } | Self::Holding, true) => {
                *self = Self::AwaitingRelease;
                return Some(false);
            }
            (Self::AwaitingRelease, false) => *self = Self::Ready,
            _ => {}
        }
        None
    }

    /// Scale the current velocity by the ratio of remaining brake time. With
    /// no collision this decreases speed linearly and stops at the deadline.
    pub fn brake(&mut self, now: Instant) -> Option<f64> {
        match self {
            Self::Braking { until, last } => {
                let left = until.saturating_duration_since(now);
                if left.is_zero() {
                    *self = Self::Holding;
                    Some(0.0)
                } else {
                    let before = until.saturating_duration_since(*last);
                    *last = now;
                    Some(left.as_secs_f64() / before.as_secs_f64())
                }
            }
            Self::Holding => Some(0.0),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_qualified_tap_enters_hover() {
        let start = Instant::now();
        for (mastery, hold_ms, expected) in [(2, 300, None), (3, 350, None), (3, 349, Some(true))] {
            let mut hover = Hover::new(false);
            assert_eq!(hover.input(mastery, true, start), None);
            assert_eq!(
                hover.input(mastery, false, start + Duration::from_millis(hold_ms)),
                expected
            );
        }
        let mut hover = Hover::new(true);
        assert_eq!(hover.input(3, false, start), None);
    }

    #[test]
    fn brake_reaches_zero_in_one_second_and_stays_there() {
        let start = Instant::now();
        let mut hover = Hover::new(false);
        hover.input(3, true, start);
        let release = start + Duration::from_millis(100);
        assert_eq!(hover.input(3, false, release), Some(true));
        assert_eq!(hover.brake(release), Some(1.0));
        assert_eq!(
            hover.brake(release + Duration::from_millis(250)),
            Some(0.75)
        );
        assert_eq!(hover.brake(release + Duration::from_millis(625)), Some(0.5));
        assert_eq!(hover.brake(release + Duration::from_secs(1)), Some(0.0));
        assert_eq!(hover.brake(release + Duration::from_secs(2)), Some(0.0));
    }

    #[test]
    fn sprint_exits_braking_or_holding_and_its_release_does_not_reenable_hover() {
        let start = Instant::now();
        for since_release in [Duration::from_millis(150), Duration::from_secs(1)] {
            let mut hover = Hover::new(false);
            hover.input(5, true, start);
            let release = start + Duration::from_millis(100);
            hover.input(5, false, release);
            let now = release + since_release;
            hover.brake(now);
            assert_eq!(hover.input(5, true, now), Some(false));
            assert_eq!(hover.brake(now), None);
            assert_eq!(
                hover.input(5, false, now + Duration::from_millis(100)),
                None
            );
        }
    }
}

/// Restore eight percent of maximum durability per rank, rounded to a point.
pub fn repair(damage: u32, maximum: u32, mastery: u8) -> Option<(u32, u64)> {
    if mastery < 3 || damage == 0 || maximum == 0 {
        return None;
    }
    let restored = ((u64::from(maximum) * 8 * u64::from(mastery) + 50) / 100).max(1) as u32;
    let damage = damage.min(maximum).saturating_sub(restored);
    let percentage = u64::from(maximum - damage) * 100 / u64::from(maximum);
    Some((damage, percentage))
}

#[cfg(test)]
#[test]
fn repair_scales_for_both_broom_durabilities_and_caps_at_full() {
    assert_eq!(repair(240, 300, 2), None);
    assert_eq!(repair(240, 300, 3), Some((168, 44)));
    assert_eq!(repair(240, 450, 4), Some((96, 78)));
    assert_eq!(repair(25, 450, 5), Some((0, 100)));
    assert_eq!(repair(0, 450, 5), None);
    assert_eq!(repair(1, 0, 5), None);
}
