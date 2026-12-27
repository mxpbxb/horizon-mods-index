use std::{cell::RefCell, collections::HashMap};

pub struct HoverMove {
    pub position: [f64; 3],
    pub delta: [f64; 3],
    pub yaw: f32,
    pub head_pitch: f32,
}

thread_local! {
    static MOTIONS: RefCell<HashMap<u32, (HoverMove, bool)>> = RefCell::new(HashMap::new());
}

pub fn prepare(entity: u32, motion: HoverMove) {
    MOTIONS.with_borrow_mut(|motions| motions.insert(entity, (motion, false)));
}

pub fn modify_delta(entity: u32, delta: &mut [f64; 3]) {
    MOTIONS.with_borrow_mut(|motions| {
        if let Some((motion, applied)) = motions.get_mut(&entity).filter(|(_, applied)| !*applied) {
            *delta = motion.delta;
            *applied = true;
        }
    });
}

pub fn finish(entity: u32) -> Option<HoverMove> {
    MOTIONS.with_borrow_mut(|motions| {
        let (motion, applied) = motions.remove(&entity)?;
        applied.then_some(motion)
    })
}

pub fn clear() {
    MOTIONS.with_borrow_mut(HashMap::clear);
}

#[cfg(test)]
#[test]
fn each_prepared_motion_applies_only_to_its_broom_once() {
    let mut delta = [1.0; 3];
    prepare(
        11,
        HoverMove {
            position: [0.0; 3],
            delta: [0.3, 0.0, 0.0],
            yaw: 0.0,
            head_pitch: 0.0,
        },
    );
    modify_delta(12, &mut delta);
    assert_eq!(delta, [1.0; 3]);
    modify_delta(11, &mut delta);
    assert_eq!(delta, [0.3, 0.0, 0.0]);
    delta = [2.0; 3];
    modify_delta(11, &mut delta);
    assert_eq!(delta, [2.0; 3]);
    assert!(finish(11).is_some());
    assert!(finish(11).is_none());
}
