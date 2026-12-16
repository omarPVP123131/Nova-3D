use nova3d::material::ShadeMode;
use nova3d::texture::FilterMode;
use nova3d::{Color, Material, Texture};
#[test]
fn pixel_art_preset_is_independent_and_does_not_change_existing_default() {
    let tex = Texture::checker(8, 4, Color::RED, Color::BLUE);
    let rev = tex.revision();
    let a = Material::pixel_art(tex.clone());
    let b = Material::textured(tex);
    assert_eq!(a.filter, FilterMode::Nearest);
    assert_eq!(a.specular, Color::BLACK);
    assert_eq!(a.shininess, 0.);
    assert_eq!(a.albedo, Color::WHITE);
    assert_eq!(a.shade_mode, ShadeMode::Phong);
    assert_eq!(a.diffuse_texture.unwrap().revision(), rev);
    assert_eq!(b.diffuse_texture.unwrap().revision(), rev);
    assert_eq!(b.filter, FilterMode::Bilinear);
}
