//! Parameters and regular hexahedral node generation.

use mesh_core::{MeshData, NodeCoords};

const ORIGIN_NAMES: [&str; 3] = ["origin[0]", "origin[1]", "origin[2]"];
const LENGTH_NAMES: [&str; 3] = ["lengths[0]", "lengths[1]", "lengths[2]"];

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

/// Generate regular hexahedral node coordinates for the given box.
///
/// T3 scope: parameter validation and node coordinates only. Face topology is
/// populated by later TDD stages.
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

    Ok(MeshData {
        nodes: NodeCoords { x, y, z },
        face_offsets: Vec::new(),
        face_nodes: Vec::new(),
        owner: Vec::new(),
        neighbour: Vec::new(),
        boundaries: Vec::new(),
    })
}
