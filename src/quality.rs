//! Quality presets (roadmap M13-180): configurable resolution, MSAA, shadow
//! quality and PCF softness — one enum covers the whole spectrum.

/// Preset quality level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QualityPreset {
    Low,
    Medium,
    High,
    Ultra,
}

/// Resolved quality settings applied to the renderer + shadow pass.
#[derive(Clone, Debug)]
pub struct QualitySettings {
    pub width: u32,
    pub height: u32,
    pub msaa: u32,
    pub shadows: bool,
    pub shadow_map_size: u32,
    pub pcf_samples: u32,
    pub shadow_darkness: f32,
}

impl QualitySettings {
    /// Conservative CPU-first starting point for older systems. Actual frame
    /// rate depends on the scene, CPU, drivers and display environment.
    pub fn legacy() -> Self {
        Self {
            width: 320,
            height: 240,
            msaa: 1,
            shadows: false,
            shadow_map_size: 0,
            pcf_samples: 0,
            shadow_darkness: 0.0,
        }
    }
}

impl QualityPreset {
    pub fn settings(self) -> QualitySettings {
        match self {
            Self::Low => QualitySettings {
                width: 480,
                height: 320,
                msaa: 1,
                shadows: false,
                shadow_map_size: 0,
                pcf_samples: 0,
                shadow_darkness: 0.0,
            },
            Self::Medium => QualitySettings {
                width: 480,
                height: 320,
                msaa: 1,
                shadows: true,
                shadow_map_size: 256,
                pcf_samples: 1,
                shadow_darkness: 0.45,
            },
            Self::High => QualitySettings {
                width: 640,
                height: 480,
                msaa: 1,
                shadows: true,
                shadow_map_size: 256,
                pcf_samples: 3,
                shadow_darkness: 0.5,
            },
            Self::Ultra => QualitySettings {
                width: 800,
                height: 600,
                msaa: 1,
                shadows: true,
                shadow_map_size: 384,
                pcf_samples: 3,
                shadow_darkness: 0.55,
            },
        }
    }

    pub fn parse(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "low" => Self::Low,
            "high" => Self::High,
            "ultra" => Self::Ultra,
            _ => Self::Medium,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Low => "Low",
            Self::Medium => "Medium",
            Self::High => "High",
            Self::Ultra => "Ultra",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_escalate() {
        let l = QualityPreset::Low.settings();
        let u = QualityPreset::Ultra.settings();
        assert!(u.width >= l.width);
        assert!(u.shadows);
        assert!(!l.shadows);
    }

    #[test]
    fn legacy_has_low_resolution_and_no_shadows() {
        let s = QualitySettings::legacy();
        assert_eq!((s.width, s.height, s.msaa), (320, 240, 1));
        assert!(!s.shadows);
    }

    #[test]
    fn parse_works() {
        assert_eq!(QualityPreset::parse("ultra"), QualityPreset::Ultra);
        assert_eq!(QualityPreset::parse("unknown"), QualityPreset::Medium);
    }
}
