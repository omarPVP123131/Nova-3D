//! Frame budget / spike detector (roadmap M12-166): record frame times and
//! flag spikes over the target (e.g. 16.6 ms for 60 fps).

#[derive(Clone, Debug)]
pub struct FrameBudget {
    pub target_ms: f32,
    pub spike_factor: f32,
    pub spikes: u32,
    pub frames: u32,
    pub max_ms: f32,
}

impl Default for FrameBudget {
    fn default() -> Self {
        Self {
            target_ms: 16.6,
            spike_factor: 1.5,
            spikes: 0,
            frames: 0,
            max_ms: 0.0,
        }
    }
}

impl FrameBudget {
    pub fn new(target_ms: f32) -> Self {
        Self {
            target_ms,
            ..Default::default()
        }
    }

    /// Record a frame; returns `true` if it counts as a spike.
    pub fn record(&mut self, ms: f32) -> bool {
        self.frames += 1;
        if ms > self.max_ms {
            self.max_ms = ms;
        }
        let spike = ms > self.target_ms * self.spike_factor;
        if spike {
            self.spikes += 1;
        }
        spike
    }

    pub fn average_target_met(&self, total_ms: f32) -> bool {
        if self.frames == 0 {
            return true;
        }
        total_ms / self.frames as f32 <= self.target_ms
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_spikes() {
        let mut b = FrameBudget::new(16.6);
        assert!(!b.record(10.0));
        assert!(b.record(40.0)); // > 16.6 * 1.5
        assert_eq!(b.spikes, 1);
        assert_eq!(b.max_ms, 40.0);
    }
}
