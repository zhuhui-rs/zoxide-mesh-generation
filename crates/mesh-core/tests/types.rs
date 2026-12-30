use mesh_core::{
    BoundaryPatch, MeshData, NodeCoords, MESH_DIMENSION, MESH_FORMAT, MESH_SCHEMA_VERSION,
};

fn sample_coords() -> NodeCoords {
    NodeCoords {
        x: vec![0.0, 1.0],
        y: vec![0.0, 1.0],
        z: vec![0.0, 1.0],
    }
}

fn sample_mesh() -> MeshData {
    MeshData {
        nodes: sample_coords(),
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

#[test]
fn schema_constants_have_expected_values() {
    assert_eq!(MESH_FORMAT, "zoxide-mesh");
    assert_eq!(MESH_SCHEMA_VERSION, 1);
    assert_eq!(MESH_DIMENSION, 3);
}

#[test]
fn node_coords_expose_plain_axis_arrays() {
    let coords = sample_coords();
    assert_eq!(coords.x, vec![0.0, 1.0]);
    assert_eq!(coords.y, vec![0.0, 1.0]);
    assert_eq!(coords.z, vec![0.0, 1.0]);
}

#[test]
fn boundary_patch_exposes_name_and_range() {
    let patch = BoundaryPatch {
        name: "left".to_owned(),
        start_face: 10,
        n_faces: 4,
    };
    assert_eq!(patch.name, "left");
    assert_eq!(patch.start_face, 10);
    assert_eq!(patch.n_faces, 4);
}

#[test]
fn mesh_data_is_plain_cloneable_and_comparable() {
    let mesh = sample_mesh();

    assert_eq!(mesh.nodes.x.len(), 2);
    assert_eq!(mesh.face_offsets, vec![0, 4, 8]);
    assert_eq!(mesh.face_nodes, vec![0, 1, 2, 3, 4, 5, 6, 7]);
    assert_eq!(mesh.owner, vec![0, 1]);
    assert_eq!(mesh.neighbour, vec![0]);
    assert_eq!(mesh.boundaries.len(), 2);
    assert_eq!(mesh.boundaries[0].name, "left");
    assert_eq!(mesh.boundaries[1].start_face, 2);

    let cloned = mesh.clone();
    assert_eq!(cloned, mesh);

    let mut changed = mesh.clone();
    changed.owner.push(9);
    assert_ne!(changed, mesh);
}

#[test]
fn mesh_data_does_not_validate_raw_inputs() {
    // mesh-core is intentionally a plain data crate: malformed topology/geometry
    // must be representable here and validated later by the solver.
    let raw = MeshData {
        nodes: NodeCoords {
            x: vec![f64::NAN],
            y: vec![],
            z: vec![],
        },
        face_offsets: vec![],
        face_nodes: vec![],
        owner: vec![],
        neighbour: vec![],
        boundaries: vec![],
    };

    assert!(raw.nodes.x[0].is_nan());
    let cloned_raw = raw.clone();
    assert!(cloned_raw.nodes.x[0].is_nan());
    assert!(cloned_raw.face_offsets.is_empty());
}

#[test]
fn node_coords_and_boundary_patch_equality_and_mutation() {
    let mut coords = sample_coords();
    let same = coords.clone();
    assert_eq!(coords, same);
    coords.x.push(2.5);
    assert_ne!(coords, same);

    let mut patch = BoundaryPatch {
        name: "top".to_owned(),
        start_face: 0,
        n_faces: 1,
    };
    let same_patch = patch.clone();
    assert_eq!(patch, same_patch);
    patch.n_faces = 2;
    assert_ne!(patch, same_patch);
}
