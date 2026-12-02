//! Valida los tres shaders WGSL del backend GPU con naga, SIN GPU.
//! Extrae los shaders directamente de `src/gpu_backend.rs` para que siempre
//! se verifique el código REAL (sin copias que se desincronicen).
//!
//!   cargo run --example wgsl_check
//!
//! Útil en CI y en máquinas sin GPU: un error de sintaxis/tipos en cualquier
//! shader (principal, shadow pass, pack de terror) falla aquí y no en la
//! máquina del usuario.

/// Extrae el contenido de `pub const {name}: &str = r#"..."#;` del fuente.
fn extract(src: &str, name: &str) -> String {
    let apertura = format!("pub const {name}: &str = r#\"");
    let start = src
        .find(&apertura)
        .unwrap_or_else(|| panic!("no se encontró `pub const {name}` en gpu_backend.rs"))
        + apertura.len();
    let end = start
        + src[start..]
            .find("\"#;")
            .unwrap_or_else(|| panic!("`{name}` no cierra su raw string"));
    src[start..end].to_string()
}

fn main() {
    let src = include_str!("../src/gpu_backend.rs");
    let mut ok = 0;
    for name in ["SHADER", "SHADOW_SHADER", "FX_SHADER"] {
        let wgsl = extract(src, name);
        let module = naga::front::wgsl::parse_str(&wgsl)
            .unwrap_or_else(|e| panic!("❌ {name}: error de parseo:\n{e}"));
        let mut validator = naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::empty(),
        );
        validator
            .validate(&module)
            .unwrap_or_else(|e| panic!("❌ {name}: error de validación:\n{e}"));
        println!("✅ {name}: WGSL válido ({} líneas)", wgsl.lines().count());
        ok += 1;
    }
    println!("\n{ok}/3 shaders validados con naga (el compilador de wgpu).");
}
