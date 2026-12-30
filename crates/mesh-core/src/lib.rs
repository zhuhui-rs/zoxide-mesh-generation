//! Core mesh data types for zoxide-mesh-generation.
//!
//! This crate contains plain Face-Cell mesh data structures and schema
//! constants only. Topology and geometry validation are owned by the solver,
//! not by mesh generation.

pub mod coords;
pub mod mesh;

pub use coords::NodeCoords;
pub use mesh::{BoundaryPatch, MeshData, MESH_DIMENSION, MESH_FORMAT, MESH_SCHEMA_VERSION};
