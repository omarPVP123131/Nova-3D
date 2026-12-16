#![allow(clippy::all)]
//! Asset pipeline extras: job system (M5-66), hot-reload (M5-67),
//! cooker (M5-72), manifest (M5-73).

use std::collections::HashMap;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;

// ---- Job system (M5-66) ----

type Job = Box<dyn FnOnce() + Send + 'static>;

pub struct JobSystem {
    sender: Option<mpsc::Sender<Job>>,
    handles: Vec<thread::JoinHandle<()>>,
    pending: Arc<Mutex<usize>>,
}

impl JobSystem {
    pub fn new(worker_count: usize) -> Self {
        let (tx, rx) = mpsc::channel::<Job>();
        let rx = Arc::new(Mutex::new(rx));
        let pending = Arc::new(Mutex::new(0usize));
        let mut handles = Vec::new();
        for _ in 0..worker_count {
            let rx = Arc::clone(&rx);
            let pending = Arc::clone(&pending);
            handles.push(thread::spawn(move || loop {
                let job = {
                    let lock = rx.lock().unwrap();
                    lock.recv()
                };
                match job {
                    Ok(j) => {
                        j();
                        let mut p = pending.lock().unwrap();
                        *p = p.saturating_sub(1);
                    }
                    Err(_) => break,
                }
            }));
        }
        Self {
            sender: Some(tx),
            handles,
            pending,
        }
    }

    pub fn submit(&self, job: impl FnOnce() + Send + 'static) {
        {
            let mut p = self.pending.lock().unwrap();
            *p += 1;
        }
        self.sender.as_ref().unwrap().send(Box::new(job)).ok();
    }

    pub fn pending_count(&self) -> usize {
        *self.pending.lock().unwrap()
    }

    pub fn wait_idle(&self) {
        while self.pending_count() > 0 {
            thread::sleep(std::time::Duration::from_millis(1));
        }
    }
}

impl Drop for JobSystem {
    fn drop(&mut self) {
        self.sender.take();
        for h in self.handles.drain(..) {
            h.join().ok();
        }
    }
}

// ---- Hot-reload (M5-67) ----

/// Tracks file modification times to detect changes.
#[derive(Clone, Debug, Default)]
pub struct HotReload {
    mtimes: HashMap<String, std::time::SystemTime>,
}

impl HotReload {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn watch(&mut self, path: &str) -> bool {
        match std::fs::metadata(path) {
            Ok(meta) => {
                if let Ok(mtime) = meta.modified() {
                    let changed = self.mtimes.get(path) != Some(&mtime);
                    self.mtimes.insert(path.to_string(), mtime);
                    changed
                } else {
                    false
                }
            }
            Err(_) => false,
        }
    }
}

// ---- Offline cooker (M5-72) ----

#[derive(Clone, Debug)]
pub struct CookedMesh {
    pub vertex_count: u32,
    pub triangle_count: u32,
    pub has_normals: bool,
    pub has_uvs: bool,
    pub mipmap_levels: u32,
}

pub fn cook_mesh(mesh: &nova3d_core::mesh::Mesh) -> CookedMesh {
    CookedMesh {
        vertex_count: mesh.vertices.len() as u32,
        triangle_count: mesh.triangle_count() as u32,
        has_normals: mesh.vertices.iter().any(|v| v.normal.length() > 0.5),
        has_uvs: mesh.vertices.iter().any(|v| v.uv.x != 0.0 || v.uv.y != 0.0),
        mipmap_levels: 4,
    }
}

// ---- Versioned manifest (M5-73) ----

#[derive(Clone, Debug, Default)]
pub struct Manifest {
    pub entries: HashMap<String, AssetEntry>,
}

#[derive(Clone, Debug)]
pub struct AssetEntry {
    pub hash: u64,
    pub version: u32,
    pub size_bytes: u64,
}

impl Manifest {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn add(&mut self, path: &str, hash: u64, size: u64) {
        self.entries.insert(
            path.to_string(),
            AssetEntry {
                hash,
                version: 1,
                size_bytes: size,
            },
        );
    }
    /// Returns true if the entry is new or the hash changed.
    pub fn diff(&self, path: &str, hash: u64) -> bool {
        match self.entries.get(path) {
            None => true,
            Some(e) => e.hash != hash,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nova3d_core::primitives;

    #[test]
    fn job_system_runs_tasks() {
        let js = JobSystem::new(2);
        let counter = Arc::new(Mutex::new(0i32));
        for _ in 0..10 {
            let c = Arc::clone(&counter);
            js.submit(move || {
                *c.lock().unwrap() += 1;
            });
        }
        js.wait_idle();
        assert_eq!(*counter.lock().unwrap(), 10);
    }

    #[test]
    fn cooker_reports_mesh_stats() {
        let mesh = primitives::cube(1.0);
        let cooked = cook_mesh(&mesh);
        assert_eq!(cooked.triangle_count, 12);
        assert!(cooked.has_normals);
    }

    #[test]
    fn manifest_diffs() {
        let mut m = Manifest::new();
        m.add("hero.nova", 123, 1024);
        assert!(m.diff("hero.nova", 999)); // hash changed
        assert!(!m.diff("hero.nova", 123)); // same
        assert!(m.diff("new.nova", 0)); // new
    }
}
