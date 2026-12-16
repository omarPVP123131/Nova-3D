//! Serializable engine configuration (roadmap M0-11): a simple `key = value`
//! store that saves/loads as text, with typed accessors.

use std::collections::BTreeMap;

#[derive(Clone, Debug, Default)]
pub struct Config {
    pub map: BTreeMap<String, String>,
}

impl Config {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn set(&mut self, key: &str, value: impl ToString) {
        self.map.insert(key.to_string(), value.to_string());
    }
    pub fn get(&self, key: &str) -> Option<&str> {
        self.map.get(key).map(|s| s.as_str())
    }
    pub fn get_f32(&self, key: &str) -> Option<f32> {
        self.get(key).and_then(|s| s.parse().ok())
    }
    pub fn get_bool(&self, key: &str) -> Option<bool> {
        self.get(key).map(|s| matches!(s, "true" | "1"))
    }

    /// Serialize to `key = value` lines (sorted).
    pub fn save(&self) -> String {
        self.map
            .iter()
            .map(|(k, v)| format!("{k} = {v}"))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Parse `key = value` lines, ignoring blanks and `#` comments.
    pub fn load(text: &str) -> Self {
        let mut c = Self::new();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                c.set(k.trim(), v.trim());
            }
        }
        c
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_typed_access() {
        let mut c = Config::new();
        c.set("width", 1024);
        c.set("fullscreen", "true");
        c.set("volume", 0.8);

        let text = c.save();
        let loaded = Config::load(&text);
        assert_eq!(loaded.get_f32("width"), Some(1024.0));
        assert_eq!(loaded.get_bool("fullscreen"), Some(true));
        assert_eq!(loaded.get_f32("volume"), Some(0.8));
    }

    #[test]
    fn ignores_comments_and_blanks() {
        let c = Config::load("# comment\n\n  name = nova  \n");
        assert_eq!(c.get("name"), Some("nova"));
    }
}
