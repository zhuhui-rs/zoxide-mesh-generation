//! Regular hexahedral cube/box mesh generator for zoxide-mesh-generation.
//!
//! Mesh topology and geometry validation are owned by the solver; this crate
//! generates and exports plain `MeshData`.

pub mod cli;
pub mod hex;

pub use cli::{parse_args, run_cli, CliError, CliOptions};
pub use hex::{generate_hex_box, GenError, HexParams};
