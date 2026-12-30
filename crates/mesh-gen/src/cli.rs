//! Command-line argument parsing and execution for `mesh-gen`.

use std::fmt;
use std::path::PathBuf;

use crate::hex::{generate_hex_box, GenError, HexParams};

/// Parsed CLI options.
#[derive(Debug, Clone, PartialEq)]
pub struct CliOptions {
    pub params: HexParams,
    pub output: PathBuf,
}

/// Errors reported by CLI parsing or execution.
#[derive(Debug)]
pub enum CliError {
    MissingOutput,
    UnknownArgument(String),
    MissingValue(String),
    InvalidNumber { flag: String, value: String },
    ConflictingCellSpec,
    Gen(GenError),
    Toml(mesh_toml::MeshTomlError),
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingOutput => write!(f, "missing required --output <path> argument"),
            Self::UnknownArgument(arg) => write!(f, "unknown argument: {arg}"),
            Self::MissingValue(flag) => write!(f, "missing value for {flag}"),
            Self::InvalidNumber { flag, value } => {
                write!(f, "invalid numeric value for {flag}: {value}")
            }
            Self::ConflictingCellSpec => {
                write!(f, "cannot combine --n with --nx/--ny/--nz")
            }
            Self::Gen(err) => write!(f, "generation error: {err}"),
            Self::Toml(err) => write!(f, "mesh TOML error: {err}"),
        }
    }
}

fn next_value<'a>(args: &'a [String], index: &mut usize, flag: &str) -> Result<&'a str, CliError> {
    *index += 1;
    args.get(*index)
        .map(String::as_str)
        .ok_or_else(|| CliError::MissingValue(flag.to_owned()))
}

fn take_u32(args: &[String], index: &mut usize, flag: &str) -> Result<u32, CliError> {
    let value = next_value(args, index, flag)?;
    value.parse::<u32>().map_err(|_| CliError::InvalidNumber {
        flag: flag.to_owned(),
        value: value.to_owned(),
    })
}

fn take_f64(args: &[String], index: &mut usize, flag: &str) -> Result<f64, CliError> {
    let value = next_value(args, index, flag)?;
    value.parse::<f64>().map_err(|_| CliError::InvalidNumber {
        flag: flag.to_owned(),
        value: value.to_owned(),
    })
}

/// Parse command-line arguments (excluding the program name).
///
/// Defaults: unit cube, 4x4x4 cells, origin (0,0,0). Requires `--output`.
pub fn parse_args(args: &[String]) -> Result<CliOptions, CliError> {
    let mut origin = [0.0; 3];
    let mut lengths = [1.0; 3];
    let mut cells = [4u32; 3];
    let mut n_override: Option<u32> = None;
    let mut axis_cells_set = false;
    let mut output: Option<PathBuf> = None;

    let mut index = 0usize;
    while index < args.len() {
        let flag = args[index].as_str();
        match flag {
            "--nx" => {
                cells[0] = take_u32(args, &mut index, flag)?;
                axis_cells_set = true;
            }
            "--ny" => {
                cells[1] = take_u32(args, &mut index, flag)?;
                axis_cells_set = true;
            }
            "--nz" => {
                cells[2] = take_u32(args, &mut index, flag)?;
                axis_cells_set = true;
            }
            "--lx" => lengths[0] = take_f64(args, &mut index, flag)?,
            "--ly" => lengths[1] = take_f64(args, &mut index, flag)?,
            "--lz" => lengths[2] = take_f64(args, &mut index, flag)?,
            "--ox" => origin[0] = take_f64(args, &mut index, flag)?,
            "--oy" => origin[1] = take_f64(args, &mut index, flag)?,
            "--oz" => origin[2] = take_f64(args, &mut index, flag)?,
            "--n" => n_override = Some(take_u32(args, &mut index, flag)?),
            "--output" => {
                output = Some(PathBuf::from(next_value(args, &mut index, flag)?));
            }
            _ => return Err(CliError::UnknownArgument(flag.to_owned())),
        }
        index += 1;
    }

    if n_override.is_some() && axis_cells_set {
        return Err(CliError::ConflictingCellSpec);
    }
    if let Some(n) = n_override {
        cells = [n; 3];
    }
    let output = output.ok_or(CliError::MissingOutput)?;
    Ok(CliOptions {
        params: HexParams {
            origin,
            lengths,
            cells,
        },
        output,
    })
}

/// Parse arguments, generate the mesh, and write the TOML file.
pub fn run_cli(args: &[String]) -> Result<(), CliError> {
    let options = parse_args(args)?;
    let mesh = generate_hex_box(&options.params).map_err(CliError::Gen)?;
    mesh_toml::write_mesh_toml_file(&options.output, &mesh).map_err(CliError::Toml)
}
