//! Plain Face-Cell mesh data types and schema constants.

use crate::coords::NodeCoords;

/// Magic string written to TOML mesh files.
pub const MESH_FORMAT: &str = "zoxide-mesh";

/// Current TOML mesh schema version.
pub const MESH_SCHEMA_VERSION: u32 = 1;

/// Spatial dimension supported by the mesh schema.
pub const MESH_DIMENSION: u32 = 3;

/// A named boundary patch covering a contiguous range of boundary faces.
#[derive(Debug, Clone, PartialEq)]
pub struct BoundaryPatch {
    pub name: String,
    /// Absolute face index of the first face in this patch.
    pub start_face: u32,
    /// Number of faces in this patch.
    pub n_faces: u32,
}

/// Plain Face-Cell mesh data.
///
/// This type is deliberately a passive data container. Topology and geometry
/// validation are owned by the solver, not by mesh generation.
#[derive(Debug, Clone, PartialEq)]
pub struct MeshData {
    pub nodes: NodeCoords,
    /// CSR offsets for faces; length is `n_faces + 1`.
    pub face_offsets: Vec<u32>,
    /// Flat face node indices (0-based).
    pub face_nodes: Vec<u32>,
    /// Owner cell id for every face.
    pub owner: Vec<u32>,
    /// Neighbour cell id for internal faces only.
    pub neighbour: Vec<u32>,
    /// Boundary patches (name and absolute face range).
    pub boundaries: Vec<BoundaryPatch>,
}
