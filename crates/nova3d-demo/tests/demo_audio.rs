#[path = "../examples/demo_tecnica_shared/mod.rs"]
#[allow(dead_code)]
mod demo;
#[path = "../examples/demo_tecnica_shared/sonido.rs"]
mod sonido;
use nova3d::audio::{AudioMixer, Channel};
#[test]
fn both_cues_are_bounded_faded_and_generated_at_actual_rate() {
    for rate in [8000, 44100, 48000, 96000] {
        let a = sonido::cue(rate, true);
        let b = sonido::cue(rate, false);
        assert_eq!(a.len(), (rate as usize * 120) / 1000);
        assert_eq!(a.len(), b.len());
        assert_eq!(a[0], 0.);
        assert_eq!(*a.last().unwrap(), 0.);
        assert_eq!(b[0], 0.);
        assert_eq!(*b.last().unwrap(), 0.);
        assert!(a
            .iter()
            .chain(&b)
            .all(|v| v.is_finite() && v.abs() <= 0.120001));
        assert!(a.iter().any(|v| v.abs() > 0.1));
        assert_ne!(a, b);
    }
    assert!(sonido::cue(0, true).is_empty());
}
#[test]
fn cues_pass_through_engine_mixer_and_finish() {
    let samples = sonido::cue(48000, true);
    let mut mixer = AudioMixer::new();
    mixer.play(Channel::new(samples.clone()));
    let mut out = vec![0.; samples.len() + 64];
    mixer.mix(&mut out);
    assert_eq!(&out[..samples.len()], samples.as_slice());
    assert!(out[samples.len()..].iter().all(|x| *x == 0.));
    assert!(mixer.channels.is_empty());
}
#[test]
fn only_successful_interaction_generates_a_cue_not_failed_or_movement() {
    let mut state = demo::Demo::default();
    let press = demo::Controls {
        interact: true,
        ..Default::default()
    };
    let mut tones = Vec::new();
    if state.step(press, 0.) {
        tones.push(sonido::cue(48000, state.enabled));
    }
    assert!(tones.is_empty());
    for _ in 0..130 {
        if state.step(
            demo::Controls {
                forward: 1.,
                ..Default::default()
            },
            1. / 60.,
        ) {
            tones.push(sonido::cue(48000, state.enabled));
        }
    }
    assert!(tones.is_empty());
    assert!(state.step(press, 0.));
    tones.push(sonido::cue(48000, state.enabled));
    assert!(state.enabled);
    assert!(state.step(press, 0.));
    tones.push(sonido::cue(48000, state.enabled));
    assert_eq!(tones.len(), 2);
    assert_ne!(tones[0], tones[1]);
}
