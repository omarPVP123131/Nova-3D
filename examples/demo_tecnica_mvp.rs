//! Interactive technical demonstration, not a game or shipping window layer.
//! CPU: cargo run --release --example demo_tecnica_mvp
//! GPU: cargo run --release --features gpu --example demo_tecnica_mvp -- --gpu
//! Controls: WASD; arrows or left-button drag to look; E interaction; Esc exit.
#[path = "demo_tecnica_shared/mod.rs"]
mod demo;
use minifb::{InputCallback, Key, MouseButton, MouseMode, Scale, Window, WindowOptions};
use nova3d::{fog::FogSettings, retro_style::RetroSettings, Framebuffer, SoftwareBackend};
use std::{cell::Cell, path::PathBuf, rc::Rc, time::Instant};

// Latch short key presses even when down+up arrive in the same event pump.
// Rearm E only after the frame observes it released; avoids held-key repeats.
#[derive(Default)]
struct KeyEvents {
    interact: Cell<bool>,
    interact_armed: Cell<bool>,
    escape: Cell<bool>,
}
struct Callback(Rc<KeyEvents>);
impl InputCallback for Callback {
    fn add_char(&mut self, _: u32) {}
    fn set_key_state(&mut self, key: Key, down: bool) {
        if down && key == Key::E && self.0.interact_armed.replace(false) {
            self.0.interact.set(true);
        }
        if down && key == Key::Escape {
            self.0.escape.set(true);
        }
    }
}
const W: u32 = 320;
const H: u32 = 240;

// Opt-in only. Failure to open the default device never blocks the demo.
struct DemoAudio {
    #[cfg(feature = "audio")]
    output: Option<nova3d::audio_out::AudioOutput>,
    #[cfg(feature = "audio")]
    cues: [Vec<f32>; 2],
}
impl DemoAudio {
    fn new(requested: bool) -> Self {
        #[cfg(feature = "audio")]
        {
            let output = if requested {
                match nova3d::audio_out::AudioOutput::new() {
                    Ok(device) => {
                        println!(
                            "audio=activo dispositivo={} tasa={} canales={}",
                            device.device_name(),
                            device.sample_rate(),
                            device.channels()
                        );
                        Some(device)
                    }
                    Err(err) => {
                        eprintln!("audio=no disponible ({err}); la demo continua en silencio");
                        None
                    }
                }
            } else {
                println!("audio=desactivado (opcional: --audio)");
                None
            };
            let cues = output
                .as_ref()
                .map(|x| {
                    [
                        demo::sonido::cue(x.sample_rate(), false),
                        demo::sonido::cue(x.sample_rate(), true),
                    ]
                })
                .unwrap_or_default();
            Self { output, cues }
        }
        #[cfg(not(feature = "audio"))]
        {
            if requested {
                eprintln!(
                    "audio=no compilado; usar --features audio; la demo continua en silencio"
                );
            } else {
                println!("audio=desactivado");
            }
            Self {}
        }
    }
    fn interact(&self, activated: bool) {
        #[cfg(feature = "audio")]
        if let Some(out) = &self.output {
            out.play(nova3d::audio::Channel::new(
                self.cues[usize::from(activated)].clone(),
            ));
            println!("audio=sonido encolado estado={activated}");
        }
        #[cfg(not(feature = "audio"))]
        let _ = activated;
    }
}

enum Render {
    Cpu(SoftwareBackend),
    #[cfg(feature = "gpu")]
    Gpu(nova3d::gpu_backend::GpuBackend),
}
impl Render {
    fn frame(&self, state: &demo::Demo, scene: &nova3d::Scene) -> Framebuffer {
        let cam = state.camera(W as f32 / H as f32);
        match self {
            Self::Cpu(cpu) => cpu.render_scene_with_effects(
                scene,
                &cam,
                RetroSettings::default(),
                FogSettings::default(),
            ),
            #[cfg(feature = "gpu")]
            Self::Gpu(gpu) => gpu.render_with_effects(
                scene,
                &cam,
                RetroSettings::default(),
                FogSettings::default(),
            ),
        }
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let gpu = args.iter().any(|x| x == "--gpu");
    let audio_requested = args.iter().any(|x| x == "--audio");
    let auto = args.iter().any(|x| x == "--auto");
    let auto_double = args.iter().any(|x| x == "--auto-double");
    let frames = args.iter().find_map(|x| {
        x.strip_prefix("--frames=")
            .and_then(|v| v.parse::<u64>().ok())
    });
    let captures = args
        .iter()
        .find_map(|x| x.strip_prefix("--capture-dir=").map(PathBuf::from));
    if auto && frames.is_none() {
        return Err("--auto requires --frames=N".into());
    }
    if auto_double && !auto {
        return Err("--auto-double requires --auto".into());
    }
    let renderer = if gpu {
        #[cfg(feature = "gpu")]
        {
            let backend =
                nova3d::gpu_backend::GpuBackend::new(W, H).map_err(std::io::Error::other)?;
            println!(
                "backend=GPU offscreen/readback adapter={}",
                backend.adapter_info
            );
            Render::Gpu(backend)
        }
        #[cfg(not(feature = "gpu"))]
        {
            return Err("--gpu requires --features gpu".into());
        }
    } else {
        println!("backend=CPU software");
        Render::Cpu(SoftwareBackend::new(W, H))
    };
    if let Some(dir) = &captures {
        std::fs::create_dir_all(dir)?;
    }
    let mut window = Window::new(
        "Nova demo tecnica | WASD mover | flechas o arrastrar mirar | E usar | Esc salir",
        W as usize,
        H as usize,
        WindowOptions {
            resize: false,
            scale: Scale::X2,
            ..Default::default()
        },
    )?;
    window.set_target_fps(60);
    let audio = DemoAudio::new(audio_requested);
    let events = Rc::new(KeyEvents::default());
    events.interact_armed.set(true);
    window.set_input_callback(Box::new(Callback(Rc::clone(&events))));
    let mut state = demo::Demo::default();
    let scenes = [demo::scene(false), demo::scene(true)];
    let mut buffer = vec![0u32; (W * H) as usize];
    let mut n = 0u64;
    let mut last = Instant::now();
    let mut mouse = None;
    let mut interactions = 0u64;
    while window.is_open() && !events.escape.replace(false) && frames.map_or(true, |f| n < f) {
        let pressed_interact = events.interact.replace(false);
        if !window.is_key_down(Key::E) {
            events.interact_armed.set(true);
        }
        let now = Instant::now();
        let dt = if auto {
            1. / 60.
        } else {
            now.duration_since(last).as_secs_f32()
        };
        last = now;
        let mut input = demo::Controls::default();
        if auto {
            input.forward = if n < 130 { 1. } else { 0. };
            input.interact = n == 130 || (auto_double && n == 140);
        } else if window.is_active() {
            input.forward =
                window.is_key_down(Key::W) as u8 as f32 - window.is_key_down(Key::S) as u8 as f32;
            input.right =
                window.is_key_down(Key::D) as u8 as f32 - window.is_key_down(Key::A) as u8 as f32;
            input.yaw_delta = (window.is_key_down(Key::Right) as u8 as f32
                - window.is_key_down(Key::Left) as u8 as f32)
                * 1.7
                * dt.min(0.1);
            input.pitch_delta = (window.is_key_down(Key::Up) as u8 as f32
                - window.is_key_down(Key::Down) as u8 as f32)
                * 1.4
                * dt.min(0.1);
            let pos = window.get_mouse_pos(MouseMode::Pass);
            if window.get_mouse_down(MouseButton::Left) {
                if let (Some((x, y)), Some((px, py))) = (pos, mouse) {
                    input.yaw_delta += (x - px) * 0.003;
                    input.pitch_delta -= (y - py) * 0.003;
                }
            }
            mouse = pos;
            input.interact = pressed_interact;
        } else {
            mouse = None;
        }
        if state.step(input, dt) {
            interactions += 1;
            audio.interact(state.enabled);
            println!(
                "interaction frame={n} enabled={} pos={:.3},{:.3}",
                state.enabled, state.pos.x, state.pos.z
            );
        }
        let near = state.can_interact();
        window.set_title(&format!(
            "Nova demo | WASD mover | flechas/arrastrar mirar | E usar | {}",
            if near {
                "E: cambiar panel"
            } else {
                "acercate al panel"
            }
        ));
        let mut frame = renderer.frame(&state, &scenes[usize::from(state.enabled)]);
        let cross = if near {
            [95, 255, 164, 255]
        } else {
            [255, 255, 255, 255]
        };
        for i in -4..=4 {
            frame.set_pixel(W as i32 / 2 + i, H as i32 / 2, cross);
            frame.set_pixel(W as i32 / 2, H as i32 / 2 + i, cross);
        }
        if let Some(dir) = &captures {
            if n == 0
                || (auto && (n == 129 || n == 130 || (auto_double && n == 140)))
                || frames.map_or(false, |limit| n + 1 == limit)
            {
                frame.save_png(dir.join(format!("frame-{n:04}.png")))?;
            }
        }
        for (dst, p) in buffer.iter_mut().zip(&frame.pixels) {
            *dst = (u32::from(p.color[0]) << 16)
                | (u32::from(p.color[1]) << 8)
                | u32::from(p.color[2]);
        }
        window.update_with_buffer(&buffer, W as usize, H as usize)?;
        n += 1;
    }
    println!(
        "frames={n} interactions={interactions} enabled={} position={:.4},{:.4} auto={auto}",
        state.enabled, state.pos.x, state.pos.z
    );
    if auto {
        let expected_interactions = if auto_double { 2 } else { 1 };
        let min_frames = if auto_double { 141 } else { 131 };
        if n < min_frames || interactions != expected_interactions || state.enabled == auto_double {
            return Err("automatic scenario incomplete".into());
        }
    }
    Ok(())
}
