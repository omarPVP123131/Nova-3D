//! Demo de salida de audio REAL (cpal) — el mezclador por fin suena.
//! Requiere el feature `audio`:
//!
//!   cargo run --release --features audio --example audio_demo
//!
//! Qué reproduce:
//!   1. Un tono de 440 Hz (afinación) con fade suave
//!   2. Una barrida de frecuencia (el "test" clásico)
//!   3. Una mini melodía generada
//!   4. test.wav si existe al lado del ejecutable

#[cfg(feature = "audio")]
fn main() {
    use nova3d::audio::Channel;
    use nova3d::audio_out::AudioOutput;

    println!("=== Nova 3D — Salida de audio (cpal) ===");
    println!("Abriendo dispositivo...\n");

    let out = match AudioOutput::new() {
        Ok(o) => o,
        Err(e) => {
            eprintln!("ERROR: {e}");
            eprintln!("\nPosibles causas:");
            eprintln!("  1. Sin altavoces/auriculares conectados");
            eprintln!("  2. Dispositivo en uso exclusivo por otra app");
            eprintln!("  3. Formato de dispositivo no-f32 (raro en desktops)");
            return;
        }
    };

    println!("Dispositivo : {}", out.device_name());
    println!(
        "Sample rate : {} Hz · {} canales",
        out.sample_rate(),
        out.channels()
    );
    println!("Sube el volumen — deberías escuchar 3 pruebas de sonido.\n");

    let sr = out.sample_rate() as f32;

    // Genera un tono con envolvente (fade in/out) para evitar clics.
    let tone = |freq: f32, secs: f32, vol: f32| -> Vec<f32> {
        let n = (sr * secs) as usize;
        (0..n)
            .map(|i| {
                let t = i as f32 / sr;
                let env = (t / secs).min(1.0).min((secs - t) / 0.02).min(1.0); // fade
                (t * freq * 2.0 * std::f32::consts::PI).sin() * vol * env
            })
            .collect()
    };

    // 1) A (440 Hz)
    println!("1/3 Tono 440 Hz...");
    out.play(Channel::new(tone(440.0, 0.5, 0.3)));
    std::thread::sleep(std::time::Duration::from_millis(700));

    // 2) Barrida 200→1200 Hz
    println!("2/3 Barrida de frecuencia...");
    let sweep: Vec<f32> = {
        let secs = 1.2;
        let n = (sr * secs) as usize;
        (0..n)
            .map(|i| {
                let t = i as f32 / sr;
                let f = 200.0 + 1000.0 * (t / secs);
                (2.0 * std::f32::consts::PI * f * t).sin() * 0.22
            })
            .collect()
    };
    out.play(Channel::new(sweep));
    std::thread::sleep(std::time::Duration::from_millis(1400));

    // 3) Mini melodía (A4 C5 E5 A5) — notas de 0.25 s encadenadas
    println!("3/3 Mini melodía...");
    let mut melody: Vec<f32> = Vec::new();
    for &f in &[440.0, 523.25, 659.25, 880.0, 659.25, 523.25, 440.0] {
        melody.extend(tone(f, 0.25, 0.28));
    }
    out.play(Channel::new(melody));
    std::thread::sleep(std::time::Duration::from_millis(2200));

    // 4) WAV opcional — se busca en el directorio actual Y junto al .exe
    //    (cargo run usa CWD = raíz del proyecto; el exe corre desde
    //    target/release/examples — cubrimos ambos).
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.to_path_buf()));
    let mut wav_path: Option<std::path::PathBuf> = None;
    for cand in [
        std::path::PathBuf::from("test.wav"),
        std::path::PathBuf::from("target/release/examples/test.wav"),
        std::path::PathBuf::from("target/debug/examples/test.wav"),
    ] {
        if cand.exists() {
            wav_path = Some(cand);
            break;
        }
    }
    if wav_path.is_none() {
        if let Some(dir) = &exe_dir {
            let cand = dir.join("test.wav");
            if cand.exists() {
                wav_path = Some(cand);
            }
        }
    }
    if let Some(path) = wav_path {
        match nova3d::audio_wav::load_wav(&path) {
            Ok(wav) => {
                println!(
                    "Reproduciendo {} ({} Hz)...",
                    path.display(),
                    wav.sample_rate
                );
                if wav.sample_rate != out.sample_rate() {
                    println!(
                        "  ⚠️  el WAV es {} Hz y el dispositivo {} Hz: sonará con pitch \
                          distinto (remuestreo = fase siguiente)",
                        wav.sample_rate,
                        out.sample_rate()
                    );
                }
                out.play(nova3d::audio_wav::wav_to_channel(&wav));
                std::thread::sleep(std::time::Duration::from_secs(3));
            }
            Err(e) => eprintln!("Error leyendo {}: {e}", path.display()),
        }
    } else {
        println!("(sin test.wav — se busca en el CWD, target/*/examples/ y junto al .exe)");
    }

    println!("\n✅ Si escuchaste los tonos, la salida de audio funciona.");
    println!("El motor ya tiene: render GPU en ventana + sombras dinámicas + FX + AUDIO.");
}

#[cfg(not(feature = "audio"))]
fn main() {
    println!("ERROR: Este demo requiere el feature 'audio'.");
    println!("\nCompila con:");
    println!("  cargo run --release --features audio --example audio_demo");
}
