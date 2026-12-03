//! Synthetic screen-space diagnosis; this does not imply GPU tie-order parity.
//! Usage: diagnosticar_coplanar_inclinada OUTPUT_DIR
use nova3d::backend::RenderMode;
use nova3d::color::Color;
use nova3d::framebuffer::Framebuffer;
use nova3d::material::{Material, ShadeMode};
use nova3d::math::{Vec2, Vec3};
use nova3d::rasterizer::{rasterize_band, ProjectedVertex, SetupTri};
use std::path::PathBuf;

fn triangle(points: [(f32, f32); 3], color: Color, offset: f32) -> SetupTri {
    let v = points.map(|(sx, sy)| ProjectedVertex {
        sx,
        sy,
        depth: 0.65 + sx * 0.00031 + sy * 0.00047 + offset,
        inv_w: 1.0,
        world_pos: Vec3::ZERO,
        normal: Vec3::new(0.0, 0.0, 1.0),
        uv: Vec2::new(0.0, 0.0),
        color,
    });
    SetupTri {
        v,
        material: 0,
        flat_normal: Vec3::new(0.0, 0.0, 1.0),
        shade_mode: ShadeMode::Gouraud,
    }
}
fn render(tris: &[SetupTri]) -> Framebuffer {
    let mut frame = Framebuffer::new(320, 240);
    let mat = Material::matte(Color::WHITE);
    rasterize_band(
        &mut frame.pixels,
        0,
        320,
        tris,
        &[&mat],
        &[],
        Vec3::ZERO,
        false,
        RenderMode::Shaded,
        None,
    );
    frame
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let output = PathBuf::from(std::env::args().nth(1).ok_or("OUTPUT_DIR required")?);
    std::fs::create_dir_all(&output)?;
    let red = triangle(
        [(25.3, 10.7), (301.1, 44.6), (41.4, 222.3)],
        Color::RED,
        0.0,
    );
    let blue = triangle(
        [(38.2, 18.1), (308.7, 46.1), (61.8, 219.8)],
        Color::BLUE,
        0.0,
    );
    let near = triangle(
        [(38.2, 18.1), (308.7, 46.1), (61.8, 219.8)],
        Color::BLUE,
        -0.001,
    );
    let a = render(std::slice::from_ref(&red));
    let b = render(std::slice::from_ref(&blue));
    let combined = render(&[red.clone(), blue]);
    let nearer = render(&[red, near]);
    let mut overlap = 0;
    let mut changed = 0;
    let mut near_wins = 0;
    let mut delta = 0f32;
    for (((a, b), c), n) in a
        .pixels
        .iter()
        .zip(&b.pixels)
        .zip(&combined.pixels)
        .zip(&nearer.pixels)
    {
        if a.depth < 1.0 && b.depth < 1.0 {
            overlap += 1;
            if c.color[2] > 200 {
                changed += 1;
            }
            if n.color[2] > 200 {
                near_wins += 1;
            }
            delta = delta.max((a.depth - b.depth).abs());
        }
    }
    assert!(
        overlap > 1000 && near_wins == overlap,
        "near plane must win in every overlapping pixel"
    );
    a.save_png(output.join("plano-rojo.png"))?;
    combined.save_png(output.join("planos-coplanares.png"))?;
    nearer.save_png(output.join("plano-mas-cercano.png"))?;
    let report = format!("overlap={overlap}\nlate_blue_coplanar={changed}\nnear_blue={near_wins}\nmax_depth_discrepancy={delta:.9}\n");
    std::fs::write(output.join("resultados.txt"), &report)?;
    print!("{report}");
    Ok(())
}
