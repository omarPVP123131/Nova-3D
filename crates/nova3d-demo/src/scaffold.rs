//! Project scaffolding / `nova new` (roadmap M14-190): generate a starter game
//! project from a template.

/// Returns a `main.rs` template for a new game called `name`.
pub fn scaffold_main_rs(name: &str) -> String {
    let mut s = String::new();
    s.push_str(&format!("//! {name} — a Nova 3D game.\n"));
    s.push_str("use nova3d::Game;\n");
    s.push_str("use nova3d::ecs::World;\n\n");
    s.push_str("fn main() {\n");
    s.push_str("    let mut game = Game::new();\n\n");
    s.push_str("    // Register gameplay systems here.\n");
    s.push_str("    game.add_system(|_w: &mut World| {\n");
    s.push_str("        // Update logic per tick.\n");
    s.push_str("    });\n\n");
    s.push_str("    // Run a short simulation.\n");
    s.push_str("    game.run_for(60);\n");
    s.push_str(&format!(
        "    println!(\"Welcome to {name}! ({} ticks simulated)\", 60);\n",
        "{}"
    ));
    s.push_str("}\n");
    s
}

/// Returns a `Cargo.toml` template.
pub fn scaffold_cargo_toml(name: &str) -> String {
    let mut s = String::new();
    s.push_str("[package]\n");
    s.push_str(&format!("name = \"{name}\"\n"));
    s.push_str("version = \"0.1.0\"\n");
    s.push_str("edition = \"2021\"\n\n");
    s.push_str("[dependencies]\n");
    s.push_str("nova3d = { path = \"../nova3d\" }\n");
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn templates_are_non_empty() {
        let main = scaffold_main_rs("MyGame");
        let cargo = scaffold_cargo_toml("MyGame");
        assert!(main.contains("MyGame"));
        assert!(cargo.contains("nova3d"));
    }
}
