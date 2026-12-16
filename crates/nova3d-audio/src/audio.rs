//! Headless audio mixer (roadmap M9-120): mixes playing channels into an output
//! buffer. No device — the math is fully testable.

#[derive(Clone, Debug)]
pub struct Channel {
    pub samples: Vec<f32>,
    pub head: usize,
    pub volume: f32,
    /// Paneo estéreo: -1 = todo izquierda, 0 = centro, +1 = todo derecha.
    /// Ley equal-power: constante de potencia en cualquier posición.
    pub pan: f32,
    pub playing: bool,
}

impl Channel {
    pub fn new(samples: Vec<f32>) -> Self {
        let playing = !samples.is_empty();
        Self {
            samples,
            head: 0,
            volume: 1.0,
            pan: 0.0,
            playing,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct AudioMixer {
    pub channels: Vec<Channel>,
    pub master: f32,
}

impl AudioMixer {
    pub fn new() -> Self {
        Self {
            channels: Vec::new(),
            master: 1.0,
        }
    }
    pub fn play(&mut self, channel: Channel) {
        self.channels.push(channel);
    }

    /// Mezcla estéreo con paneo equal-power (`pan` por canal). Los buffers
    /// L y R deben tener la misma longitud.
    pub fn mix_stereo(&mut self, out_l: &mut [f32], out_r: &mut [f32]) {
        for (l, r) in out_l.iter_mut().zip(out_r.iter_mut()) {
            *l = 0.0;
            *r = 0.0;
        }
        for ch in self.channels.iter_mut() {
            if !ch.playing {
                continue;
            }
            let angle = (ch.pan.clamp(-1.0, 1.0) + 1.0) * std::f32::consts::FRAC_PI_4;
            let (gl, gr) = (angle.cos(), angle.sin());
            for (i, (l, r)) in out_l.iter_mut().zip(out_r.iter_mut()).enumerate() {
                if let Some(&v) = ch.samples.get(ch.head + i) {
                    *l += v * ch.volume * gl * self.master;
                    *r += v * ch.volume * gr * self.master;
                } else {
                    ch.playing = false;
                    break;
                }
            }
            ch.head += out_l.len();
        }
        self.channels.retain(|c| c.playing);
    }

    /// Mix `n` samples into `out`; advancing each channel and stopping exhausted ones.
    pub fn mix(&mut self, out: &mut [f32]) {
        for s in out.iter_mut() {
            *s = 0.0;
        }
        for ch in self.channels.iter_mut() {
            if !ch.playing {
                continue;
            }
            for (i, s) in out.iter_mut().enumerate() {
                if let Some(&v) = ch.samples.get(ch.head + i) {
                    *s += v * ch.volume * self.master;
                } else {
                    ch.playing = false;
                    break;
                }
            }
            ch.head += out.len();
        }
        self.channels.retain(|c| c.playing);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixes_two_channels() {
        let mut m = AudioMixer::new();
        m.play(Channel::new(vec![0.5, 0.5]));
        m.play(Channel::new(vec![0.25, 0.25]));
        let mut out = [0.0f32; 2];
        m.mix(&mut out);
        assert!((out[0] - 0.75).abs() < 1e-3);
        assert!((out[1] - 0.75).abs() < 1e-3);
    }

    #[test]
    fn stereo_pan_izquierda_y_derecha() {
        let mut m = AudioMixer::new();
        let mut izq = Channel::new(vec![1.0, 1.0]);
        izq.pan = -1.0;
        let mut der = Channel::new(vec![1.0, 1.0]);
        der.pan = 1.0;
        m.play(izq);
        m.play(der);
        let mut l = [0.0f32; 2];
        let mut r = [0.0f32; 2];
        m.mix_stereo(&mut l, &mut r);
        assert!((l[0] - 1.0).abs() < 1e-3, "canal izq: {l:?}");
        assert!((r[0] - 1.0).abs() < 1e-3, "canal der: {r:?}");
    }

    #[test]
    fn stereo_centro_reparte_igual() {
        let mut m = AudioMixer::new();
        m.play(Channel::new(vec![0.8, 0.8]));
        let mut l = [0.0f32; 2];
        let mut r = [0.0f32; 2];
        m.mix_stereo(&mut l, &mut r);
        assert!((l[0] - r[0]).abs() < 1e-6);
        assert!((l[0] - 0.8 * std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-3);
    }

    #[test]
    fn stops_when_exhausted() {
        let mut m = AudioMixer::new();
        m.play(Channel::new(vec![1.0]));
        let mut out = [0.0f32; 4];
        m.mix(&mut out);
        assert_eq!(out[0], 1.0);
        assert!(m.channels.is_empty(), "exhausted channel is removed");
    }
}
