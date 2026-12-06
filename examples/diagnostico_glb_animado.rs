//! Numeric GLB inspection; does not render, load textures, or validate visual appearance.
#[cfg(feature = "animated-gltf")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use nova3d::{animated_gltf::parse_glb, math::Vec3};
    let p = std::env::args().nth(1).ok_or("provide GLB path")?;
    let a = parse_glb(&std::fs::read(p)?)?;
    println!(
        "SUMMARY,{},{},{},{}",
        a.nodes.len(),
        a.skins.len(),
        a.primitives.len(),
        a.clips.len()
    );
    for (ci, c) in a.clips.iter().enumerate() {
        println!("CLIP,{},{:.9}", c.name, c.duration);
        for i in 0..16 {
            let w = a.sample_worlds(ci, c.duration * i as f32 / 16.)?;
            for name in [
                "Bone.005_base_soldier1",
                "Bone.015_base_soldier1",
                "Bone.038_base_soldier1",
                "Bone.009_base_soldier1",
                "Bone.012_base_soldier1",
            ] {
                let id = a
                    .nodes
                    .iter()
                    .position(|n| n.name == name)
                    .ok_or("missing expected bone")?;
                let p = w[id].transform_point(Vec3::ZERO);
                println!(
                    "BONE,{},{},{},{:.9},{:.9},{:.9}",
                    c.name, i, name, p.x, -p.z, p.y
                );
            }
            let mut count = 0;
            let mut min = Vec3::new(f32::INFINITY, f32::INFINITY, f32::INFINITY);
            let mut max = Vec3::new(f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
            let mut boot_min = f32::INFINITY;
            for (ix, p) in a.primitives.iter().enumerate() {
                for v in a.positions(ix, &w)? {
                    let t = w[p.node].transform_point(v);
                    if !t.x.is_finite() || !t.y.is_finite() || !t.z.is_finite() {
                        return Err("nonfinite deformed vertex".into());
                    }
                    if a.nodes[p.node].name == "boot war1_0" {
                        boot_min = boot_min.min(t.y);
                    }
                    min.x = min.x.min(t.x);
                    min.y = min.y.min(t.y);
                    min.z = min.z.min(t.z);
                    max.x = max.x.max(t.x);
                    max.y = max.y.max(t.y);
                    max.z = max.z.max(t.z);
                    count += 1;
                }
            }
            println!("BOOTS,{},{},{:.9}", c.name, i, boot_min);
            println!(
                "VERTICES,{},{},{},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6}",
                c.name, i, count, min.x, min.y, min.z, max.x, max.y, max.z
            );
        }
    }
    Ok(())
}
#[cfg(not(feature = "animated-gltf"))]
fn main() {
    eprintln!("Requiere --features animated-gltf");
}
