use std::time::Duration;

pub const PHYSICS_HZ: u32 = 240;

const NS_PER_SEC: u64 = 1_000_000_000;

#[derive(Clone, Copy, Debug)]
pub struct Advance {
    pub steps: u32,
    pub alpha: f32,
    pub dropped: bool,
}

pub struct FixedStepLoop {
    hz: u64,
    acc: u64,
    max_frame_ns: u64,
    max_steps: u32,
    tick: u64,
}

impl FixedStepLoop {
    pub fn new(hz: u32) -> Self {
        Self {
            hz: hz as u64,
            acc: 0,
            max_frame_ns: 250_000_000,
            max_steps: 24,
            tick: 0,
        }
    }

    pub fn advance(&mut self, frame: Duration) -> Advance {
        let ns = frame.as_nanos().min(self.max_frame_ns as u128) as u64;
        self.acc += ns * self.hz;

        let wanted = self.acc / NS_PER_SEC;
        let steps = wanted.min(self.max_steps as u64) as u32;
        self.acc -= (steps as u64) * NS_PER_SEC;

        let mut dropped = false;
        if self.acc >= NS_PER_SEC {
            self.acc %= NS_PER_SEC;
            dropped = true;
        }

        self.tick += steps as u64;
        Advance {
            steps,
            alpha: (self.acc as f64 / NS_PER_SEC as f64) as f32,
            dropped,
        }
    }

    pub fn tick(&self) -> u64 {
        self.tick
    }

    pub fn dt(&self) -> f64 {
        1.0 / self.hz as f64
    }
}
