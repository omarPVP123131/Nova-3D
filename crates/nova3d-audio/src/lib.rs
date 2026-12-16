//! Audio de Nova 3D: mezcla de canales, WAV y salida por cpal.

#![deny(unsafe_code)]
pub mod audio;
pub mod audio_wav;

#[cfg(feature = "output")]
pub mod audio_out;
