//! Level-of-detail selection (roadmap M6-83): pick a LOD index by distance.

/// Returns the LOD index for `distance` given ascending distance `thresholds`.
/// e.g. thresholds `[20, 50]`: dist<20 -> 0, 20..50 -> 1, >=50 -> 2.
pub fn select_lod(distance: f32, thresholds: &[f32]) -> usize {
    for (i, &t) in thresholds.iter().enumerate() {
        if distance < t {
            return i;
        }
    }
    thresholds.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_by_distance() {
        let th = [20.0_f32, 50.0];
        assert_eq!(select_lod(10.0, &th), 0);
        assert_eq!(select_lod(35.0, &th), 1);
        assert_eq!(select_lod(99.0, &th), 2);
    }
}
