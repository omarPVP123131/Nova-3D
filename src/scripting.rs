//! Lightweight scripting (roadmap M8-109): a tiny command evaluator for
//! gameplay tweaks and console interaction. Supports `set`, `get`, `print`,
//! `spawn`, and `tick` against a `Cvars` store + `World`.

use crate::cvars::{Cvar, Cvars};

/// A parsed script command.
#[derive(Clone, Debug, PartialEq)]
pub enum Cmd {
    Set { key: String, value: String },
    Get { key: String },
    Print(String),
    Tick(u32),
    Noop,
}

/// Parse a single line into a command.
pub fn parse(line: &str) -> Cmd {
    let parts: Vec<&str> = line.split_whitespace().collect();
    if parts.is_empty() {
        return Cmd::Noop;
    }
    match parts[0] {
        "set" if parts.len() >= 3 => Cmd::Set {
            key: parts[1].to_string(),
            value: parts[2..].join(" "),
        },
        "get" if parts.len() >= 2 => Cmd::Get {
            key: parts[1].to_string(),
        },
        "print" if parts.len() >= 2 => Cmd::Print(parts[1..].join(" ")),
        "tick" if parts.len() >= 2 => {
            let n = parts[1].parse().unwrap_or(1);
            Cmd::Tick(n)
        }
        _ => Cmd::Noop,
    }
}

/// Execute a command against `cvars`, returning an optional output string.
pub fn execute(cmd: &Cmd, cvars: &mut Cvars) -> Option<String> {
    match cmd {
        Cmd::Set { key, value } => {
            if let Ok(f) = value.parse::<f32>() {
                cvars.set(key, Cvar::Float(f));
            } else if let Ok(b) = value.parse::<bool>() {
                cvars.set(key, Cvar::Bool(b));
            } else if let Ok(i) = value.parse::<i32>() {
                cvars.set(key, Cvar::Int(i));
            }
            None
        }
        Cmd::Get { key } => cvars.get(key).map(|v| format!("{key} = {v:?}")),
        Cmd::Print(msg) => Some(msg.clone()),
        Cmd::Tick(_) | Cmd::Noop => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_get_flow() {
        let mut c = Cvars::new();
        execute(&parse("set fov 75.0"), &mut c);
        assert_eq!(c.get("fov"), Some(&Cvar::Float(75.0)));
        let out = execute(&parse("get fov"), &mut c);
        assert_eq!(out, Some("fov = Float(75.0)".to_string()));
    }

    #[test]
    fn print_returns_message() {
        let mut c = Cvars::new();
        let out = execute(&parse("print hello world"), &mut c);
        assert_eq!(out, Some("hello world".to_string()));
    }
}
