//! Generador de pueblos mexicanos (M2 — v3, SIMPLE y CORRECTO).
//!
//! PRINCIPIOS:
//! 1. El grid ES la verdad: celda bloqueada = muro visible, celda libre = piso.
//! 2. CERO tallado de conexiones — las puertas abren directo a la calle.
//! 3. Edificios en filas dentro de cada manzana, no posiciones aleatorias.
//! 4. El espacio entre edificios dentro de la manzana es patio (transitable).

use crate::pathfinding::Grid;
use nova3d_core::color::Color;
use nova3d_core::material::Material;
use nova3d_core::primitives;
use nova3d_math::Vec3;
use nova3d_scene::scene::{Object, Scene, Transform};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { x, y, w, h }
    }
    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildingType {
    Casa,
    Tienda,
    Farmacia,
    Taller,
    Oficina,
    Mercado,
}

impl BuildingType {
    pub fn facade(self) -> Color {
        match self {
            BuildingType::Casa => Color::rgb(0.68, 0.50, 0.35),
            BuildingType::Tienda => Color::rgb(0.55, 0.60, 0.40),
            BuildingType::Farmacia => Color::rgb(0.78, 0.78, 0.74),
            BuildingType::Taller => Color::rgb(0.42, 0.42, 0.45),
            BuildingType::Oficina => Color::rgb(0.60, 0.58, 0.52),
            BuildingType::Mercado => Color::rgb(0.72, 0.55, 0.28),
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            BuildingType::Casa => "casa",
            BuildingType::Tienda => "tienda",
            BuildingType::Farmacia => "farmacia",
            BuildingType::Taller => "taller",
            BuildingType::Oficina => "oficina",
            BuildingType::Mercado => "mercado",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct TownConfig {
    pub seed: u32,
    pub size: i32,
    pub street_width: i32,
    pub block_spacing: i32,
    pub wall_height: f32,
}

impl Default for TownConfig {
    fn default() -> Self {
        Self {
            seed: 20260827,
            size: 64,
            street_width: 4,
            block_spacing: 14,
            wall_height: 3.0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Building {
    pub footprint: Rect,
    pub kind: BuildingType,
    /// Celdas de puerta en el perímetro.
    pub doors: Vec<(i32, i32)>,
}

#[derive(Clone, Debug)]
pub struct Town {
    pub config: TownConfig,
    pub grid: Grid,
    pub buildings: Vec<Building>,
}

struct Rng(u32);
impl Rng {
    fn new(seed: u32) -> Self {
        Self(seed.max(1))
    }
    fn next_u32(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }
    fn range(&mut self, lo: i32, hi: i32) -> i32 {
        if hi <= lo {
            return lo;
        }
        lo + (self.next_u32() % (hi - lo + 1) as u32) as i32
    }
    fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[(self.next_u32() as usize) % items.len()]
    }
}

/// Genera el pueblo: calles en retícula → manzanas → edificios en fila.
pub fn town(config: TownConfig) -> Town {
    let mut rng = Rng::new(config.seed);
    let size = config.size;
    let sw = config.street_width;
    let spacing = config.block_spacing;

    // ─── 1) Posiciones de calles ───
    let mut street_x: Vec<i32> = Vec::new();
    let mut street_y: Vec<i32> = Vec::new();
    let mut p = rng.range(3, 6);
    while p < size - sw - 2 {
        street_x.push(p);
        p += sw + rng.range(spacing - 2, spacing + 3);
    }
    let mut p = rng.range(3, 6);
    while p < size - sw - 2 {
        street_y.push(p);
        p += sw + rng.range(spacing - 2, spacing + 3);
    }

    // ─── 2) Grid: TODO bloqueado → tallar calles ───
    let mut grid = Grid::new(size, size);
    for y in 0..size {
        for x in 0..size {
            grid.set_blocked(x, y, true);
        }
    }
    // Calles verticales
    for &sx in &street_x {
        for dx in 0..sw {
            let x = sx + dx;
            if x < size {
                for y in 0..size {
                    grid.set_blocked(x, y, false);
                }
            }
        }
    }
    // Calles horizontales
    for &sy in &street_y {
        for dy in 0..sw {
            let y = sy + dy;
            if y < size {
                for x in 0..size {
                    grid.set_blocked(x, y, false);
                }
            }
        }
    }

    // ─── 3) Manzanas: filas de edificios pegados a la calle ───
    let mut buildings = Vec::new();

    // Las manzanas van entre el final de una calle y el inicio de la siguiente.
    let mut x_bounds: Vec<i32> = vec![0];
    for &sx in &street_x {
        x_bounds.push(sx + sw); // inicio de manzana
        x_bounds.push(sx); // no — el inicio de la SIGUIENTE manzana
    }
    // Reconstruir: los límites son [0, sx0+sw, sx1, sx1+sw, ..., size]
    let mut x_limits: Vec<i32> = vec![0];
    for &sx in &street_x {
        x_limits.push(sx); // fin de manzana = inicio de calle
        x_limits.push(sx + sw); // fin de calle = inicio de manzana
    }
    x_limits.push(size);

    let mut y_limits: Vec<i32> = vec![0];
    for &sy in &street_y {
        y_limits.push(sy);
        y_limits.push(sy + sw);
    }
    y_limits.push(size);

    // Manzanas: pares consecutivos [fin_calle, inicio_siguiente_calle]
    for xi in (0..x_limits.len() - 1).step_by(2) {
        let bx0 = x_limits[xi]; // inicio manzana
        let bx1 = if xi + 1 < x_limits.len() {
            x_limits[xi + 1]
        } else {
            size
        };
        if bx1 - bx0 < 6 {
            continue;
        }

        for yi in (0..y_limits.len() - 1).step_by(2) {
            let by0 = y_limits[yi];
            let by1 = if yi + 1 < y_limits.len() {
                y_limits[yi + 1]
            } else {
                size
            };
            if by1 - by0 < 6 {
                continue;
            }

            let is_center = xi <= 1 && yi <= 1;
            let bw = bx1 - bx0;
            let bh = by1 - by0;

            // Cada manzana: 1-2 edificios pegados al borde que da a la calle.
            // Filas: edificios alineados horizontalmente.
            let n_buildings = if bw > 12 { 2 } else { 1 };

            for bi in 0..n_buildings {
                // Dividir la manzana horizontalmente.
                let lot_w = bw / n_buildings;
                let lot_x = bx0 + bi * lot_w;
                // Altura del edificio: dejar patio (2+ celdas de margen).
                let bld_h = (bh - 3).max(4).min(bh - 1);
                let bld_y = by0; // pegado al borde norte de la manzana

                if lot_w < 4 || bld_h < 4 {
                    continue;
                }

                let kind = if is_center {
                    *rng.pick(&[
                        BuildingType::Tienda,
                        BuildingType::Farmacia,
                        BuildingType::Oficina,
                        BuildingType::Mercado,
                    ])
                } else {
                    *rng.pick(&[
                        BuildingType::Casa,
                        BuildingType::Casa,
                        BuildingType::Tienda,
                        BuildingType::Taller,
                    ])
                };

                // Margen de 1 celda del borde del lote.
                let fp_x = lot_x + 1;
                let fp_w = lot_w - 2;
                let fp_y = bld_y + 1;
                let fp_h = bld_h - 2;
                if fp_w < 3 || fp_h < 3 {
                    continue;
                }

                // Puerta en el lado NORTE del edificio (hacia la calle norte).
                let door_x = fp_x + fp_w / 2;
                let door_y = fp_y;
                let doors = vec![(door_x, door_y), (door_x + 1, door_y)];

                // Tallar: perímetro = muros, interior = libre, puertas = huecos.
                for y in fp_y..fp_y + fp_h {
                    for x in fp_x..fp_x + fp_w {
                        let is_perimeter =
                            x == fp_x || x == fp_x + fp_w - 1 || y == fp_y || y == fp_y + fp_h - 1;
                        let is_door = doors.contains(&(x, y));
                        grid.set_blocked(x, y, is_perimeter && !is_door);
                    }
                }

                buildings.push(Building {
                    footprint: Rect::new(fp_x, fp_y, fp_w, fp_h),
                    kind,
                    doors,
                });
            }
        }
    }

    Town {
        config,
        grid,
        buildings,
    }
}

impl Town {
    pub fn ascii(&self) -> String {
        let size = self.config.size;
        let mut s = String::new();
        for y in 0..size {
            for x in 0..size {
                s.push(if self.grid.blocked(x, y) { '#' } else { '.' });
            }
            s.push('\n');
        }
        s
    }

    pub fn spawn(&self) -> Vec3 {
        let mid = self.config.size / 2;
        for r in 0..15 {
            for dy in -r..=r {
                for dx in -r..=r {
                    let (x, y) = (mid + dx, mid + dy);
                    if x >= 0
                        && y >= 0
                        && x < self.config.size
                        && y < self.config.size
                        && !self.grid.blocked(x, y)
                    {
                        return cell_to_world(x, y, self.config.size);
                    }
                }
            }
        }
        cell_to_world(mid, mid, self.config.size)
    }

    /// ¿Puede el jugador (con radio) estar en esta posición?
    /// Checa las 4 esquinas del bounding box del jugador.
    pub fn can_stand(&self, x: f32, z: f32, radius: f32) -> bool {
        let size = self.config.size;
        let half = size as f32 / 2.0;
        for dx in [-radius, radius] {
            for dz in [-radius, radius] {
                let cx = (x + dx + half).floor() as i32;
                let cy = (z + dz + half).floor() as i32;
                if cx < 0 || cy < 0 || cx >= size || cy >= size || self.grid.blocked(cx, cy) {
                    return false;
                }
            }
        }
        true
    }
}

pub fn cell_to_world(x: i32, y: i32, size: i32) -> Vec3 {
    Vec3::new(
        (x as f32) - size as f32 / 2.0 + 0.5,
        0.0,
        (y as f32) - size as f32 / 2.0 + 0.5,
    )
}

/// Greedy meshing de celdas bloqueadas → rects (IGUAL que el dungeon).
fn merge_wall_rects(t: &Town) -> Vec<Rect> {
    let size = t.config.size;
    let blocked = |x: i32, y: i32| x >= 0 && y >= 0 && x < size && y < size && t.grid.blocked(x, y);
    let relevant = |x: i32, y: i32| {
        blocked(x, y)
            && [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dy)| {
                let (nx, ny) = (x + dx, y + dy);
                nx >= 0 && ny >= 0 && nx < size && ny < size && !blocked(nx, ny)
            })
    };

    let mut used = vec![false; (size * size) as usize];
    let mut rects = Vec::new();
    for y in 0..size {
        let mut x = 0;
        while x < size {
            if relevant(x, y) && !used[(y * size + x) as usize] {
                let mut w = 1;
                while x + w < size && relevant(x + w, y) && !used[(y * size + (x + w)) as usize] {
                    w += 1;
                }
                let mut h = 1;
                'grow: while y + h < size {
                    for dx in 0..w {
                        if !relevant(x + dx, y + h) || used[((y + h) * size + x + dx) as usize] {
                            break 'grow;
                        }
                    }
                    h += 1;
                }
                for yy in y..y + h {
                    for xx in x..x + w {
                        used[(yy * size + xx) as usize] = true;
                    }
                }
                rects.push(Rect::new(x, y, w, h));
                x += w;
            } else {
                x += 1;
            }
        }
    }
    rects
}

/// Construye la Scene: piso + muros DEL GRID + pisos interiores.
pub fn town_scene(t: &Town) -> Scene {
    let mut scene = Scene::new();
    scene.background = Color::rgb(0.02, 0.02, 0.03);
    let size = t.config.size;
    let wall_h = t.config.wall_height;

    // Piso de calle
    let floor_ext = size as f32;
    let floor_mat = Material::textured(nova3d_core::texture::Texture::checker(
        64,
        16,
        Color::rgb(0.13, 0.13, 0.14),
        Color::rgb(0.17, 0.17, 0.18),
    ));
    scene.add_object(Object::new(
        primitives::plane(floor_ext, floor_ext, 1, 1),
        floor_mat,
    ));

    // Piso interior por edificio
    for b in &t.buildings {
        let fp = b.footprint;
        let w = fp.w as f32;
        let h = fp.h as f32;
        let pos = Vec3::new(
            fp.x as f32 + w / 2.0 - size as f32 / 2.0,
            0.02,
            fp.y as f32 + h / 2.0 - size as f32 / 2.0,
        );
        let floor_color = match b.kind {
            BuildingType::Casa => Color::rgb(0.28, 0.24, 0.18),
            BuildingType::Tienda => Color::rgb(0.24, 0.26, 0.20),
            BuildingType::Farmacia => Color::rgb(0.32, 0.34, 0.32),
            BuildingType::Taller => Color::rgb(0.20, 0.20, 0.23),
            BuildingType::Oficina => Color::rgb(0.30, 0.28, 0.26),
            BuildingType::Mercado => Color::rgb(0.32, 0.26, 0.16),
        };
        scene.add_object(
            Object::new(primitives::plane(w, h, 1, 1), Material::matte(floor_color))
                .with_transform(&Transform::at(pos)),
        );
    }

    // Muros: DEL GRID (colisión = visual, garantizado)
    for wr in &merge_wall_rects(t) {
        let w = wr.w as f32;
        let h = wr.h as f32;
        let pos = Vec3::new(
            wr.x as f32 + w / 2.0 - size as f32 / 2.0,
            wall_h / 2.0,
            wr.y as f32 + h / 2.0 - size as f32 / 2.0,
        );
        let (cx, cy) = (wr.x + wr.w / 2, wr.y + wr.h / 2);
        let facade_color = t
            .buildings
            .iter()
            .find(|b| b.footprint.contains(cx, cy))
            .map(|b| b.kind.facade())
            .unwrap_or(Color::rgb(0.30, 0.28, 0.25));
        scene.add_object(
            Object::new(primitives::cube(1.0), Material::shiny(facade_color, 10.0))
                .with_transform(&Transform::at(pos).with_scale(Vec3::new(w, wall_h, h))),
        );
    }

    // Iluminación nocturna
    scene.add_light(nova3d_scene::light::Light::ambient(
        Color::rgb(0.06, 0.07, 0.09),
        0.35,
    ));
    scene.add_light(nova3d_scene::light::Light::directional(
        Vec3::new(0.35, -1.0, 0.3),
        Color::rgb(0.22, 0.26, 0.38),
        0.35,
    ));

    scene
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hash_grid(t: &Town) -> u64 {
        let mut h: u64 = 1469598103934665603;
        for y in 0..t.config.size {
            for x in 0..t.config.size {
                h = (h ^ (t.grid.blocked(x, y) as u64)).wrapping_mul(1099511628211);
            }
        }
        h
    }

    #[test]
    fn misma_semilla_mismo_pueblo() {
        let a = town(TownConfig {
            seed: 7,
            ..Default::default()
        });
        let b = town(TownConfig {
            seed: 7,
            ..Default::default()
        });
        assert_eq!(hash_grid(&a), hash_grid(&b));
    }

    #[test]
    fn semillas_distintas_pueblos_distintos() {
        let a = town(TownConfig {
            seed: 7,
            ..Default::default()
        });
        let b = town(TownConfig {
            seed: 8,
            ..Default::default()
        });
        assert_ne!(hash_grid(&a), hash_grid(&b));
    }

    #[test]
    fn hay_edificios() {
        let t = town(TownConfig::default());
        assert!(!t.buildings.is_empty(), "debe haber edificios");
    }

    #[test]
    fn toda_puerta_es_transitable() {
        let t = town(TownConfig::default());
        for b in &t.buildings {
            for &(dx, dy) in &b.doors {
                assert!(
                    !t.grid.blocked(dx, dy),
                    "puerta ({dx},{dy}) de {:?} bloqueada",
                    b.kind
                );
            }
        }
    }

    #[test]
    fn el_spawn_es_transitable_con_radio() {
        let t = town(TownConfig::default());
        let s = t.spawn();
        assert!(
            t.can_stand(s.x, s.z, 0.3),
            "spawn ({:?}) no puede pararse con radio 0.3",
            s
        );
    }

    #[test]
    fn can_stand_detecta_muros() {
        let t = town(TownConfig::default());
        // Buscar una celda bloqueada y verificar que can_stand la rechaza.
        let size = t.config.size;
        'outer: for y in 0..size {
            for x in 0..size {
                if t.grid.blocked(x, y) {
                    let wp = cell_to_world(x, y, size);
                    assert!(
                        !t.can_stand(wp.x, wp.z, 0.2),
                        "can_stand aceptó una celda bloqueada ({x},{y})"
                    );
                    break 'outer;
                }
            }
        }
    }
}
