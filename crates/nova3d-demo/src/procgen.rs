//! Generación procedural de mapas (fase "motor listo para el juego").
//!
//! `dungeon()` construye una mazmorra determinista por semilla: partición BSP
//! → habitaciones → pasillos que conectan centros vecinos. El resultado es
//! triple y todos los sistemas del motor lo consumen:
//!
//! - [`Dungeon::grid`] — un `pathfinding::Grid` con celdas bloqueadas
//!   (muros) y libres → **A\* y IA funcionan de inmediato**
//! - [`Dungeon::rooms`] — rects de habitaciones (spawns, loot, enemigos)
//! - [`dungeon_scene()`] — una `Scene` con muros fusionados por *greedy
//!   meshing* (pocos objetos → pocos draw calls), suelo y techo
//!
//! Determinismo total: la misma semilla produce exactamente el mismo mapa
//! (verificado por test de hash).

use crate::pathfinding::Grid;
use nova3d_core::color::Color;
use nova3d_core::material::Material;
use nova3d_core::primitives;
use nova3d_math::Vec3;
use nova3d_scene::scene::{Object, Scene, Transform};

/// Rectángulo en coordenadas de celda (inclusivo).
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
    pub fn center(&self) -> (i32, i32) {
        (self.x + self.w / 2, self.y + self.h / 2)
    }
    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
}

/// Configuración de la mazmorra.
#[derive(Clone, Copy, Debug)]
pub struct DungeonConfig {
    /// Semilla: la misma semilla = el mismo mapa, siempre.
    pub seed: u32,
    /// Lado del mapa en celdas (cuadrado).
    pub size: i32,
    /// Profundidad del BSP: 2^n particiones (n=4 → hasta 16 habitaciones).
    pub splits: u32,
    /// Tamaño mínimo de habitación en celdas.
    pub min_room: i32,
    /// Margen entre habitación y su partición (mazmorras menos cuadradas).
    pub margin: i32,
    /// Grosor de muro en celdas (1 = clásico).
    pub wall: i32,
}

impl Default for DungeonConfig {
    fn default() -> Self {
        Self {
            seed: 20260825,
            size: 48,
            splits: 4,
            min_room: 6,
            margin: 1,
            wall: 1,
        }
    }
}

/// Mazmorra generada.
#[derive(Clone, Debug)]
pub struct Dungeon {
    pub config: DungeonConfig,
    pub rooms: Vec<Rect>,
    pub grid: Grid,
}

/// RNG determinista (xorshift32 — pequeño y suficiente para procgen).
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
    /// Entero en [lo, hi] (ambos incluidos).
    fn range(&mut self, lo: i32, hi: i32) -> i32 {
        if hi <= lo {
            return lo;
        }
        lo + (self.next_u32() % (hi - lo + 1) as u32) as i32
    }
    fn coin(&mut self) -> bool {
        self.next_u32() & 1 == 0
    }
}

/// Genera la mazmorra: BSP → habitaciones → pasillos en L entre centros.
pub fn dungeon(config: DungeonConfig) -> Dungeon {
    let mut rng = Rng::new(config.seed);
    let mut leaves: Vec<Rect> = vec![Rect::new(0, 0, config.size, config.size)];

    // Partición BSP: cortar por el eje más largo con desviación aleatoria.
    for _ in 0..config.splits {
        let mut next = Vec::new();
        for leaf in leaves.drain(..) {
            let horizontal = if leaf.w == leaf.h {
                rng.coin()
            } else {
                leaf.w > leaf.h
            };
            let span = if horizontal { leaf.w } else { leaf.h };
            // El corte debe dejar espacio para dos habitaciones mínimas.
            let lo = config.min_room + config.margin;
            if span < lo * 2 {
                next.push(leaf); // muy chico para partir
                continue;
            }
            let cut = rng.range(lo, span - lo);
            if horizontal {
                next.push(Rect::new(leaf.x, leaf.y, cut, leaf.h));
                next.push(Rect::new(leaf.x + cut, leaf.y, leaf.w - cut, leaf.h));
            } else {
                next.push(Rect::new(leaf.x, leaf.y, leaf.w, cut));
                next.push(Rect::new(leaf.x, leaf.y + cut, leaf.w, leaf.h - cut));
            }
        }
        leaves = next;
    }

    // Habitación dentro de cada hoja (con margen aleatorio).
    let mut rooms = Vec::new();
    for leaf in leaves {
        let max_w = (leaf.w - 2 * config.margin).max(config.min_room);
        let max_h = (leaf.h - 2 * config.margin).max(config.min_room);
        let w = rng.range(config.min_room, max_w.min(leaf.w - config.margin));
        let h = rng.range(config.min_room, max_h.min(leaf.h - config.margin));
        let x = leaf.x + config.margin + rng.range(0, (leaf.w - w - config.margin).max(1));
        let y = leaf.y + config.margin + rng.range(0, (leaf.h - h - config.margin).max(1));
        rooms.push(Rect::new(x, y.min(leaf.y + leaf.h - h), w, h));
    }

    // Grid: todo muro, luego tallamos habitaciones y pasillos.
    let mut grid = Grid::new(config.size, config.size);
    for y in 0..config.size {
        for x in 0..config.size {
            grid.set_blocked(x, y, true);
        }
    }
    for r in &rooms {
        for y in r.y..r.y + r.h {
            for x in r.x..r.x + r.w {
                grid.set_blocked(x, y, false);
            }
        }
    }
    // Pasillos en L entre centros de habitaciones consecutivas del BSP
    // (garantiza conectividad total: cada hija conecta con su hermana).
    for pair in rooms.windows(2) {
        let (x0, y0) = pair[0].center();
        let (x1, y1) = pair[1].center();
        carve_h(&mut grid, x0, x1, y0, config.wall);
        carve_v(&mut grid, y0, y1, x1, config.wall);
    }

    Dungeon {
        config,
        rooms,
        grid,
    }
}

fn carve_h(grid: &mut Grid, x0: i32, x1: i32, y: i32, wall: i32) {
    let (a, b) = if x0 <= x1 { (x0, x1) } else { (x1, x0) };
    for x in a..=b {
        for w in 0..wall {
            grid.set_blocked(x, (y + w).max(0).min(grid.height - 1), false);
        }
    }
}

fn carve_v(grid: &mut Grid, y0: i32, y1: i32, x: i32, wall: i32) {
    let (a, b) = if y0 <= y1 { (y0, y1) } else { (y1, y0) };
    for y in a..=b {
        for w in 0..wall {
            grid.set_blocked((x + w).max(0).min(grid.width - 1), y, false);
        }
    }
}

impl Dungeon {
    /// Celda transitable (dentro de límites y no bloqueada).
    pub fn walkable(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < self.grid.width && y < self.grid.height && !self.grid.blocked(x, y)
    }

    /// Centro de la habitación más grande (spawn sugerido del jugador).
    pub fn spawn(&self) -> Vec3 {
        let fallback = Rect::new(0, 0, 1, 1);
        let r = self
            .rooms
            .iter()
            .max_by_key(|r| r.w * r.h)
            .unwrap_or(&fallback);
        let (cx, cy) = r.center();
        cell_to_world(cx, cy, self.config.size)
    }

    /// Vista ASCII del mapa (observabilidad — el estilo de siempre).
    pub fn ascii(&self) -> String {
        let mut s = String::new();
        for y in 0..self.grid.height {
            for x in 0..self.grid.width {
                s.push(if self.grid.blocked(x, y) { '#' } else { '.' });
            }
            s.push('\n');
        }
        s
    }

    /// Verifica conectividad por flood fill (todas las celdas libres
    /// alcanzables desde el centro de la primera habitación).
    pub fn connected(&self) -> bool {
        let Some(first) = self.rooms.first() else {
            return false;
        };
        let (sx, sy) = first.center();
        let mut seen = vec![false; (self.grid.width * self.grid.height) as usize];
        let mut stack = vec![(sx, sy)];
        let idx = |x: i32, y: i32| (y * self.grid.width + x) as usize;
        seen[idx(sx, sy)] = true;
        while let Some((x, y)) = stack.pop() {
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (x + dx, y + dy);
                if self.walkable(nx, ny) && !seen[idx(nx, ny)] {
                    seen[idx(nx, ny)] = true;
                    stack.push((nx, ny));
                }
            }
        }
        (0..self.grid.height)
            .all(|y| (0..self.grid.width).all(|x| self.grid.blocked(x, y) || seen[idx(x, y)]))
    }
}

/// Convierte una celda (x, y) a mundo centrado en el origen.
/// Cada celda mide 1 unidad; el centro del mapa queda en (0, 0, 0).
pub fn cell_to_world(x: i32, y: i32, size: i32) -> Vec3 {
    Vec3::new(
        (x as f32) - size as f32 / 2.0 + 0.5,
        0.0,
        (y as f32) - size as f32 / 2.0 + 0.5,
    )
}

/// Fusiona celdas de muro contiguas en rects (greedy por filas luego columnas)
/// para generar POCOS objetos (pocos draw calls) en vez de un cubo por celda.
pub fn merge_wall_rects(d: &Dungeon) -> Vec<Rect> {
    let size = d.config.size;
    let blocked = |x: i32, y: i32| x >= 0 && y >= 0 && x < size && y < size && d.grid.blocked(x, y);
    let mut used = vec![false; (size * size) as usize];

    // Solo tienen sentido los muros ADYACENTES a espacio libre (el relleno
    // macizo del borde no se modela — se ve igual y ahorra geometría).
    let relevant = |x: i32, y: i32| {
        blocked(x, y)
            && [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dy)| {
                let (nx, ny) = (x + dx, y + dy);
                nx >= 0 && ny >= 0 && nx < size && ny < size && !blocked(nx, ny)
            })
    };

    let mut rects = Vec::new();
    for y in 0..size {
        let mut x = 0;
        while x < size {
            if relevant(x, y) && !used[(y * size + x) as usize] {
                // Extender horizontalmente.
                let mut w = 1;
                while x + w < size && relevant(x + w, y) && !used[(y * size + (x + w)) as usize] {
                    w += 1;
                }
                // Extender verticalmente mientras toda la fila quepa.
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

/// Construye la `Scene` de la mazmorra: suelo, techo y muros fusionados.
/// `wall_height` en unidades de mundo (2.6 = pasillo humano).
pub fn dungeon_scene(d: &Dungeon, wall_height: f32) -> Scene {
    let mut scene = Scene::new();
    scene.background = Color::rgb(0.02, 0.02, 0.03);

    let size = d.config.size;
    let floor_ext = size as f32;

    // Suelo y techo oscuros (con textura checker sutil para leer el espacio).
    let floor_mat = Material::textured(nova3d_core::texture::Texture::checker(
        64,
        8,
        Color::rgb(0.10, 0.10, 0.12),
        Color::rgb(0.16, 0.16, 0.18),
    ));
    scene.add_object(Object::new(
        primitives::plane(floor_ext, floor_ext, 1, 1),
        floor_mat,
    ));
    let ceil_mat = Material::textured(nova3d_core::texture::Texture::checker(
        64,
        8,
        Color::rgb(0.05, 0.05, 0.06),
        Color::rgb(0.08, 0.08, 0.09),
    ));
    scene.add_object(
        Object::new(primitives::plane(floor_ext, floor_ext, 1, 1), ceil_mat)
            .with_transform(&Transform::at(Vec3::new(0.0, wall_height, 0.0))),
    );

    // Muros fusionados.
    let wall_mat = {
        let mut m = Material::shiny(Color::rgb(0.42, 0.40, 0.38), 24.0);
        m.specular = Color::rgb(0.25, 0.25, 0.25);
        m
    };
    for r in merge_wall_rects(d) {
        let (w, h) = (r.w as f32, r.h as f32);
        let pos = Vec3::new(
            r.x as f32 + w / 2.0 - size as f32 / 2.0,
            wall_height / 2.0,
            r.y as f32 + h / 2.0 - size as f32 / 2.0,
        );
        scene.add_object(
            Object::new(primitives::cube(1.0), wall_mat.clone())
                .with_transform(&Transform::at(pos).with_scale(Vec3::new(w, wall_height, h))),
        );
    }

    // Iluminación de mazmorra: ambiente muy tenue + una direccional fría.
    scene.add_light(nova3d_scene::light::Light::ambient(
        Color::rgb(0.10, 0.11, 0.14),
        0.55,
    ));
    scene.add_light(nova3d_scene::light::Light::directional(
        Vec3::new(0.3, -1.0, 0.25),
        Color::rgb(0.55, 0.60, 0.75),
        0.5,
    ));

    scene
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hash_map(d: &Dungeon) -> u64 {
        let mut h: u64 = 1469598103934665603;
        for y in 0..d.grid.height {
            for x in 0..d.grid.width {
                h = (h ^ (d.grid.blocked(x, y) as u64)).wrapping_mul(1099511628211);
            }
        }
        h
    }

    #[test]
    fn misma_semilla_mismo_mapa() {
        let a = dungeon(DungeonConfig {
            seed: 7,
            ..Default::default()
        });
        let b = dungeon(DungeonConfig {
            seed: 7,
            ..Default::default()
        });
        assert_eq!(hash_map(&a), hash_map(&b));
    }

    #[test]
    fn semillas_distintas_mapas_distintos() {
        let a = dungeon(DungeonConfig {
            seed: 7,
            ..Default::default()
        });
        let b = dungeon(DungeonConfig {
            seed: 8,
            ..Default::default()
        });
        assert_ne!(hash_map(&a), hash_map(&b));
    }

    #[test]
    fn totalmente_conectado() {
        for seed in 0..8 {
            let d = dungeon(DungeonConfig {
                seed,
                ..Default::default()
            });
            assert!(d.connected(), "semilla {seed} dejó celdas inalcanzables");
        }
    }

    #[test]
    fn habitaciones_dentro_del_mapa() {
        let d = dungeon(DungeonConfig::default());
        let size = d.config.size;
        for r in &d.rooms {
            assert!(
                r.x >= 0 && r.y >= 0 && r.x + r.w <= size && r.y + r.h <= size,
                "room fuera: {r:?}"
            );
        }
    }

    #[test]
    fn greedy_meshing_reduce_objetos() {
        let d = dungeon(DungeonConfig::default());
        let total: usize = (0..d.config.size)
            .flat_map(|y| (0..d.config.size).map(move |x| (x, y)))
            .filter(|&(x, y)| d.grid.blocked(x, y))
            .count();
        let rects = merge_wall_rects(&d);
        assert!(!rects.is_empty());
        assert!(
            rects.len() < total / 4,
            "greedy meshing ahorra al menos 4x ({} rects vs {} celdas)",
            rects.len(),
            total
        );
    }

    #[test]
    fn astar_encuentra_camino_entre_habitaciones() {
        let d = dungeon(DungeonConfig::default());
        let (x0, y0) = d.rooms.first().unwrap().center();
        let (x1, y1) = d.rooms.last().unwrap().center();
        let path = crate::pathfinding::astar(&d.grid, (x0, y0), (x1, y1));
        assert!(
            path.is_some(),
            "A* debe conectar la primera con la última habitación"
        );
    }
}
