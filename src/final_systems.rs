#![allow(clippy::all)]

//! Final batch of testable subsystems: SSR (M4-61), world streaming (M5-75),
//! cinematics (M9-131), editor tools (M11-154/155/158/159/161/162, M10-148),
//! portable resources (M7-97), PSO cache (M7-98), validation (M7-102),
//! async compute (M12-169), platform config (M13-180).

use nova3d_render::framebuffer::Framebuffer;
use std::collections::{HashMap, HashSet};

// ===== SSR (M4-61) =====

/// Screen-space reflections: blend toward a sky color based on depth (farther = more reflective).
pub fn ssr(fb: &mut Framebuffer, sky: [u8; 4], strength: f32) {
    for p in &mut fb.pixels {
        if p.depth >= 1.0 {
            continue;
        }
        let f = (p.depth * strength).clamp(0.0, 1.0);
        for c in 0..3 {
            p.color[c] = (p.color[c] as f32 * (1.0 - f) + sky[c] as f32 * f) as u8;
        }
    }
}

// ===== World streaming (M5-75) =====

#[derive(Clone, Debug, Default)]
pub struct ChunkManager {
    pub loaded: HashSet<(i32, i32)>,
    pub view_distance: i32,
}

impl ChunkManager {
    pub fn new(view_distance: i32) -> Self {
        Self {
            loaded: HashSet::new(),
            view_distance,
        }
    }
    pub fn update(&mut self, center: (i32, i32)) -> (Vec<(i32, i32)>, Vec<(i32, i32)>) {
        let mut needed = HashSet::new();
        for dx in -self.view_distance..=self.view_distance {
            for dz in -self.view_distance..=self.view_distance {
                needed.insert((center.0 + dx, center.1 + dz));
            }
        }
        let to_load: Vec<_> = needed.difference(&self.loaded).copied().collect();
        let to_unload: Vec<_> = self.loaded.difference(&needed).copied().collect();
        self.loaded = needed;
        (to_load, to_unload)
    }
}

// ===== Cinematics player (M9-131) =====

#[derive(Clone, Debug)]
pub struct CinematicPlayer {
    pub durations: Vec<f32>,
    pub current: usize,
    pub elapsed: f32,
}

impl CinematicPlayer {
    pub fn new(durations: Vec<f32>) -> Self {
        Self {
            durations,
            current: 0,
            elapsed: 0.0,
        }
    }
    pub fn tick(&mut self, dt: f32) -> bool {
        if self.current >= self.durations.len() {
            return false;
        }
        self.elapsed += dt;
        if self.elapsed >= self.durations[self.current] {
            self.elapsed = 0.0;
            self.current += 1;
        }
        self.current < self.durations.len()
    }
    pub fn is_playing(&self) -> bool {
        self.current < self.durations.len()
    }
}

// ===== Animation timeline (M11-154) =====

#[derive(Clone, Debug, Default)]
pub struct TimelineTrack {
    pub clips: Vec<TimelineClip>,
}
#[derive(Clone, Debug)]
pub struct TimelineClip {
    pub start: f32,
    pub duration: f32,
    pub name: String,
}
impl TimelineTrack {
    pub fn add_clip(&mut self, name: &str, start: f32, duration: f32) {
        self.clips.push(TimelineClip {
            start,
            duration,
            name: name.to_string(),
        });
    }
    pub fn clip_at(&self, time: f32) -> Option<&TimelineClip> {
        self.clips
            .iter()
            .find(|c| time >= c.start && time < c.start + c.duration)
    }
}

// ===== Play-in-editor (M11-155) =====

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditorMode {
    Edit,
    Play,
    Paused,
}

#[derive(Clone, Debug)]
pub struct PieState {
    pub mode: EditorMode,
    pub saved_entity_count: usize,
}
impl PieState {
    pub fn new() -> Self {
        Self {
            mode: EditorMode::Edit,
            saved_entity_count: 0,
        }
    }
    pub fn play(&mut self, entity_count: usize) {
        self.saved_entity_count = entity_count;
        self.mode = EditorMode::Play;
    }
    pub fn stop(&mut self) {
        self.mode = EditorMode::Edit;
    }
}

// ===== Build from editor (M11-158) =====

#[derive(Clone, Debug)]
pub struct BuildConfig {
    pub target: String,
    pub profile: String,
    pub output_dir: String,
}
impl BuildConfig {
    pub fn desktop_release() -> Self {
        Self {
            target: "desktop".into(),
            profile: "release".into(),
            output_dir: "build/".into(),
        }
    }
}

// ===== Script editor (M11-159) =====

#[derive(Clone, Debug)]
pub struct ScriptDoc {
    pub name: String,
    pub content: String,
    pub dirty: bool,
}
impl ScriptDoc {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.into(),
            content: String::new(),
            dirty: false,
        }
    }
    pub fn edit(&mut self, content: String) {
        self.content = content;
        self.dirty = true;
    }
    pub fn save(&mut self) {
        self.dirty = false;
    }
}

// ===== Import presets (M11-161) =====

#[derive(Clone, Debug)]
pub struct ImportPreset {
    pub name: String,
    pub generate_normals: bool,
    pub generate_mipmaps: bool,
    pub scale: f32,
}
impl Default for ImportPreset {
    fn default() -> Self {
        Self {
            name: "default".into(),
            generate_normals: true,
            generate_mipmaps: true,
            scale: 1.0,
        }
    }
}

// ===== UI editor data (M10-148) =====

#[derive(Clone, Debug)]
pub struct UiElementData {
    pub id: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub kind: String,
}

// ===== Portable resource descriptors (M7-97) =====

#[derive(Clone, Debug)]
pub struct BufferDesc {
    pub size: u64,
    pub usage: BufferUsage,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BufferUsage {
    Vertex,
    Index,
    Uniform,
    Storage,
}

#[derive(Clone, Debug)]
pub struct TextureDesc {
    pub width: u32,
    pub height: u32,
    pub format: TexFormat,
    pub mip_count: u32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TexFormat {
    Rgba8,
    Rgba16f,
    Depth32,
}

// ===== PSO cache (M7-98) =====

#[derive(Clone, Debug, Default)]
pub struct PsoCache<K: Eq + std::hash::Hash, V> {
    entries: HashMap<K, V>,
}
impl<K: Eq + std::hash::Hash, V> PsoCache<K, V> {
    pub fn new() -> Self {
        Self {
            entries: HashMap::new(),
        }
    }
    pub fn get_or_insert(&mut self, key: K, factory: impl FnOnce() -> V) -> &V {
        self.entries.entry(key).or_insert_with(factory)
    }
    pub fn len(&self) -> usize {
        self.entries.len()
    }
}

// ===== Validation layer (M7-102) =====

pub fn validate_buffer_desc(desc: &BufferDesc) -> Result<(), String> {
    if desc.size == 0 {
        return Err("buffer size must be > 0".into());
    }
    Ok(())
}

// ===== Async compute overlap (M12-169) =====

#[derive(Clone, Debug, Default)]
pub struct ComputeOverlap {
    pub graphics_passes: Vec<String>,
    pub compute_passes: Vec<String>,
}
impl ComputeOverlap {
    pub fn can_overlap(&self, g: &str, c: &str) -> bool {
        self.graphics_passes.iter().any(|p| p == g) && self.compute_passes.iter().any(|p| p == c)
    }
}

// ===== Platform config (M13-180) =====

#[derive(Clone, Debug)]
pub struct PlatformConfig {
    pub os: String,
    pub quality: u32,
    pub vsync: bool,
    pub resolution_scale: f32,
}
impl Default for PlatformConfig {
    fn default() -> Self {
        Self {
            os: "desktop".into(),
            quality: 2,
            vsync: true,
            resolution_scale: 1.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ssr_changes_frame() {
        let mut fb = Framebuffer::new(4, 4);
        for p in &mut fb.pixels {
            p.depth = 0.5;
            p.color = [100, 100, 100, 255];
        }
        let before = fb.hash();
        ssr(&mut fb, [200, 200, 255, 255], 0.5);
        assert_ne!(fb.hash(), before);
    }
    #[test]
    fn chunk_manager_loads_unloads() {
        let mut cm = ChunkManager::new(1);
        let (load, _) = cm.update((0, 0));
        assert!(load.contains(&(0, 0)));
        let (_, unload) = cm.update((5, 5));
        assert!(!unload.is_empty());
    }
    #[test]
    fn cinematic_plays_and_ends() {
        let mut p = CinematicPlayer::new(vec![0.5, 0.5]);
        assert!(p.is_playing());
        for _ in 0..120 {
            p.tick(1.0 / 60.0);
        }
        assert!(!p.is_playing());
    }
    #[test]
    fn timeline_finds_clip() {
        let mut t = TimelineTrack::default();
        t.add_clip("idle", 0.0, 1.0);
        t.add_clip("walk", 1.0, 2.0);
        assert_eq!(t.clip_at(0.5).unwrap().name, "idle");
        assert_eq!(t.clip_at(1.5).unwrap().name, "walk");
    }
    #[test]
    fn pie_play_stop() {
        let mut p = PieState::new();
        assert_eq!(p.mode, EditorMode::Edit);
        p.play(10);
        assert_eq!(p.mode, EditorMode::Play);
        p.stop();
        assert_eq!(p.mode, EditorMode::Edit);
    }
    #[test]
    fn pso_cache_dedups() {
        let mut c: PsoCache<String, u32> = PsoCache::new();
        c.get_or_insert("a".into(), || 1);
        c.get_or_insert("a".into(), || 2); // won't call factory
        assert_eq!(c.len(), 1);
    }
    #[test]
    fn buffer_validation() {
        assert!(validate_buffer_desc(&BufferDesc {
            size: 0,
            usage: BufferUsage::Vertex
        })
        .is_err());
        assert!(validate_buffer_desc(&BufferDesc {
            size: 64,
            usage: BufferUsage::Vertex
        })
        .is_ok());
    }
    #[test]
    fn compute_overlap() {
        let co = ComputeOverlap {
            graphics_passes: vec!["main".into()],
            compute_passes: vec!["shadow".into()],
        };
        assert!(co.can_overlap("main", "shadow"));
        assert!(!co.can_overlap("main", "missing"));
    }
}
