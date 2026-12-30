//! Parameters and regular hexahedral mesh generation.

use mesh_core::{BoundaryPatch, MeshData, NodeCoords};
use std::fmt;

const ORIGIN_NAMES: [&str; 3] = ["origin[0]", "origin[1]", "origin[2]"];
const LENGTH_NAMES: [&str; 3] = ["lengths[0]", "lengths[1]", "lengths[2]"];
const PATCH_NAMES: [&str; 6] = ["left", "right", "bottom", "top", "back", "front"];

/// Parameters for a regular, axis-aligned box subdivided into hexahedra.
#[derive(Debug, Clone, PartialEq)]
pub struct HexParams {
    pub origin: [f64; 3],
    pub lengths: [f64; 3],
    /// Cell counts (nx, ny, nz); each must be positive.
    pub cells: [u32; 3],
}

impl HexParams {
    /// Unit cube at the origin with `n` cells per axis.
    pub fn cube(n: u32) -> Self {
        Self {
            origin: [0.0; 3],
            lengths: [1.0; 3],
            cells: [n; 3],
        }
    }

    /// Cube at the origin with side length `side` and `n` cells per axis.
    pub fn cube_with_side(n: u32, side: f64) -> Self {
        Self {
            origin: [0.0; 3],
            lengths: [side; 3],
            cells: [n; 3],
        }
    }
}

/// Errors produced by invalid generator parameters.
#[derive(Debug, Clone, PartialEq)]
pub enum GenError {
    /// A cell count is zero.
    ZeroCells { axis: usize },
    /// A box side length is zero or negative.
    NonPositiveLength { axis: usize, value: f64 },
    /// A coordinate or length parameter is NaN or infinite.
    NonFiniteParameter { name: &'static str },
}

impl fmt::Display for GenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroCells { axis } => write!(f, "zero cells on axis {axis}"),
            Self::NonPositiveLength { axis, value } => {
                write!(f, "non-positive length on axis {axis}: {value}")
            }
            Self::NonFiniteParameter { name } => write!(f, "non-finite parameter: {name}"),
        }
    }
}

fn validate_params(params: &HexParams) -> Result<(), GenError> {
    for (axis, value) in params.origin.iter().enumerate() {
        if !value.is_finite() {
            return Err(GenError::NonFiniteParameter {
                name: ORIGIN_NAMES[axis],
            });
        }
    }
    for (axis, value) in params.lengths.iter().enumerate() {
        if !value.is_finite() {
            return Err(GenError::NonFiniteParameter {
                name: LENGTH_NAMES[axis],
            });
        }
        if *value <= 0.0 {
            return Err(GenError::NonPositiveLength {
                axis,
                value: *value,
            });
        }
    }
    for (axis, value) in params.cells.iter().enumerate() {
        if *value == 0 {
            return Err(GenError::ZeroCells { axis });
        }
    }
    Ok(())
}

struct FaceBuffers {
    face_offsets: Vec<u32>,
    face_nodes: Vec<u32>,
    owner: Vec<u32>,
    neighbour: Vec<u32>,
}

impl FaceBuffers {
    fn new(n_faces: usize, n_internal: usize) -> Self {
        let mut face_offsets = Vec::with_capacity(n_faces + 1);
        face_offsets.push(0);
        Self {
            face_offsets,
            face_nodes: Vec::with_capacity(n_faces * 4),
            owner: Vec::with_capacity(n_faces),
            neighbour: Vec::with_capacity(n_internal),
        }
    }

    fn push_nodes(&mut self, nodes: [u32; 4]) {
        self.face_nodes.extend_from_slice(&nodes);
        self.face_offsets.push(self.face_nodes.len() as u32);
    }

    fn push_internal(&mut self, nodes: [u32; 4], owner: u32, neighbour: u32) {
        self.push_nodes(nodes);
        self.owner.push(owner);
        self.neighbour.push(neighbour);
    }

    fn push_boundary(&mut self, nodes: [u32; 4], owner: u32) {
        self.push_nodes(nodes);
        self.owner.push(owner);
    }
}

/// Generate regular hexahedral mesh data for the given box.
pub fn generate_hex_box(params: &HexParams) -> Result<MeshData, GenError> {
    validate_params(params)?;

    let [nx, ny, nz] = params.cells.map(|n| n as usize);
    let [ox, oy, oz] = params.origin;
    let [lx, ly, lz] = params.lengths;

    let hx = lx / nx as f64;
    let hy = ly / ny as f64;
    let hz = lz / nz as f64;

    let node_count = (nx + 1) * (ny + 1) * (nz + 1);
    let mut x = Vec::with_capacity(node_count);
    let mut y = Vec::with_capacity(node_count);
    let mut z = Vec::with_capacity(node_count);

    for i in 0..=nx {
        let px = ox + i as f64 * hx;
        for j in 0..=ny {
            let py = oy + j as f64 * hy;
            for k in 0..=nz {
                x.push(px);
                y.push(py);
                z.push(oz + k as f64 * hz);
            }
        }
    }

    let node = |i: usize, j: usize, k: usize| -> u32 { ((i * (ny + 1) + j) * (nz + 1) + k) as u32 };
    let cell = |i: usize, j: usize, k: usize| -> u32 { ((i * ny + j) * nz + k) as u32 };

    let n_internal = (nx - 1) * ny * nz + nx * (ny - 1) * nz + nx * ny * (nz - 1);
    let boundary_counts = [ny * nz, ny * nz, nx * nz, nx * nz, nx * ny, nx * ny];
    let n_boundary: usize = boundary_counts.iter().sum();
    let n_faces = n_internal + n_boundary;

    let mut buffers = FaceBuffers::new(n_faces, n_internal);

    // Internal faces: x, then y, then z; each loop is lexicographic i, j, k.
    for i in 1..nx {
        for j in 0..ny {
            for k in 0..nz {
                buffers.push_internal(
                    [
                        node(i, j, k),
                        node(i, j + 1, k),
                        node(i, j + 1, k + 1),
                        node(i, j, k + 1),
                    ],
                    cell(i - 1, j, k),
                    cell(i, j, k),
                );
            }
        }
    }
    for i in 0..nx {
        for j in 1..ny {
            for k in 0..nz {
                buffers.push_internal(
                    [
                        node(i, j, k),
                        node(i, j, k + 1),
                        node(i + 1, j, k + 1),
                        node(i + 1, j, k),
                    ],
                    cell(i, j - 1, k),
                    cell(i, j, k),
                );
            }
        }
    }
    for i in 0..nx {
        for j in 0..ny {
            for k in 1..nz {
                buffers.push_internal(
                    [
                        node(i, j, k),
                        node(i + 1, j, k),
                        node(i + 1, j + 1, k),
                        node(i, j + 1, k),
                    ],
                    cell(i, j, k - 1),
                    cell(i, j, k),
                );
            }
        }
    }

    let mut boundaries = Vec::with_capacity(6);
    let mut start_face = n_internal as u32;
    for (&name, count) in PATCH_NAMES.iter().zip(boundary_counts) {
        boundaries.push(BoundaryPatch {
            name: name.to_owned(),
            start_face,
            n_faces: count as u32,
        });
        start_face += count as u32;
    }

    // Boundary faces in fixed patch order: left, right, bottom, top, back, front.
    for j in 0..ny {
        for k in 0..nz {
            buffers.push_boundary(
                [
                    node(0, j, k),
                    node(0, j, k + 1),
                    node(0, j + 1, k + 1),
                    node(0, j + 1, k),
                ],
                cell(0, j, k),
            );
        }
    }
    for j in 0..ny {
        for k in 0..nz {
            buffers.push_boundary(
                [
                    node(nx, j, k),
                    node(nx, j + 1, k),
                    node(nx, j + 1, k + 1),
                    node(nx, j, k + 1),
                ],
                cell(nx - 1, j, k),
            );
        }
    }
    for i in 0..nx {
        for k in 0..nz {
            buffers.push_boundary(
                [
                    node(i, 0, k),
                    node(i + 1, 0, k),
                    node(i + 1, 0, k + 1),
                    node(i, 0, k + 1),
                ],
                cell(i, 0, k),
            );
        }
    }
    for i in 0..nx {
        for k in 0..nz {
            buffers.push_boundary(
                [
                    node(i, ny, k),
                    node(i, ny, k + 1),
                    node(i + 1, ny, k + 1),
                    node(i + 1, ny, k),
                ],
                cell(i, ny - 1, k),
            );
        }
    }
    for i in 0..nx {
        for j in 0..ny {
            buffers.push_boundary(
                [
                    node(i, j, 0),
                    node(i, j + 1, 0),
                    node(i + 1, j + 1, 0),
                    node(i + 1, j, 0),
                ],
                cell(i, j, 0),
            );
        }
    }
    for i in 0..nx {
        for j in 0..ny {
            buffers.push_boundary(
                [
                    node(i, j, nz),
                    node(i + 1, j, nz),
                    node(i + 1, j + 1, nz),
                    node(i, j + 1, nz),
                ],
                cell(i, j, nz - 1),
            );
        }
    }

    Ok(MeshData {
        nodes: NodeCoords { x, y, z },
        face_offsets: buffers.face_offsets,
        face_nodes: buffers.face_nodes,
        owner: buffers.owner,
        neighbour: buffers.neighbour,
        boundaries,
    })
}
