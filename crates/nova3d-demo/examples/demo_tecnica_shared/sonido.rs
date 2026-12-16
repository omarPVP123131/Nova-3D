//! Provisional interaction cues generated at the actual output sample rate.
//! No external assets; audio is never needed for simulation.
pub fn cue(sample_rate: u32, activated: bool) -> Vec<f32> {
    if sample_rate == 0 {
        return Vec::new();
    }
    let count = ((sample_rate as u64 * 120) / 1000) as usize;
    if count < 2 {
        return vec![0.0; count];
    }
    let attack = (sample_rate as f32 * 0.010).max(1.0);
    let release = (sample_rate as f32 * 0.050).max(1.0);
    let frequency = if activated { 660.0 } else { 440.0 };
    (0..count)
        .map(|i| {
            let envelope = (i as f32 / attack)
                .min((count - 1 - i) as f32 / release)
                .min(1.0);
            let phase = std::f32::consts::TAU * frequency * i as f32 / sample_rate as f32;
            phase.sin() * envelope * 0.12
        })
        .collect()
}
