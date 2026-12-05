//! Export the demo's dry generated cues as a mono 16-bit PCM WAV preview.
#[path = "demo_tecnica_shared/sonido.rs"]
mod sonido;
use std::io::Write;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args().nth(1).ok_or("output WAV required")?;
    let rate = 48000u32;
    let mut samples = vec![0.0; rate as usize / 4];
    samples.extend(sonido::cue(rate, true));
    samples.extend(vec![0.0; rate as usize / 2]);
    samples.extend(sonido::cue(rate, false));
    samples.extend(vec![0.0; rate as usize / 4]);
    let size = u32::try_from(samples.len() * 2)?;
    let mut f = std::fs::File::create(path)?;
    f.write_all(b"RIFF")?;
    f.write_all(&(36 + size).to_le_bytes())?;
    f.write_all(b"WAVEfmt ")?;
    f.write_all(&16u32.to_le_bytes())?;
    f.write_all(&1u16.to_le_bytes())?;
    f.write_all(&1u16.to_le_bytes())?;
    f.write_all(&rate.to_le_bytes())?;
    f.write_all(&(rate * 2).to_le_bytes())?;
    f.write_all(&2u16.to_le_bytes())?;
    f.write_all(&16u16.to_le_bytes())?;
    f.write_all(b"data")?;
    f.write_all(&size.to_le_bytes())?;
    for s in samples {
        let sample = (s.clamp(-1., 1.) * 32767.).round() as i16;
        f.write_all(&sample.to_le_bytes())?;
    }
    Ok(())
}
