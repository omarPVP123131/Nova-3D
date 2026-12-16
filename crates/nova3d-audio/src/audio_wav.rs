//! WAV audio loading (roadmap M9-121): parse PCM WAV files into sample buffers.
//! Supports 8-bit and 16-bit mono/stereo PCM.

use crate::audio::Channel;

#[derive(Clone, Debug)]
pub struct WavData {
    pub samples: Vec<f32>,
    pub sample_rate: u32,
    pub channels: u16,
    pub duration_secs: f32,
}

/// Load a WAV file from disk.
pub fn load_wav<P: AsRef<std::path::Path>>(path: P) -> Result<WavData, String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    parse_wav(&bytes)
}

/// Parse WAV binary data (PCM 8/16-bit, mono/stereo).
pub fn parse_wav(data: &[u8]) -> Result<WavData, String> {
    // RIFF header: "RIFF" + size + "WAVE"
    if data.len() < 44 || &data[0..4] != b"RIFF" || &data[8..12] != b"WAVE" {
        return Err("Not a WAV file".into());
    }

    let mut offset = 12;
    let mut fmt: Option<(u16, u16, u32, u16, u16)> = None; // (channels, bits, rate, block_align, format)
    let mut data_offset = 0usize;
    let mut data_len = 0usize;

    while offset + 8 <= data.len() {
        let chunk_id = &data[offset..offset + 4];
        let chunk_size =
            u32::from_le_bytes(data[offset + 4..offset + 8].try_into().unwrap()) as usize;
        offset += 8;

        match chunk_id {
            b"fmt " => {
                if offset + 16 <= data.len() {
                    let format = u16::from_le_bytes(data[offset..offset + 2].try_into().unwrap());
                    let channels =
                        u16::from_le_bytes(data[offset + 2..offset + 4].try_into().unwrap());
                    let rate = u32::from_le_bytes(data[offset + 4..offset + 8].try_into().unwrap());
                    let block_align =
                        u16::from_le_bytes(data[offset + 12..offset + 14].try_into().unwrap());
                    let bits =
                        u16::from_le_bytes(data[offset + 14..offset + 16].try_into().unwrap());
                    fmt = Some((channels, bits, rate, block_align, format));
                }
            }
            b"data" => {
                data_offset = offset;
                data_len = chunk_size.min(data.len() - offset);
            }
            _ => {}
        }
        offset += chunk_size;
        if chunk_size % 2 == 1 {
            offset += 1; // pad to even
        }
    }

    let (channels, bits, rate, _ba, _format) = fmt.ok_or("Missing fmt chunk")?;
    if data_len == 0 {
        return Err("Missing data chunk".into());
    }

    // Convert to f32 samples (mono: average channels).
    let bytes_per_sample = (bits / 8) as usize;
    let frame_size = bytes_per_sample * channels as usize;
    let num_frames = data_len / frame_size;
    let mut samples = Vec::with_capacity(num_frames);

    for i in 0..num_frames {
        let frame_start = data_offset + i * frame_size;
        let mut frame_sum = 0.0f32;
        for ch in 0..channels as usize {
            let s = frame_start + ch * bytes_per_sample;
            let val = match bits {
                8 => data[s] as f32 / 128.0 - 1.0,
                16 => {
                    let raw = i16::from_le_bytes(data[s..s + 2].try_into().unwrap());
                    raw as f32 / 32768.0
                }
                24 => {
                    let raw = (data[s] as i32)
                        | ((data[s + 1] as i32) << 8)
                        | ((data[s + 2] as i32) << 16);
                    let sign_extended = if raw > 0x7FFFFF { raw - 0x1000000 } else { raw };
                    sign_extended as f32 / 8388608.0
                }
                _ => 0.0,
            };
            frame_sum += val;
        }
        samples.push(frame_sum / channels as f32);
    }

    let duration = num_frames as f32 / rate as f32;
    Ok(WavData {
        samples,
        sample_rate: rate,
        channels,
        duration_secs: duration,
    })
}

/// Create an AudioChannel from WAV data for the mixer.
pub fn wav_to_channel(wav: &WavData) -> Channel {
    Channel {
        pan: 0.0,
        samples: wav.samples.clone(),
        head: 0,
        volume: 1.0,
        playing: !wav.samples.is_empty(),
    }
}

/// Create a spatial audio source (attenuates with distance).
pub fn spatial_volume(
    listener: nova3d_math::Vec3,
    source: nova3d_math::Vec3,
    max_range: f32,
) -> f32 {
    let dist = (source - listener).length();
    (1.0 - dist / max_range).max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_test_wav_and_parses() {
        // Build a minimal 16-bit mono WAV with 100 samples.
        let sample_rate = 44100u32;
        let num_samples = 100;
        let data_size = num_samples * 2;

        let mut wav = Vec::new();
        wav.extend_from_slice(b"RIFF");
        wav.extend_from_slice(&(36 + data_size as u32).to_le_bytes());
        wav.extend_from_slice(b"WAVE");
        // fmt chunk
        wav.extend_from_slice(b"fmt ");
        wav.extend_from_slice(&16u32.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes()); // PCM
        wav.extend_from_slice(&1u16.to_le_bytes()); // mono
        wav.extend_from_slice(&sample_rate.to_le_bytes());
        wav.extend_from_slice(&(sample_rate * 2).to_le_bytes()); // byte rate
        wav.extend_from_slice(&2u16.to_le_bytes()); // block align
        wav.extend_from_slice(&16u16.to_le_bytes()); // bits
                                                     // data chunk
        wav.extend_from_slice(b"data");
        wav.extend_from_slice(&(data_size as u32).to_le_bytes());
        for i in 0..num_samples {
            let val = (i as f32 / num_samples as f32 * 2.0 - 1.0) * 32767.0;
            wav.extend_from_slice(&(val as i16).to_le_bytes());
        }

        let parsed = parse_wav(&wav).unwrap();
        assert_eq!(parsed.sample_rate, sample_rate);
        assert_eq!(parsed.channels, 1);
        assert_eq!(parsed.samples.len(), num_samples);
        assert!(parsed.duration_secs > 0.0);
    }

    #[test]
    fn spatial_volume_attenuates() {
        use nova3d_math::Vec3;
        let near = spatial_volume(Vec3::ZERO, Vec3::new(1.0, 0.0, 0.0), 10.0);
        let far = spatial_volume(Vec3::ZERO, Vec3::new(9.0, 0.0, 0.0), 10.0);
        let out = spatial_volume(Vec3::ZERO, Vec3::new(15.0, 0.0, 0.0), 10.0);
        assert!(near > far);
        assert_eq!(out, 0.0);
    }
}
