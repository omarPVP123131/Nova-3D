//! **Demo del motor Nova 3D** — capa de juego de ejemplo (no es el
//! producto): gameplay, ia, física de prototipo, editor, ui, town y el
//! binario de la demo. Este crate NO es parte del motor; vive fuera del
//! `default-members` del workspace, así que `cargo build` y
//! `cargo test` compilando en la raíz construyen únicamente el motor.

pub mod actions;
pub mod ai;
pub mod blend;
pub mod character;
pub mod config;
pub mod cvars;
pub mod editor;
pub mod final_systems;
pub mod flat_controller;
pub mod fx_script;
pub mod game;
pub mod gameplay;
pub mod i18n;
pub mod menu_nav;
pub mod more_systems;
pub mod particles;
pub mod pathfinding;
pub mod physics;
pub mod prefab;
pub mod procgen;
pub mod scaffold;
pub mod scene_fsm;
pub mod scripting;
pub mod spatial;
pub mod strategy;
pub mod text;
pub mod town;
pub mod ui;
pub mod undo;

// Superficie plana que el binario y los tests de la demo consumían del
// crate raíz en el monolito (espejo de sus pub use de la capa de juego).
pub use ai::{
    action, arrive, flee, seek, Action, BehaviorNode, BehaviorTree, BtStatus, Invert, Selector,
    Sequence,
};
pub use config::Config;
pub use gameplay::{
    forward_dir, fps_camera_system, fps_move_system, right_dir, time_step_system, ActiveCamera,
    CameraSettings, FpsController, Input, Time,
};
pub use nova3d::plugins;
pub use nova3d::{
    App, Bundle, Camera, Color, Component, Entity, Object, Scene, Schedule, System, Transform,
    World,
};
pub use particles::{emit, particle_system, Particle};
pub use pathfinding::{astar, grid_to_ascii, path_follow_system, to_world, Grid, PathFollower};
pub use physics::{
    character_move_system, physics_collide, physics_integrate, BoxCollider, CharacterController,
    KinematicBody, Physics, Velocity3D,
};
pub use strategy::{
    clear_selection, command_move, select_in_box, selected_ids, selection_count, Navigation,
    Selectable, Selected,
};
