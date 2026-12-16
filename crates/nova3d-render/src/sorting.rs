//! Render-queue sorting (roadmap M2-35 / M6-85): group objects by material so
//! the renderer batches similar state together.

use nova3d_scene::scene::Object;

/// Stable sort of objects by a material key (texture presence, then shininess).
pub fn sort_for_render(objects: &mut [Object]) {
    objects.sort_by(|a, b| {
        let ka = material_key(&a.material);
        let kb = material_key(&b.material);
        ka.cmp(&kb)
    });
}

fn material_key(m: &nova3d_core::material::Material) -> (u8, i32) {
    let has_tex = m.diffuse_texture.is_some() as u8;
    // Quantize shininess into buckets to group similar materials.
    let shin_bucket = (m.shininess * 0.1) as i32;
    (has_tex, shin_bucket)
}

#[cfg(test)]
mod tests {
    use super::*;
    use nova3d_core::material::Material;

    #[test]
    fn sorts_by_material_key() {
        let mut objs = vec![
            Object::new(
                nova3d_core::primitives::cube(1.0),
                Material::shiny(crate::Color::RED, 64.0),
            ),
            Object::new(
                nova3d_core::primitives::cube(1.0),
                Material::matte(crate::Color::BLUE),
            ),
            Object::new(
                nova3d_core::primitives::cube(1.0),
                Material::shiny(crate::Color::GREEN, 64.0),
            ),
        ];
        sort_for_render(&mut objs);
        // Matte (shininess 0) sorts before shiny — check the first object is matte.
        assert_eq!(objs[0].material.shininess, 0.0);
    }
}
