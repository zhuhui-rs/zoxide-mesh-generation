use mesh_core::{BoundaryPatch, MeshData, NodeCoords};
use mesh_toml::{
    read_mesh_toml_file, read_mesh_toml_str, write_mesh_toml_file, write_mesh_toml_str,
    MeshTomlError,
};
use std::error::Error as StdError;
use std::fs;
use std::path::PathBuf;
use std::process;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_ID: AtomicU64 = AtomicU64::new(0);

fn temp_file(name: &str) -> PathBuf {
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "zoxide_mesh_toml_{name}_{}_{id}.toml",
        process::id()
    ))
}

fn sample_mesh() -> MeshData {
    MeshData {
        nodes: NodeCoords {
            x: vec![0.0, 1.0],
            y: vec![0.0, 1.0],
            z: vec![0.0, 1.0],
        },
        face_offsets: vec![0, 4, 8],
        face_nodes: vec![0, 1, 2, 3, 4, 5, 6, 7],
        owner: vec![0, 1],
        neighbour: vec![0],
        boundaries: vec![
            BoundaryPatch {
                name: "left".to_owned(),
                start_face: 1,
                n_faces: 1,
            },
            BoundaryPatch {
                name: "right".to_owned(),
                start_face: 2,
                n_faces: 1,
            },
        ],
    }
}

const SAMPLE_TOML: &str = r#"
format = "zoxide-mesh"
schema_version = 1
dimension = 3

[nodes]
x = [0.0, 1.0]
y = [0.0, 1.0]
z = [0.0, 1.0]

[faces]
offsets = [0, 4, 8]
nodes = [0, 1, 2, 3, 4, 5, 6, 7]

[owner]
labels = [0, 1]

[neighbour]
labels = [0]

[[boundaries]]
name = "left"
start_face = 1
n_faces = 1

[[boundaries]]
name = "right"
start_face = 2
n_faces = 1
"#;

#[test]
fn reads_valid_toml_into_mesh_data() {
    let parsed = read_mesh_toml_str(SAMPLE_TOML).expect("valid mesh TOML");
    assert_eq!(parsed, sample_mesh());
}

#[test]
fn reads_invalid_topology_rawly_without_validation() {
    // The reader must not validate topology; the solver owns that responsibility.
    let raw_toml = r#"
format = "zoxide-mesh"
schema_version = 1
dimension = 3

[nodes]
x = [0.0]
y = [0.0]
z = [0.0]

[faces]
offsets = [99, 0]
nodes = [7, 7, 7]

[owner]
labels = [42]

[neighbour]
labels = [99]

[[boundaries]]
name = "other"
start_face = 500
n_faces = 77
"#;
    let mesh = read_mesh_toml_str(raw_toml).expect("reader does not validate topology");
    assert_eq!(mesh.face_offsets, vec![99, 0]);
    assert_eq!(mesh.face_nodes, vec![7, 7, 7]);
    assert_eq!(mesh.owner, vec![42]);
    assert_eq!(mesh.neighbour, vec![99]);
    assert_eq!(mesh.boundaries[0].name, "other");
    assert_eq!(mesh.boundaries[0].start_face, 500);
    assert_eq!(mesh.boundaries[0].n_faces, 77);
}

#[test]
fn rejects_toml_syntax_errors() {
    let err = read_mesh_toml_str("format = [").unwrap_err();
    assert!(matches!(err, MeshTomlError::Parse(_)));
    assert!(err.to_string().contains("parse"));
    assert!(err.source().is_some());
}

#[test]
fn rejects_missing_required_fields() {
    let missing_nodes = r#"
format = "zoxide-mesh"
schema_version = 1
dimension = 3

[faces]
offsets = []
nodes = []

[owner]
labels = []

[neighbour]
labels = []
"#;
    let err = read_mesh_toml_str(missing_nodes).unwrap_err();
    assert!(matches!(err, MeshTomlError::Parse(_)));

    let missing_boundaries = r#"
format = "zoxide-mesh"
schema_version = 1
dimension = 3

[nodes]
x = []
y = []
z = []

[faces]
offsets = []
nodes = []

[owner]
labels = []

[neighbour]
labels = []
"#;
    let err = read_mesh_toml_str(missing_boundaries).unwrap_err();
    assert!(matches!(err, MeshTomlError::Parse(_)));
}

#[test]
fn rejects_wrong_field_types() {
    let wrong_type = r#"
format = "zoxide-mesh"
schema_version = 1
dimension = 3

[nodes]
x = ["not-a-number"]
y = []
z = []

[faces]
offsets = []
nodes = []

[owner]
labels = []

[neighbour]
labels = []

boundaries = []
"#;
    let err = read_mesh_toml_str(wrong_type).unwrap_err();
    assert!(matches!(err, MeshTomlError::Parse(_)));
}

#[test]
fn rejects_unknown_fields() {
    let top_level = SAMPLE_TOML.replace("dimension = 3", "dimension = 3\nunexpected = true");
    let err = read_mesh_toml_str(&top_level).unwrap_err();
    assert!(matches!(err, MeshTomlError::Parse(_)));

    let nested = SAMPLE_TOML.replace("offsets = [0, 4, 8]", "offsets = [0, 4, 8]\nextra = 1");
    let err = read_mesh_toml_str(&nested).unwrap_err();
    assert!(matches!(err, MeshTomlError::Parse(_)));
}

#[test]
fn rejects_unsupported_format_schema_and_dimension() {
    let bad_format = SAMPLE_TOML.replace("format = \"zoxide-mesh\"", "format = \"other\"");
    let err = read_mesh_toml_str(&bad_format).unwrap_err();
    assert!(matches!(err, MeshTomlError::UnsupportedFormat(ref s) if s == "other"));
    assert!(err.to_string().contains("other"));
    assert!(err.source().is_none());

    let bad_schema = SAMPLE_TOML.replace("schema_version = 1", "schema_version = 2");
    let err = read_mesh_toml_str(&bad_schema).unwrap_err();
    assert!(matches!(err, MeshTomlError::UnsupportedSchemaVersion(2)));
    assert!(err.to_string().contains("2"));
    assert!(err.source().is_none());

    let bad_dimension = SAMPLE_TOML.replace("dimension = 3", "dimension = 2");
    let err = read_mesh_toml_str(&bad_dimension).unwrap_err();
    assert!(matches!(err, MeshTomlError::UnsupportedDimension(2)));
    assert!(err.to_string().contains("2"));
    assert!(err.source().is_none());
}

#[test]
fn serialize_variant_display_and_source() {
    let err = MeshTomlError::Serialize("boom".to_owned());
    assert!(err.to_string().contains("boom"));
    assert!(err.source().is_none());
}

#[test]
fn writes_deterministic_toml_with_expected_fields_and_roundtrips() {
    let mesh = sample_mesh();
    let output = write_mesh_toml_str(&mesh).expect("serialize mesh");
    assert_eq!(output, write_mesh_toml_str(&mesh).unwrap());

    for needle in [
        "format = \"zoxide-mesh\"",
        "schema_version = 1",
        "dimension = 3",
        "[nodes]",
        "[faces]",
        "[owner]",
        "[neighbour]",
        "[[boundaries]]",
        "name = \"left\"",
        "start_face = 1",
        "n_faces = 1",
    ] {
        assert!(output.contains(needle), "missing {needle} in:\n{output}");
    }

    // Field order is fixed by the serializer schema.
    let positions: Vec<usize> = [
        "format =",
        "schema_version =",
        "dimension =",
        "[nodes]",
        "[faces]",
        "[owner]",
        "[neighbour]",
        "[[boundaries]]",
    ]
    .iter()
    .map(|needle| output.find(needle).expect("expected field"))
    .collect();
    assert!(positions.windows(2).all(|pair| pair[0] < pair[1]));

    let parsed = read_mesh_toml_str(&output).expect("roundtrip parse");
    assert_eq!(parsed, mesh);
}

#[test]
fn writes_and_reads_an_empty_boundaries_raw_mesh() {
    let mesh = MeshData {
        nodes: NodeCoords {
            x: vec![],
            y: vec![],
            z: vec![],
        },
        face_offsets: vec![],
        face_nodes: vec![],
        owner: vec![],
        neighbour: vec![],
        boundaries: vec![],
    };
    let output = write_mesh_toml_str(&mesh).expect("serialize raw empty mesh");
    let parsed = read_mesh_toml_str(&output).expect("parse empty raw mesh");
    assert_eq!(parsed, mesh);
}

#[test]
fn writes_preserves_array_and_patch_order() {
    let mesh = sample_mesh();
    let output = write_mesh_toml_str(&mesh).unwrap();
    let left_pos = output.find("name = \"left\"").unwrap();
    let right_pos = output.find("name = \"right\"").unwrap();
    assert!(left_pos < right_pos);

    let parsed = read_mesh_toml_str(&output).expect("parse written TOML");
    assert_eq!(parsed.face_offsets, vec![0, 4, 8]);
    assert_eq!(parsed.face_nodes, vec![0, 1, 2, 3, 4, 5, 6, 7]);
    assert_eq!(parsed.owner, vec![0, 1]);
    assert_eq!(parsed.neighbour, vec![0]);
}

#[test]
fn reads_and_writes_files() {
    let mesh = sample_mesh();
    let path = temp_file("roundtrip");
    write_mesh_toml_file(&path, &mesh).expect("write file");
    let read_back = read_mesh_toml_file(&path).expect("read file");
    assert_eq!(read_back, mesh);
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains("zoxide-mesh"));
    fs::remove_file(&path).unwrap();
}

#[test]
fn file_errors_are_reported_as_io() {
    let missing = temp_file("does_not_exist");
    let err = read_mesh_toml_file(&missing).unwrap_err();
    assert!(matches!(err, MeshTomlError::Io(_)));
    assert!(err.to_string().contains("I/O"));
    assert!(err.source().is_some());

    let bad_target = temp_file("missing_dir").join("nested.toml");
    let err = write_mesh_toml_file(&bad_target, &sample_mesh()).unwrap_err();
    assert!(matches!(err, MeshTomlError::Io(_)));

    let invalid_utf8 = temp_file("invalid_utf8");
    fs::write(&invalid_utf8, [0xff, 0xfe, 0xfd]).unwrap();
    let err = read_mesh_toml_file(&invalid_utf8).unwrap_err();
    assert!(matches!(err, MeshTomlError::Io(_)));
    fs::remove_file(&invalid_utf8).unwrap();
}
