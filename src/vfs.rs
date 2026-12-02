//! Virtual filesystem (roadmap M5-74): in-memory file mounts for pak/mod support.

use std::collections::HashMap;

#[derive(Clone, Debug, Default)]
pub struct VirtualFS {
    files: HashMap<String, Vec<u8>>,
}

impl VirtualFS {
    pub fn new() -> Self {
        Self::default()
    }

    /// Mount a file at `path` with the given `data`.
    pub fn mount(&mut self, path: &str, data: Vec<u8>) {
        self.files.insert(path.to_string(), data);
    }

    /// Read a file by path.
    pub fn read(&self, path: &str) -> Option<&[u8]> {
        self.files.get(path).map(|v| v.as_slice())
    }

    /// Check if a file exists.
    pub fn exists(&self, path: &str) -> bool {
        self.files.contains_key(path)
    }

    /// List all mounted paths.
    pub fn list(&self) -> Vec<&str> {
        self.files.keys().map(|s| s.as_str()).collect()
    }

    pub fn len(&self) -> usize {
        self.files.len()
    }

    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mount_read_exists() {
        let mut vfs = VirtualFS::new();
        vfs.mount("/models/hero.nova", vec![1, 2, 3]);
        assert!(vfs.exists("/models/hero.nova"));
        assert_eq!(vfs.read("/models/hero.nova"), Some(&[1, 2, 3][..]));
        assert!(!vfs.exists("/missing"));
    }
}
