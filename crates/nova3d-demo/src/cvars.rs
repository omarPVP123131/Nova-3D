//! Developer console variables (roadmap M11-157): runtime-tunable numbers and
//! flags for gameplay/graphics tweaking, usable headlessly.

use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq)]
pub enum Cvar {
    Float(f32),
    Int(i32),
    Bool(bool),
}

#[derive(Clone, Debug, Default)]
pub struct Cvars {
    vars: HashMap<String, Cvar>,
}

impl Cvars {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, name: &str, value: Cvar) {
        self.vars.insert(name.to_string(), value);
    }

    pub fn get(&self, name: &str) -> Option<&Cvar> {
        self.vars.get(name)
    }

    pub fn set(&mut self, name: &str, value: Cvar) {
        self.vars.insert(name.to_string(), value);
    }

    /// Toggle a bool cvar; returns the new value (false if missing).
    pub fn toggle(&mut self, name: &str) -> bool {
        let next = !matches!(self.vars.get(name), Some(Cvar::Bool(true)));
        self.vars.insert(name.to_string(), Cvar::Bool(next));
        next
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn register_get_toggle() {
        let mut c = Cvars::new();
        c.register("fov", Cvar::Float(70.0));
        c.register("god_mode", Cvar::Bool(false));
        assert_eq!(c.get("fov"), Some(&Cvar::Float(70.0)));
        assert!(c.toggle("god_mode"));
        assert_eq!(c.get("god_mode"), Some(&Cvar::Bool(true)));
    }
}
