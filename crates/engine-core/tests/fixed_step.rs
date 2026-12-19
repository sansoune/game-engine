use engine_core::{FixedStepLoop, PHYSICS_HZ};
use std::time::Duration;

#[test]
fn exactly_240_steps_per_second_no_drift() {
    let mut l = FixedStepLoop::new(PHYSICS_HZ);
    // 60 s of 1 ms frames => exactly 14_400 ticks
    for _ in 0..60_000 {
        l.advance(Duration::from_millis(1));
    }
    assert_eq!(l.tick(), 14_400);
}

#[test]
fn long_stall_is_clamped_not_spiralling() {
    let mut l = FixedStepLoop::new(PHYSICS_HZ);
    let a = l.advance(Duration::from_secs(5));
    assert!(a.steps <= 24 && a.dropped);
}

#[test]
fn alpha_in_range() {
    let mut l = FixedStepLoop::new(PHYSICS_HZ);
    for _ in 0..1000 {
        let a = l.advance(Duration::from_micros(3333));
        assert!((0.0..1.0).contains(&a.alpha));
    }
}
