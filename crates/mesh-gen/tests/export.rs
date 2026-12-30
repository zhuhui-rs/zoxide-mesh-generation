use mesh_core::MeshData;
use mesh_gen::cli::{parse_args, run_cli, CliError};
use mesh_gen::{generate_hex_box, GenError, HexParams};
use mesh_toml::{read_mesh_toml_file, read_mesh_toml_str, write_mesh_toml_str, MeshTomlError};
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_ID: AtomicU64 = AtomicU64::new(0);

fn args(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| (*s).to_owned()).collect()
}

fn temp_file(name: &str) -> PathBuf {
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "zoxide_mesh_gen_{name}_{}_{id}.toml",
        std::process::id()
    ))
}

fn sample_params() -> HexParams {
    HexParams {
        origin: [1.0, -2.0, 0.5],
        lengths: [2.0, 3.0, 4.0],
        cells: [2, 1, 1],
    }
}

#[test]
fn parse_args_defaults_to_unit_cube_n4_and_requires_output() {
    let err = parse_args(&args(&[])).unwrap_err();
    assert!(matches!(err, CliError::MissingOutput));
    assert!(err.to_string().contains("output"));

    let opts = parse_args(&args(&["--output", "out.toml"])).unwrap();
    assert_eq!(opts.params, HexParams::cube(4));
    assert_eq!(opts.output, PathBuf::from("out.toml"));
}

#[test]
fn parse_args_reads_all_flags() {
    let opts = parse_args(&args(&[
        "--nx",
        "2",
        "--ny",
        "1",
        "--nz",
        "1",
        "--lx",
        "2.0",
        "--ly",
        "3.0",
        "--lz",
        "4.0",
        "--ox",
        "1.0",
        "--oy",
        "-2.0",
        "--oz",
        "0.5",
        "--output",
        "mesh.toml",
    ]))
    .unwrap();
    assert_eq!(opts.params, sample_params());
    assert_eq!(opts.output, PathBuf::from("mesh.toml"));
}

#[test]
fn parse_args_supports_n_shorthand_and_rejects_conflict_with_axis_flags() {
    let opts = parse_args(&args(&["--n", "3", "--lx", "2.5", "--output", "out.toml"])).unwrap();
    assert_eq!(
        opts.params,
        HexParams {
            origin: [0.0; 3],
            lengths: [2.5, 1.0, 1.0],
            cells: [3; 3],
        }
    );

    for conflict_args in [
        args(&["--n", "2", "--nx", "3", "--output", "out.toml"]),
        args(&["--nx", "3", "--n", "2", "--output", "out.toml"]),
    ] {
        let err = parse_args(&conflict_args).unwrap_err();
        assert!(matches!(err, CliError::ConflictingCellSpec));
        assert!(err.to_string().contains("--n"));
    }
}

#[test]
fn parse_args_reports_unknown_missing_and_invalid_values() {
    let err = parse_args(&args(&["--bogus"])).unwrap_err();
    assert!(matches!(err, CliError::UnknownArgument(ref s) if s == "--bogus"));
    assert!(err.to_string().contains("--bogus"));

    for flag in [
        "--nx", "--ny", "--nz", "--lx", "--ly", "--lz", "--ox", "--oy", "--oz", "--n", "--output",
    ] {
        let err = parse_args(&args(&[flag])).unwrap_err();
        assert!(
            matches!(err, CliError::MissingValue(ref s) if s == flag),
            "flag {flag}"
        );
        assert!(err.to_string().contains(flag));
    }

    let err = parse_args(&args(&["--nx", "abc", "--output", "out.toml"])).unwrap_err();
    assert!(
        matches!(err, CliError::InvalidNumber { ref flag, ref value } if flag == "--nx" && value == "abc")
    );
    assert!(err.to_string().contains("abc"));

    let err = parse_args(&args(&["--lx", "abc", "--output", "out.toml"])).unwrap_err();
    assert!(
        matches!(err, CliError::InvalidNumber { ref flag, ref value } if flag == "--lx" && value == "abc")
    );
}

#[test]
fn run_cli_generates_and_writes_expected_mesh() {
    let path = temp_file("export");
    let out = path.to_str().unwrap();
    run_cli(&args(&[
        "--nx", "2", "--ny", "1", "--nz", "1", "--lx", "2", "--ly", "3", "--lz", "4", "--ox", "1",
        "--oy", "-2", "--oz", "0.5", "--output", out,
    ]))
    .expect("run_cli success");
    let written = read_mesh_toml_file(&path).expect("read generated file");
    let expected = generate_hex_box(&sample_params()).unwrap();
    assert_eq!(written, expected);
    fs::remove_file(&path).unwrap();
}

#[test]
fn run_cli_uses_cube_defaults_when_only_output_is_given() {
    let path = temp_file("default");
    let out = path.to_str().unwrap();
    run_cli(&args(&["--output", out])).expect("run_cli default");
    let written = read_mesh_toml_file(&path).expect("read default file");
    assert_eq!(written, generate_hex_box(&HexParams::cube(4)).unwrap());
    fs::remove_file(&path).unwrap();
}

#[test]
fn run_cli_reports_generation_errors_and_leaves_no_output_file() {
    let path = temp_file("zero_cells");
    let out = path.to_str().unwrap();
    let err = run_cli(&args(&["--nx", "0", "--output", out])).unwrap_err();
    assert!(matches!(
        err,
        CliError::Gen(GenError::ZeroCells { axis: 0 })
    ));
    assert!(err.to_string().contains("zero"));
    assert!(!path.exists());

    let path = temp_file("nan_length");
    let out = path.to_str().unwrap();
    let err = run_cli(&args(&["--lx", "NaN", "--output", out])).unwrap_err();
    assert!(matches!(
        err,
        CliError::Gen(GenError::NonFiniteParameter { name: "lengths[0]" })
    ));
    assert!(err.to_string().contains("non-finite"));
    assert!(!path.exists());

    let path = temp_file("non_positive_length");
    let out = path.to_str().unwrap();
    let err = run_cli(&args(&["--lx", "0", "--output", out])).unwrap_err();
    assert!(matches!(
        err,
        CliError::Gen(GenError::NonPositiveLength { axis: 0, value }) if value == 0.0
    ));
    assert!(err.to_string().contains("non-positive"));
    assert!(!path.exists());
}

#[test]
fn run_cli_reports_write_errors() {
    let path = temp_file("missing_dir").join("nested.toml");
    let out = path.to_str().unwrap();
    let err = run_cli(&args(&["--n", "1", "--output", out])).unwrap_err();
    assert!(matches!(err, CliError::Toml(MeshTomlError::Io(_))));
    assert!(err.to_string().contains("Toml") || err.to_string().contains("TOML"));
    assert!(!path.exists());
}

#[test]
fn generated_meshes_roundtrip_through_toml() {
    let cases = [
        HexParams::cube(1),
        HexParams::cube(2),
        HexParams {
            origin: [1.0, -2.0, 0.5],
            lengths: [2.0, 3.0, 4.0],
            cells: [3, 2, 4],
        },
    ];
    for params in cases {
        let mesh: MeshData = generate_hex_box(&params).unwrap();
        let text = write_mesh_toml_str(&mesh).unwrap();
        let parsed = read_mesh_toml_str(&text).unwrap();
        assert_eq!(parsed, mesh);
    }
}

#[test]
fn cli_binary_writes_mesh_and_returns_failure_on_invalid_args() {
    let bin = env!("CARGO_BIN_EXE_mesh-gen");
    let path = temp_file("binary");
    let out = path.to_str().unwrap();

    let output = Command::new(bin)
        .args(["--n", "2", "--output", out])
        .stdin(Stdio::null())
        .output()
        .expect("run mesh-gen binary");
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let written = read_mesh_toml_file(&path).unwrap();
    assert_eq!(written, generate_hex_box(&HexParams::cube(2)).unwrap());
    fs::remove_file(&path).unwrap();

    let bad_path = temp_file("binary_bad");
    let bad_out = bad_path.to_str().unwrap();
    let output = Command::new(bin)
        .args(["--nx", "0", "--output", bad_out])
        .stdin(Stdio::null())
        .output()
        .expect("run mesh-gen binary with invalid args");
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("error:"));
    assert!(!bad_path.exists());
}
