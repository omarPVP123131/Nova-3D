//! Performance regression CI thresholds (roadmap M12-170): configurable floors
//! that `tests/perf_budget.rs` checks. Fail loudly when throughput collapses.

#[derive(Clone, Debug)]
pub struct PerfThresholds {
    pub min_ecs_throughput: f64,
    pub max_render_ms: f64,
    pub max_frame_ms: f64,
}

impl Default for PerfThresholds {
    fn default() -> Self {
        Self {
            min_ecs_throughput: 5e6,
            max_render_ms: 2000.0,
            max_frame_ms: 100.0,
        }
    }
}

impl PerfThresholds {
    /// Returns `Ok(())` if all thresholds are met, or an error string.
    pub fn check(&self, ecs_throughput: f64, render_ms: f64, frame_ms: f64) -> Result<(), String> {
        if ecs_throughput < self.min_ecs_throughput {
            return Err(format!(
                "ECS throughput {ecs_throughput:.0} < floor {}",
                self.min_ecs_throughput
            ));
        }
        if render_ms > self.max_render_ms {
            return Err(format!(
                "render {render_ms:.0} ms > ceiling {}",
                self.max_render_ms
            ));
        }
        if frame_ms > self.max_frame_ms {
            return Err(format!(
                "frame {frame_ms:.0} ms > ceiling {}",
                self.max_frame_ms
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passing_thresholds() {
        let t = PerfThresholds::default();
        assert!(t.check(10e6, 50.0, 16.0).is_ok());
    }

    #[test]
    fn failing_ecs_floor() {
        let t = PerfThresholds::default();
        assert!(t.check(1e3, 50.0, 16.0).is_err());
    }
}
