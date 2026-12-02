//! Salida de audio REAL (cpal) — fase "motor listo para el juego".
//! El mezclador headless (`audio::AudioMixer`) computa muestras; este módulo
//! las manda al dispositivo de sonido por un stream de cpal.
//!
//! **Requires the `audio` feature**:
//!
//! ```text
//! cargo run --release --features audio --example audio_demo
//! ```
//!
//! Arquitectura:
//! - El hilo de audio de cpal llama al callback con buffers de salida.
//! - El callback drena comandos encolados (play/master/stop_all) y mezcla
//!   N muestras mono con `AudioMixer`, duplicándolas a todos los canales.
//! - El juego habla con `AudioOutput` (thread-safe) desde su propio hilo.
//!
//! Limitaciones v1 (documentadas para fases siguientes):
//! - Solo dispositivos con formato f32 (estándar en WASAPI compartido,
//!   PulseAudio y CoreAudio; cubre la práctica totalidad de desktops).
//! - Sin remuestreo: los WAV deben grabarse al sample rate del dispositivo
//!   (o suenan con pitch distinto). El remuestreo lineal es fase siguiente.
//! - `Channel` es mono; el stereo/direccional llega con el audio espacial.

use crate::audio::Channel;
use std::sync::mpsc::{Sender, TryRecvError};
use std::sync::{Arc, Mutex};

/// Comandos que el juego envía al hilo de audio.
enum Cmd {
    Play(Channel),
    SetMaster(f32),
    StopAll,
}

/// Salida de audio thread-safe.
pub struct AudioOutput {
    /// Se lee NUNCA a propósito: mantener el stream vivo es su función (al
    /// soltarlo, cpal detiene el audio).
    #[allow(dead_code)]
    stream: cpal::Stream,
    sender: Sender<Cmd>,
    sample_rate: u32,
    channels: u16,
    device_name: String,
}

impl AudioOutput {
    /// Abre el dispositivo de salida por defecto (formato f32).
    pub fn new() -> Result<Self, String> {
        use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

        let host = cpal::default_host();
        let device = host
            .default_output_device()
            .ok_or("No hay dispositivo de salida de audio")?;
        let device_name = device.name().map_err(|e| e.to_string())?;

        let config = device
            .default_output_config()
            .map_err(|e| format!("Sin configuración de salida: {e}"))?;

        if config.sample_format() != cpal::SampleFormat::F32 {
            return Err(format!(
                "Formato de audio no soportado: {:?} (solo f32)",
                config.sample_format()
            ));
        }

        let sample_rate = config.sample_rate().0;
        let channels = config.channels();
        let stream_config: cpal::StreamConfig = config.into();

        // Estado compartido con el hilo de audio.
        let mixer = Arc::new(Mutex::new(crate::audio::AudioMixer::new()));
        let (sender, receiver) = std::sync::mpsc::channel::<Cmd>();

        let cb_mixer = Arc::clone(&mixer);
        let ch_count = channels as usize;

        let stream = device
            .build_output_stream(
                &stream_config,
                move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                    // 1) Drenar comandos pendientes (no bloqueante).
                    loop {
                        match receiver.try_recv() {
                            Ok(Cmd::Play(ch)) => {
                                cb_mixer.lock().unwrap().play(ch);
                            }
                            Ok(Cmd::SetMaster(v)) => {
                                cb_mixer.lock().unwrap().master = v;
                            }
                            Ok(Cmd::StopAll) => {
                                cb_mixer.lock().unwrap().channels.clear();
                            }
                            Err(TryRecvError::Empty) | Err(TryRecvError::Disconnected) => {
                                break;
                            }
                        }
                    }

                    // 2) Mezclar N frames. Estéreo (2 canales) usa el paneo
                    //    equal-power de `mix_stereo`; el resto duplica mono.
                    let frames = data.len() / ch_count.max(1);
                    if frames == 0 {
                        return;
                    }
                    if ch_count == 2 {
                        let mut l = vec![0.0f32; frames];
                        let mut r = vec![0.0f32; frames];
                        cb_mixer.lock().unwrap().mix_stereo(&mut l, &mut r);
                        for i in 0..frames {
                            data[i * 2] = l[i];
                            data[i * 2 + 1] = r[i];
                        }
                    } else {
                        let mut mono = vec![0.0f32; frames];
                        cb_mixer.lock().unwrap().mix(&mut mono);
                        for (i, s) in mono.iter().enumerate() {
                            for c in 0..ch_count {
                                data[i * ch_count + c] = *s;
                            }
                        }
                    }
                },
                |err| eprintln!("[audio] error del stream: {err}"),
                None,
            )
            .map_err(|e| format!("Creando el stream: {e}"))?;

        stream
            .play()
            .map_err(|e| format!("Iniciando el stream: {e}"))?;

        Ok(Self {
            stream,
            sender,
            sample_rate,
            channels,
            device_name,
        })
    }

    /// Encola un sonido (no bloquea; suena en cuanto el mezclador lo tome).
    pub fn play(&self, channel: Channel) {
        let _ = self.sender.send(Cmd::Play(channel));
    }

    /// Volumen maestro (0.0..1.0+).
    pub fn set_master(&self, volume: f32) {
        let _ = self.sender.send(Cmd::SetMaster(volume));
    }

    /// Corta todos los sonidos en reproducción.
    pub fn stop_all(&self) {
        let _ = self.sender.send(Cmd::StopAll);
    }

    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    pub fn channels(&self) -> u16 {
        self.channels
    }

    pub fn device_name(&self) -> &str {
        &self.device_name
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructor_da_error_informativo_sin_dispositivo() {
        // En CI/sandbox no hay dispositivo: debe fallar con mensaje claro
        // (y NUNCA hacer panic). Con dispositivo real devuelve Ok.
        match AudioOutput::new() {
            Ok(out) => {
                assert!(out.sample_rate() >= 8000);
            }
            Err(e) => {
                assert!(!e.is_empty(), "el error debe traer mensaje útil");
            }
        }
    }
}
