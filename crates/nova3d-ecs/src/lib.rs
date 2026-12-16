//! ECS de Nova 3D: mundo, entidades, consultas, almacenamiento,
//! sistemas, bundles, jerarquía, grafo de dependencias, planificador,
//! eventos, transformaciones sucias y plugins.

pub mod dep_graph;
pub mod dirty_transform;
pub mod ecs;
pub mod events;
pub mod plugins;
pub mod scheduler;
