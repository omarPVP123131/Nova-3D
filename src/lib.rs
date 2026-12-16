#![deny(unsafe_code)]
#![allow(clippy::needless_range_loop)]
#![allow(clippy::only_used_in_recursion)]

//! # Nova 3D
//!
//! A from-scratch **software** (CPU) 3D rendering engine written in Rust.
//!
//! The whole graphics pipeline runs on the CPU — no GPU, no OpenGL, no Vulkan.
//! Nova implements its own math library, mesh container, OBJ importer,
//! near/far plane clipping, perspective-correct rasterization with a Z-buffer,
//! texture sampling, and per-fragment Phong / Blinn-Phong lighting — parallelized
//! across cores with `rayon`.
//!
//! Typical usage:
//!
//! ```no_run
//! use nova3d::*;
//!
//! let camera = Camera::new(
//!     math::Vec3::new(0.0, 2.0, 5.0),
//!     math::Vec3::ZERO,
//!     60.0_f32.to_radians(),
//!     4.0 / 3.0,
//! );
//! let mut scene = Scene::new();
//! // ... add objects and lights ...
//! let renderer = Renderer::new(800, 600);
//! let frame = renderer.render(&scene, &camera);
//! frame.save_png("render.png").unwrap();
//! ```

// --- Crates extraídos (etapa 2): reexportados con la misma forma pública. ---
// nova3d-core: tipos de escena nucleares (color, mallas, texturas, material).
pub use nova3d_core::{color, material, mesh, texture};
// nova3d-assets: carga de assets (GLTF/GLB, OBJ, atlas, vfs, IK de poses).
pub use nova3d_assets::{animation_pose, atlas, gltf, ik, joints, obj, vfs};
#[cfg(feature = "animated-gltf")]
pub use nova3d_assets::animated_gltf;

// --- Crates extraídos (etapa 4): reexportados con la misma forma pública. ---
pub use nova3d_core::primitives;
pub use nova3d_scene::{camera, light, scene};
pub use nova3d_render::{
    anisotropic, backend, budget, clip, color_space, culling, debug_lines,
    fog, framebuffer, hdr, instancing, light_shadows, lod, picking,
    pipeline_extras, pool, postprocess, quality, r2t, rasterizer,
    render_extras, renderer, retro_style, shadow, shader, sorting,
};

pub mod actions;
pub mod ai;
pub mod arena;
pub mod asset_extras;
pub mod asset_validation;
pub mod assets;
// Audio vive en su propio crate; se reexporta con la misma forma pública.
pub use nova3d_audio::audio;
#[cfg(feature = "audio")]
pub use nova3d_audio::audio_out;
pub use nova3d_audio::audio_wav;
pub mod blend;
pub mod character;
pub mod config;
pub use nova3d_math::curves;
pub mod cvars;
pub mod dedup;
// --- Crates extraídos (etapa 3): reexportados con la misma forma pública. ---
pub use nova3d_ecs::{dep_graph, dirty_transform, ecs, events, plugins, scheduler};
// Backend GPU en su propio crate (etapa 5); mismo espacio de nombres.
#[cfg(feature = "gpu")]
pub use nova3d_gpu as gpu_backend;

pub mod diagnostics;
pub use nova3d_math::dual_quat;
pub use nova3d_math::easing;
pub mod editor;
pub mod errors;
pub mod final_systems;
pub mod flat_controller;
pub mod framegraph;
pub mod fx_script;
pub mod game;
pub mod gameplay;
pub use nova3d_math::geom;
pub mod gizmo;
pub mod hardening;
pub mod hierarchy;
pub mod i18n;
pub mod logging;
pub mod macros;
pub use nova3d_math as math;
pub mod menu_nav;
pub mod mesh_binary;
pub mod more_systems;
pub mod multi_camera;
pub mod noise;
pub mod normal_map;
pub mod particles;
pub mod pathfinding;
pub mod perf_ci;
pub mod physics;
pub mod prefab;
pub mod procgen;
pub mod town;
pub mod procedural;
pub mod scaffold;
pub mod scene_extras;
pub mod scene_fsm;
pub mod scripting;
pub mod serialize;
pub mod showcase;
pub mod skeletal;
pub mod spatial;
pub mod static_batching;
pub mod strategy;
pub mod subscene;
pub mod text;
pub mod ui;
pub mod undo;
pub mod world_render;

pub use ai::{
    action, arrive, flee, seek, Action, BehaviorNode, BehaviorTree, BtStatus, Invert, Selector,
    Sequence,
};
pub use backend::{Backend, RenderMode};
pub use camera::Camera;
pub use color::Color;
pub use config::Config;
pub use culling::{is_outside_frustum, mesh_world_aabb};
pub use debug_lines::{render as render_debug_lines, DebugLines};
pub use diagnostics::{analyze, ascii_art, time, world_summary, FrameReport, Profile};
pub use ecs::{App, Bundle, Component, Entity, Schedule, System, World};
pub use events::Events;
pub use framebuffer::{Framebuffer, Pixel};
pub use framegraph::FrameGraph;
pub use gameplay::{
    forward_dir, fps_camera_system, fps_move_system, right_dir, time_step_system, ActiveCamera,
    CameraSettings, FpsController, Input, Time,
};
pub use light::Light;
pub use material::{Material, ShadeMode};
pub use mesh::{Mesh, Vertex};
pub use particles::{emit, particle_system, Particle};
pub use pathfinding::{astar, grid_to_ascii, path_follow_system, to_world, Grid, PathFollower};
pub use physics::{
    character_move_system, physics_collide, physics_integrate, BoxCollider, CharacterController,
    KinematicBody, Physics, Velocity3D,
};
pub use pool::Pool;
pub use renderer::{Renderer, SoftwareBackend};
pub use scene::{Object, Scene, Transform};
pub use serialize::{deserialize, load_into_world, serialize_world, Name};
pub use strategy::{
    clear_selection, command_move, select_in_box, selected_ids, selection_count, Navigation,
    Selectable, Selected,
};
pub use texture::{FilterMode, Texture};
pub use world_render::{render_world, scene_from_world, SceneObject};

// ===========================================================================
// Unit + property tests (public API). Inline module tests in math/ecs remain.
// ===========================================================================
#[cfg(test)]
mod unit_tests {
    use super::*;
    use nova3d_render::clip::{clip_triangle, ClipVertex};
    use nova3d_math::{Mat4, Quat, Vec2, Vec3, Vec4};
    use nova3d_render::rasterizer::project;
    use nova3d_render::shader::shade_lighting;
    use nova3d_core::texture::{FilterMode, Texture};
    use crate::{obj, primitives};
    use proptest::prelude::*;

    fn fin() -> impl Strategy<Value = f32> {
        (-1000i32..1000i32).prop_map(|i| i as f32 * 0.01)
    }
    fn fin_pos() -> impl Strategy<Value = f32> {
        (1i32..500i32).prop_map(|i| i as f32 * 0.01)
    }

    fn approx(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-3
    }

    // ---- color ----
    #[test]
    fn color_ops() {
        let a = Color::rgb(0.2, 0.4, 0.6);
        let b = Color::rgb(0.1, 0.1, 0.1);
        let sum = a + b;
        assert!(approx(sum.r, 0.3) && approx(sum.g, 0.5));
        let mod_ = a * b;
        assert!(approx(mod_.r, 0.02));
        let scaled = a * 2.0;
        assert!(approx(scaled.b, 1.2));
        assert!(approx(a.clamp().r, 0.2));
    }

    #[test]
    fn color_bytes_roundtrip() {
        let c = Color::rgb(0.5, 0.25, 0.0);
        assert_eq!(c.to_rgba_bytes(), [128, 64, 0, 255]);
    }

    // ---- texture ----
    #[test]
    fn checker_and_sampling() {
        let tex = Texture::checker(8, 2, Color::BLACK, Color::WHITE);
        let _c = tex.sample(1.0, 0.0, FilterMode::Nearest); // repeat wrap smoke
        let _mid = tex.sample(0.0, 0.0, FilterMode::Bilinear);
        assert_eq!(tex.pixels().len(), 64);
    }

    #[test]
    fn texture_repeat_wrap() {
        let tex = Texture::solid(Color::RED, 4, 4);
        let a = tex.sample(0.25, 0.25, FilterMode::Nearest);
        let b = tex.sample(1.25, 0.25, FilterMode::Nearest); // wraps by +1
        assert!(approx(a.r, b.r));
    }

    // ---- mesh ----
    #[test]
    fn mesh_normals_and_triangles() {
        let mut mesh = primitives::cube(2.0);
        assert_eq!(mesh.triangle_count(), 12);
        mesh.compute_normals();
        for v in &mesh.vertices {
            assert!(approx(v.normal.length(), 1.0));
        }
    }

    // ---- obj ----
    #[test]
    fn obj_parse_quad_and_normals() {
        let src = "v -1 -1 0\nv 1 -1 0\nv 1 1 0\nv -1 1 0\nf 1 2 3 4\n";
        let mesh = obj::parse(src).unwrap();
        assert_eq!(mesh.triangle_count(), 2);
        assert_eq!(mesh.vertices.len(), 4);
        for v in &mesh.vertices {
            assert!(approx(v.normal.length(), 1.0));
        }
    }

    #[test]
    fn obj_negative_indices() {
        let src = "v 0 0 0\nv 1 0 0\nv 0 1 0\nf -3 -2 -1\n";
        let mesh = obj::parse(src).unwrap();
        assert_eq!(mesh.triangle_count(), 1);
    }

    // ---- clip ----
    fn cv(x: f32, y: f32, z: f32, w: f32) -> ClipVertex {
        ClipVertex {
            clip: Vec4::new(x, y, z, w),
            world_pos: Vec3::ZERO,
            normal: Vec3::UP,
            uv: Vec2::ZERO,
            color: Color::WHITE,
        }
    }

    #[test]
    fn clip_fully_inside_unchanged() {
        let p = clip_triangle(
            cv(0.0, 0.0, 0.0, 1.0),
            cv(1.0, 0.0, 0.0, 1.0),
            cv(0.0, 1.0, 0.0, 1.0),
        );
        assert_eq!(p.len(), 3);
    }

    #[test]
    fn clip_fully_behind_near_is_empty() {
        let p = clip_triangle(
            cv(0.0, 0.0, -2.0, 1.0),
            cv(1.0, 0.0, -2.0, 1.0),
            cv(0.0, 1.0, -2.0, 1.0),
        );
        assert_eq!(p.len(), 0);
    }

    #[test]
    fn clip_output_stays_inside_frustum() {
        let p = clip_triangle(
            cv(0.0, 0.0, -2.0, 1.0),
            cv(0.0, 0.0, 1.0, 1.0),
            cv(1.0, 0.0, 1.0, 1.0),
        );
        assert!(p.len() >= 3);
        for v in &p {
            assert!(v.clip.w + v.clip.z >= -1e-3, "near violation");
            assert!(v.clip.w - v.clip.z >= -1e-3, "far violation");
            assert!(v.clip.w + v.clip.x >= -1e-3, "left violation");
            assert!(v.clip.w - v.clip.x >= -1e-3, "right violation");
        }
    }

    // ---- rasterizer projection ----
    #[test]
    fn project_center_and_depth() {
        let pv = project(&cv(0.0, 0.0, 0.0, 1.0), 100.0, 100.0);
        assert!(approx(pv.sx, 50.0));
        assert!(approx(pv.sy, 50.0));
        assert!(approx(pv.depth, 0.5));
    }

    // ---- shader ----
    #[test]
    fn lighting_front_vs_back_face() {
        let mat = Material::matte(Color::WHITE);
        let lights = vec![
            Light::ambient(Color::WHITE, 0.2),
            Light::directional(Vec3::new(0.0, -1.0, 0.0), Color::WHITE, 1.0),
        ];
        let front = shade_lighting(Vec3::UP, Vec3::ZERO, Vec3::UP, &mat, Color::WHITE, &lights);
        let back = shade_lighting(-Vec3::UP, Vec3::ZERO, Vec3::UP, &mat, Color::WHITE, &lights);
        assert!(front.luminance() > back.luminance());
        assert!(approx(back.luminance(), 0.2));
    }

    #[test]
    fn point_light_attenuates_with_distance() {
        let mat = Material::matte(Color::WHITE);
        // Surface at the origin, facing up; light placed above at two heights.
        let near_lights = vec![Light::point(
            Vec3::new(0.0, 0.1, 0.0),
            Color::WHITE,
            1.0,
            1.0,
        )];
        let far_lights = vec![Light::point(
            Vec3::new(0.0, 2.0, 0.0),
            Color::WHITE,
            1.0,
            1.0,
        )];
        let near = shade_lighting(
            Vec3::UP,
            Vec3::ZERO,
            Vec3::UP,
            &mat,
            Color::WHITE,
            &near_lights,
        );
        let far = shade_lighting(
            Vec3::UP,
            Vec3::ZERO,
            Vec3::UP,
            &mat,
            Color::WHITE,
            &far_lights,
        );
        assert!(
            near.luminance() > far.luminance(),
            "near ({:.3}) must out-bright far ({:.3})",
            near.luminance(),
            far.luminance()
        );
    }

    // ---- primitives ----
    #[test]
    fn primitive_counts() {
        assert_eq!(primitives::cube(1.0).triangle_count(), 12);
        assert_eq!(primitives::sphere(1.0, 16, 8).triangle_count(), 16 * 8 * 2);
        assert_eq!(primitives::plane(2.0, 2.0, 1, 1).triangle_count(), 2);
        assert!(primitives::torus(1.0, 0.3, 24, 12).triangle_count() > 0);
    }

    // ---- ecs extras ----
    #[test]
    fn ecs_swap_remove_keeps_integrity() {
        let mut w = World::new();
        #[derive(PartialEq, Copy, Clone, Debug)]
        struct P(u32);
        let e0 = w.spawn_one(P(0));
        let e1 = w.spawn_one(P(1));
        let e2 = w.spawn_one(P(2));
        w.remove::<P>(e1);
        assert_eq!(w.get::<P>(e0), Some(&P(0)));
        assert_eq!(w.get::<P>(e1), None);
        assert_eq!(w.get::<P>(e2), Some(&P(2)));
        assert_eq!(w.query::<P>().count(), 2);
    }

    #[test]
    fn ecs_resource_lifecycle() {
        let mut w = World::new();
        #[derive(PartialEq, Copy, Clone, Debug)]
        struct Conf {
            x: i32,
        }
        w.insert_resource(Conf { x: 5 });
        assert_eq!(w.resource::<Conf>().unwrap().x, 5);
        w.resource_mut::<Conf>().unwrap().x = 9;
        let removed = w.remove_resource::<Conf>();
        assert_eq!(removed, Some(Conf { x: 9 }));
        assert!(w.resource::<Conf>().is_none());
    }

    // ---- property tests ----
    proptest! {
        #[test]
        fn mat4_inverse_roundtrip(
            tx in fin(), ty in fin(), tz in fin(),
            rx in fin(), ry in fin(), rz in fin(),
            sx in fin_pos(), sy in fin_pos(), sz in fin_pos(),
        ) {
            let t = Mat4::translation(Vec3::new(tx, ty, tz));
            let r = Mat4::rotation_x(rx).mul_mat(&Mat4::rotation_y(ry)).mul_mat(&Mat4::rotation_z(rz));
            let s = Mat4::scaling_vec(Vec3::new(sx, sy, sz));
            let m = t.mul_mat(&r).mul_mat(&s);
            let inv = m.invert().expect("non-singular TRS must invert");
            let id1 = m.mul_mat(&inv);
            let id2 = inv.mul_mat(&m);
            for i in 0..16 {
                prop_assert!((id1.m[i] - Mat4::identity().m[i]).abs() < 1e-2, "M*inv != I");
                prop_assert!((id2.m[i] - Mat4::identity().m[i]).abs() < 1e-2, "inv*M != I");
            }
        }
    }

    proptest! {
        #[test]
        fn vec3_normalize_is_unit(x in fin(), y in fin(), z in fin()) {
            let v = Vec3::new(x, y, z);
            if v.length_sq() > 1e-9 {
                let n = v.normalize();
                prop_assert!((n.length() - 1.0).abs() < 1e-4);
            }
        }
    }

    proptest! {
        #[test]
        fn quat_matrix_is_orthonormal(angle in fin(), ax in fin(), ay in fin(), az in fin()) {
            let axis = Vec3::new(ax, ay, az);
            prop_assume!(axis.length_sq() >= 1e-9);
            let q = Quat::from_axis_angle(axis, angle).normalize();
            let m = q.to_mat4();
            let c0 = Vec3::new(m.m[0], m.m[4], m.m[8]);
            let c1 = Vec3::new(m.m[1], m.m[5], m.m[9]);
            let c2 = Vec3::new(m.m[2], m.m[6], m.m[10]);
            prop_assert!((c0.length() - 1.0).abs() < 1e-3);
            prop_assert!((c1.length() - 1.0).abs() < 1e-3);
            prop_assert!(c0.dot(c1).abs() < 1e-3);
            prop_assert!(c0.dot(c2).abs() < 1e-3);
        }
    }
}
