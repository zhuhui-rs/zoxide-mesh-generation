//! TOML Face-Cell mesh reader and writer for zoxide-mesh-generation.
//!
//! This crate handles TOML syntax/schema parsing and serialization only.
//! Topology and geometry validation are owned by the solver.

use std::fmt;
use std::io;
use std::path::Path;

use mesh_core::{MeshData, MESH_DIMENSION, MESH_FORMAT, MESH_SCHEMA_VERSION};

mod schema;

use schema::MeshTomlDoc;

/// Errors produced by mesh TOML parsing, serialization, or file I/O.
#[derive(Debug)]
pub enum MeshTomlError {
    /// TOML syntax error, missing/unknown field, or wrong field type.
    Parse(toml::de::Error),
    /// Error while serializing a `MeshData` to TOML.
    Serialize(String),
    /// File system I/O error.
    Io(io::Error),
    /// Top-level `format` is not recognized.
    UnsupportedFormat(String),
    /// Top-level `schema_version` is not supported.
    UnsupportedSchemaVersion(u32),
    /// Top-level `dimension` is not supported.
    UnsupportedDimension(u32),
}

impl fmt::Display for MeshTomlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parse(err) => write!(f, "failed to parse mesh TOML: {err}"),
            Self::Serialize(msg) => write!(f, "failed to serialize mesh TOML: {msg}"),
            Self::Io(err) => write!(f, "mesh TOML I/O error: {err}"),
            Self::UnsupportedFormat(value) => write!(f, "unsupported mesh format: {value}"),
            Self::UnsupportedSchemaVersion(value) => {
                write!(f, "unsupported mesh schema version: {value}")
            }
            Self::UnsupportedDimension(value) => write!(f, "unsupported mesh dimension: {value}"),
        }
    }
}

impl std::error::Error for MeshTomlError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Parse(err) => Some(err),
            Self::Io(err) => Some(err),
            Self::Serialize(_)
            | Self::UnsupportedFormat(_)
            | Self::UnsupportedSchemaVersion(_)
            | Self::UnsupportedDimension(_) => None,
        }
    }
}

/// Parse a mesh from a TOML string.
///
/// Performs TOML syntax/schema parsing and checks the `format`,
/// `schema_version`, and `dimension` header fields. It does not validate
/// topology or geometry.
pub fn read_mesh_toml_str(input: &str) -> Result<MeshData, MeshTomlError> {
    let doc: MeshTomlDoc = toml::from_str(input).map_err(MeshTomlError::Parse)?;

    if doc.format != MESH_FORMAT {
        return Err(MeshTomlError::UnsupportedFormat(doc.format));
    }
    if doc.schema_version != MESH_SCHEMA_VERSION {
        return Err(MeshTomlError::UnsupportedSchemaVersion(doc.schema_version));
    }
    if doc.dimension != MESH_DIMENSION {
        return Err(MeshTomlError::UnsupportedDimension(doc.dimension));
    }

    Ok(doc.into_mesh_data())
}

/// Serialize a mesh to TOML with a deterministic field order and LF newlines.
pub fn write_mesh_toml_str(mesh: &MeshData) -> Result<String, MeshTomlError> {
    let doc = MeshTomlDoc::from_mesh_data(mesh);
    let text = toml::to_string_pretty(&doc).expect("serializing MeshData to TOML cannot fail");
    debug_assert!(text.ends_with('\n'));
    Ok(text)
}

/// Read and parse a mesh TOML file.
pub fn read_mesh_toml_file(path: impl AsRef<Path>) -> Result<MeshData, MeshTomlError> {
    let text = std::fs::read_to_string(path).map_err(MeshTomlError::Io)?;
    read_mesh_toml_str(&text)
}

/// Serialize and write a mesh TOML file.
pub fn write_mesh_toml_file(path: impl AsRef<Path>, mesh: &MeshData) -> Result<(), MeshTomlError> {
    let text = write_mesh_toml_str(mesh)?;
    std::fs::write(path, text).map_err(MeshTomlError::Io)
}
