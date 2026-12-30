//! Regular hexahedral cube/box mesh generator for zoxide-mesh-generation.
//!
//! Mesh topology and geometry validation are owned by the solver; this crate
//! only generates plain `MeshData`.

pub mod hex;

pub use hex::{generate_hex_box, GenError, HexParams};
