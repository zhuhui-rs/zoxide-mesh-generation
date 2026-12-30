//! Serde schema for the TOML Face-Cell mesh file.
//!
//! Fields mirror the documented TOML layout. Unknown fields, missing fields,
//! and type mismatches are rejected by serde; topology and geometry semantics
//! are intentionally not validated here.

use mesh_core::{BoundaryPatch, MeshData, NodeCoords};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct MeshTomlDoc {
    pub format: String,
    pub schema_version: u32,
    pub dimension: u32,
    pub nodes: NodesToml,
    pub faces: FacesToml,
    pub owner: OwnerToml,
    pub neighbour: NeighbourToml,
    pub boundaries: Vec<BoundaryToml>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NodesToml {
    pub x: Vec<f64>,
    pub y: Vec<f64>,
    pub z: Vec<f64>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct FacesToml {
    pub offsets: Vec<u32>,
    pub nodes: Vec<u32>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct OwnerToml {
    pub labels: Vec<u32>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NeighbourToml {
    pub labels: Vec<u32>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct BoundaryToml {
    pub name: String,
    pub start_face: u32,
    pub n_faces: u32,
}

impl MeshTomlDoc {
    pub(crate) fn into_mesh_data(self) -> MeshData {
        MeshData {
            nodes: NodeCoords {
                x: self.nodes.x,
                y: self.nodes.y,
                z: self.nodes.z,
            },
            face_offsets: self.faces.offsets,
            face_nodes: self.faces.nodes,
            owner: self.owner.labels,
            neighbour: self.neighbour.labels,
            boundaries: self
                .boundaries
                .into_iter()
                .map(|patch| BoundaryPatch {
                    name: patch.name,
                    start_face: patch.start_face,
                    n_faces: patch.n_faces,
                })
                .collect(),
        }
    }

    pub(crate) fn from_mesh_data(mesh: &MeshData) -> Self {
        Self {
            format: mesh_core::MESH_FORMAT.to_owned(),
            schema_version: mesh_core::MESH_SCHEMA_VERSION,
            dimension: mesh_core::MESH_DIMENSION,
            nodes: NodesToml {
                x: mesh.nodes.x.clone(),
                y: mesh.nodes.y.clone(),
                z: mesh.nodes.z.clone(),
            },
            faces: FacesToml {
                offsets: mesh.face_offsets.clone(),
                nodes: mesh.face_nodes.clone(),
            },
            owner: OwnerToml {
                labels: mesh.owner.clone(),
            },
            neighbour: NeighbourToml {
                labels: mesh.neighbour.clone(),
            },
            boundaries: mesh
                .boundaries
                .iter()
                .map(|patch| BoundaryToml {
                    name: patch.name.clone(),
                    start_face: patch.start_face,
                    n_faces: patch.n_faces,
                })
                .collect(),
        }
    }
}
