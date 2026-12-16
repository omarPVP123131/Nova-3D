//! Personaje procedural (fase "motor listo para el juego").
//!
//! [`ProceduralCharacter`] es un maniquí humanoide generado por código —
//! sin assets: pelvis, torso, cabeza (con ojos), brazos y piernas de dos
//! segmentos, cada uno un cubo escalado orientado por su articulación.
//! El ciclo de caminar es 100% matemático (senos): cadera y hombros en
//! contrafase, rodillas que flexionan solo en la fase de recuperación,
//! balanceo vertical y respiración al estar quieto.
//!
//! Integración: `spawn` añade las partes a la `Scene` y `animate` escribe
//! sus transform cada frame (el backend GPU reconstruye los buffers por
//! frame, así que el personaje se mueve en tiempo real sin código extra).
//!
//! Estética: maniquí pálido de ojos oscuros — pensado para horror.

use nova3d_core::color::Color;
use nova3d_core::material::Material;
use nova3d_core::primitives;
use nova3d_math::{Quat, Vec3};
use nova3d_scene::scene::{Object, Scene, Transform};

/// Configuración del personaje.
#[derive(Clone, Copy, Debug)]
pub struct CharacterConfig {
    /// Altura total en unidades de mundo (1.8 = humano).
    pub height: f32,
    /// Grosor relativo (1.0 = normal; 1.4 = pesado/monstruoso).
    pub build: f32,
    /// Color de "piel".
    pub skin: Color,
    /// Frecuencia de pasos (ciclos por segundo al caminar a full).
    pub step_freq: f32,
}

impl Default for CharacterConfig {
    fn default() -> Self {
        Self {
            height: 1.8,
            build: 1.0,
            skin: Color::rgb(0.85, 0.82, 0.78),
            step_freq: 1.9,
        }
    }
}

impl CharacterConfig {
    /// Maniquí de terror clásico.
    pub fn mannequin() -> Self {
        Self {
            skin: Color::rgb(0.88, 0.84, 0.80),
            ..Default::default()
        }
    }
}

/// Índices de las partes dentro de `scene.objects`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    Pelvis,
    Torso,
    Head,
    EyeL,
    EyeR,
    UpperArmL,
    UpperArmR,
    ForearmL,
    ForearmR,
    ThighL,
    ThighR,
    ShinL,
    ShinR,
}

const PARTS: [Part; 13] = [
    Part::Pelvis,
    Part::Torso,
    Part::Head,
    Part::EyeL,
    Part::EyeR,
    Part::UpperArmL,
    Part::UpperArmR,
    Part::ForearmL,
    Part::ForearmR,
    Part::ThighL,
    Part::ThighR,
    Part::ShinL,
    Part::ShinR,
];

/// El personaje procedural.
#[derive(Clone, Debug)]
pub struct ProceduralCharacter {
    pub config: CharacterConfig,
    /// Posición del centro de los pies en el mundo.
    pub position: Vec3,
    /// Orientación (yaw en radianes).
    pub facing: f32,
    /// Índice en `scene.objects` de cada parte.
    slots: [usize; 13],
}

impl ProceduralCharacter {
    /// Añade las partes a la escena y devuelve el personaje.
    pub fn spawn(scene: &mut Scene, config: CharacterConfig) -> Self {
        let material = {
            let mut m = Material::shiny(config.skin, 18.0);
            m.specular = Color::rgb(0.15, 0.15, 0.15);
            m
        };
        let eye_material = Material::matte(Color::rgb(0.02, 0.02, 0.03));

        let mut slots = [0usize; 13];
        for (i, part) in PARTS.iter().enumerate() {
            let mat = if matches!(part, Part::EyeL | Part::EyeR) {
                eye_material.clone()
            } else {
                material.clone()
            };
            let base = scene.objects.len();
            scene.add_object(Object::new(primitives::cube(1.0), mat).with_transform(
                &Transform::at(
                    Vec3::new(0.0, -50.0, 0.0), // bajo el mapa hasta el primer animate()
                ),
            ));
            slots[i] = base;
        }

        Self {
            config,
            position: Vec3::new(0.0, 0.0, 0.0),
            facing: 0.0,
            slots,
        }
    }

    /// Reposiciona al personaje.
    pub fn place(&mut self, position: Vec3, facing: f32) {
        self.position = position;
        self.facing = facing;
    }

    /// Índices de las partes (para depuración/tests).
    pub fn part_indices(&self) -> &[usize; 13] {
        &self.slots
    }

    /// Escribe la pose del instante `t` en la escena. `walk` ∈ [0,1] mezcla
    /// reposo ↔ ciclo de caminar (p.ej. velocidad actual / velocidad máxima).
    pub fn animate(&self, scene: &mut Scene, t: f32, walk: f32) {
        let b = self.config.build;

        // Proporciones (fracciones de la altura).
        let thigh_l = 0.26 * self.config.height;
        let shin_l = 0.24 * self.config.height;
        let torso_l = 0.30 * self.config.height;
        let head_l = 0.13 * self.config.height;
        let upper_arm_l = 0.24 * self.config.height;
        let forearm_l = 0.20 * self.config.height;

        let half_w = 0.11 * self.config.height * b; // medio ancho de hombros/cadera
        let thick = 0.055 * self.config.height * b; // grosor de extremidad

        // ---- Ciclo de caminar ----
        let amp = walk.clamp(0.0, 1.0);
        let cycle = t * self.config.step_freq * std::f32::consts::TAU;

        // Cadera: piernas en contrafase; rodilla flexiona en recuperación.
        let thigh_pitch_l = (cycle.sin()) * 0.55 * amp;
        let thigh_pitch_r = (-cycle.sin()) * 0.55 * amp;
        let knee_l = ((cycle - 0.7).sin().max(0.0)) * 0.9 * amp;
        let knee_r = ((cycle + std::f32::consts::PI - 0.7).sin().max(0.0)) * 0.9 * amp;

        // Brazos en contrafase con las piernas del mismo lado, codo leve.
        let arm_pitch_l = (-cycle.sin()) * 0.45 * amp;
        let arm_pitch_r = (cycle.sin()) * 0.45 * amp;
        let elbow_bend = 0.25 * amp + 0.08;

        // Balanceo vertical + respiración al reposo.
        let bob = cycle.sin().abs() * 0.025 * self.config.height * amp
            + (t * 1.4).sin() * 0.006 * self.config.height * (1.0 - amp);

        // Alturas de articulaciones.
        let ankle_y = 0.02 * self.config.height;
        let hip_y = ankle_y + thigh_l + shin_l + bob;
        let shoulder_y = hip_y + torso_l;
        let head_center_y = shoulder_y + head_l * 0.75;

        let yaw = Quat::from_axis_angle(Vec3::UP, self.facing);
        let world = |local: Vec3| -> Vec3 { self.position + yaw.to_mat4().transform_point(local) };

        // Coloca un "hueso" cubo entre dos puntos.
        let bone = |scene: &mut Scene, slot: usize, from: Vec3, to: Vec3, width: f32| {
            let delta = to - from;
            let len = delta.length().max(1e-4);
            let dir = delta * (1.0 / len);
            // Rotación que lleva +Y al eje del hueso.
            let up = Vec3::UP;
            let axis = up.cross(dir);
            let rot = if axis.length_sq() < 1e-6 {
                if dir.y >= 0.0 {
                    Quat::default()
                } else {
                    Quat::from_axis_angle(Vec3::FORWARD, std::f32::consts::PI)
                }
            } else {
                Quat::from_axis_angle(axis.normalize(), up.dot(dir).clamp(-1.0, 1.0).acos())
            };
            scene.objects[slot].transform = Transform::at(from + delta * 0.5)
                .with_rotation(rot)
                .with_scale(Vec3::new(width, len, width))
                .to_matrix();
        };

        // ---- Piernas (pivotes en caderas) ----
        for &(side_sign, thigh_pitch, knee, thigh_slot, shin_slot) in &[
            (
                -1.0f32,
                thigh_pitch_l,
                knee_l,
                self.slots[9],
                self.slots[11],
            ),
            (1.0, thigh_pitch_r, knee_r, self.slots[10], self.slots[12]),
        ] {
            let hip = world(Vec3::new(side_sign * half_w * 0.62, hip_y, 0.0));
            let q_thigh = yaw.mul(Quat::from_axis_angle(Vec3::RIGHT, -thigh_pitch));
            let knee_pos = hip
                + q_thigh
                    .to_mat4()
                    .transform_point(Vec3::new(0.0, -thigh_l, 0.0));
            let q_shin = yaw.mul(Quat::from_axis_angle(Vec3::RIGHT, -(thigh_pitch + knee)));
            let ankle = knee_pos
                + q_shin
                    .to_mat4()
                    .transform_point(Vec3::new(0.0, -shin_l, 0.0));
            bone(scene, thigh_slot, hip, knee_pos, thick);
            bone(scene, shin_slot, knee_pos, ankle, thick * 0.8);
        }

        // ---- Brazos (pivotes en hombros) ----
        for &(side_sign, arm_pitch, upper_slot, fore_slot) in &[
            (-1.0f32, arm_pitch_l, self.slots[5], self.slots[7]),
            (1.0, arm_pitch_r, self.slots[6], self.slots[8]),
        ] {
            let shoulder = world(Vec3::new(
                side_sign * (half_w + thick * 0.6),
                shoulder_y - 0.02 * self.config.height,
                0.0,
            ));
            let q_upper = yaw.mul(Quat::from_axis_angle(Vec3::RIGHT, arm_pitch));
            let elbow_pos = shoulder
                + q_upper
                    .to_mat4()
                    .transform_point(Vec3::new(0.0, -upper_arm_l, 0.0));
            let q_fore = yaw.mul(Quat::from_axis_angle(Vec3::RIGHT, arm_pitch + elbow_bend));
            let wrist = elbow_pos
                + q_fore
                    .to_mat4()
                    .transform_point(Vec3::new(0.0, -forearm_l, 0.0));
            bone(scene, upper_slot, shoulder, elbow_pos, thick * 0.85);
            bone(scene, fore_slot, elbow_pos, wrist, thick * 0.7);
        }

        // ---- Núcleo: pelvis, torso, cabeza, ojos ----
        let pelvis_c = world(Vec3::new(0.0, hip_y - 0.02 * self.config.height, 0.0));
        let torso_top = world(Vec3::new(0.0, shoulder_y, 0.0));
        // Pelvis: bloque corto bajo el torso.
        bone(
            scene,
            self.slots[0],
            pelvis_c,
            pelvis_c + Vec3::new(0.0, 0.09 * self.config.height, 0.0),
            half_w * 1.15,
        );
        // Torso: de pelvis a hombros (más ancho arriba implícito por escala).
        bone(scene, self.slots[1], pelvis_c, torso_top, half_w * 1.35);

        // Cabeza: cubo con leve giro al caminar.
        let head_yaw = (cycle * 0.5).sin() * 0.08 * amp;
        let head_rot = yaw.mul(Quat::from_axis_angle(Vec3::UP, head_yaw));
        scene.objects[self.slots[2]].transform =
            Transform::at(world(Vec3::new(0.0, head_center_y, 0.0)))
                .with_rotation(head_rot)
                .with_scale(Vec3::new(head_l * 0.78, head_l, head_l * 0.80))
                .to_matrix();

        // Ojos: dos cubitos oscuros al frente de la cabeza.
        let eye_fw = head_l * 0.38;
        for &(slot, side) in &[(self.slots[3], -0.5f32), (self.slots[4], 0.5f32)] {
            let local = Vec3::new(side * head_l * 0.18, head_center_y + head_l * 0.05, eye_fw);
            let eye_pos = self.position + head_rot.to_mat4().transform_point(local);
            scene.objects[slot].transform = Transform::at(eye_pos)
                .with_rotation(head_rot)
                .with_scale(Vec3::new(head_l * 0.10, head_l * 0.12, head_l * 0.04))
                .to_matrix();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scene_with_char() -> (Scene, ProceduralCharacter) {
        let mut s = Scene::new();
        let c = ProceduralCharacter::spawn(&mut s, CharacterConfig::mannequin());
        (s, c)
    }

    /// Posición (traslación) de la matriz de un objeto. En el motor las
    /// matrices son row-major con M·v → la traslación vive en la columna 4
    /// (índices 3, 7, 11), NO en la fila w (12-14) que es de la perspectiva.
    fn pos(o: &nova3d_scene::scene::Object) -> Vec3 {
        Vec3::new(o.transform.m[3], o.transform.m[7], o.transform.m[11])
    }

    #[test]
    fn spawn_añade_13_partes() {
        let (s, _) = scene_with_char();
        assert_eq!(s.objects.len(), 13);
    }

    #[test]
    fn animate_levanta_las_partes_del_suelo() {
        let (mut s, c) = scene_with_char();
        c.animate(&mut s, 0.0, 0.0);
        // La cabeza debe quedar arriba (≈ altura total).
        let head_y = pos(&s.objects[c.part_indices()[2]]).y;
        assert!(head_y > 1.5 && head_y < 2.0, "cabeza en y={head_y}");
        // Ninguna parte sigue en el "sótano" y=-50.
        for i in c.part_indices() {
            assert!(pos(&s.objects[*i]).y > -1.0, "parte {i} sin animar");
        }
    }

    #[test]
    fn ciclo_de_caminar_mueve_las_piernas() {
        let (mut s, c) = scene_with_char();
        c.animate(&mut s, 0.0, 1.0);
        let a = pos(&s.objects[c.part_indices()[9]]);
        c.animate(&mut s, 0.25 / c.config.step_freq, 1.0); // media fase ≈ contrafase
        let b = pos(&s.objects[c.part_indices()[9]]);
        assert!(
            (a.z - b.z).abs() > 0.02 || (a.x - b.x).abs() > 0.02,
            "la pierna no se mueve"
        );
    }

    #[test]
    fn determinista() {
        let (mut s1, c1) = scene_with_char();
        let (mut s2, c2) = scene_with_char();
        c1.animate(&mut s1, 1.234, 0.7);
        c2.animate(&mut s2, 1.234, 0.7);
        for (o1, o2) in s1.objects.iter().zip(s2.objects.iter()) {
            assert_eq!(pos(o1), pos(o2));
        }
    }

    #[test]
    fn place_reposiciona() {
        let (mut s, mut c) = scene_with_char();
        c.place(Vec3::new(10.0, 0.0, 5.0), 1.2);
        c.animate(&mut s, 0.0, 0.0);
        let pelvis = pos(&s.objects[c.part_indices()[0]]);
        assert!(pelvis.x > 9.0 && pelvis.z > 4.0, "pelvis en {pelvis:?}");
    }
}
