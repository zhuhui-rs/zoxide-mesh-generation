//! Flat node coordinate storage.

/// Raw node coordinates stored as flat per-axis arrays.
///
/// The node id is the index into these arrays. No geometric validation is
/// performed by this crate.
#[derive(Debug, Clone, PartialEq)]
pub struct NodeCoords {
    pub x: Vec<f64>,
    pub y: Vec<f64>,
    pub z: Vec<f64>,
}
