use mesh_core::{BoundaryPatch, MeshData};
use mesh_gen::{generate_hex_box, HexParams};
use std::collections::HashSet;

fn node_id(i: usize, j: usize, k: usize, ny: usize, nz: usize) -> u32 {
    ((i * (ny + 1) + j) * (nz + 1) + k) as u32
}

fn cell_id(i: usize, j: usize, k: usize, ny: usize, nz: usize) -> u32 {
    ((i * ny + j) * nz + k) as u32
}

fn counts(nx: usize, ny: usize, nz: usize) -> (usize, usize, usize) {
    let internal = (nx - 1) * ny * nz + nx * (ny - 1) * nz + nx * ny * (nz - 1);
    let boundary = 2 * (ny * nz + nx * nz + nx * ny);
    (internal, boundary, internal + boundary)
}

fn patch_counts(nx: usize, ny: usize, nz: usize) -> [usize; 6] {
    [ny * nz, ny * nz, nx * nz, nx * nz, nx * ny, nx * ny]
}

fn expected_patches(nx: usize, ny: usize, nz: usize) -> Vec<BoundaryPatch> {
    let names = ["left", "right", "bottom", "top", "back", "front"];
    let counts = patch_counts(nx, ny, nz);
    let (internal, _, _) = counts_for(nx, ny, nz);
    let mut start = internal as u32;
    names
        .iter()
        .zip(counts)
        .map(|(name, n_faces)| {
            let patch = BoundaryPatch {
                name: (*name).to_owned(),
                start_face: start,
                n_faces: n_faces as u32,
            };
            start += n_faces as u32;
            patch
        })
        .collect()
}

fn counts_for(nx: usize, ny: usize, nz: usize) -> (usize, usize, usize) {
    counts(nx, ny, nz)
}

fn face_nodes(mesh: &MeshData, face_idx: usize) -> &[u32] {
    let offset = mesh.face_offsets[face_idx] as usize;
    let end = mesh.face_offsets[face_idx + 1] as usize;
    &mesh.face_nodes[offset..end]
}

fn node_point(mesh: &MeshData, node: u32) -> [f64; 3] {
    let idx = node as usize;
    [mesh.nodes.x[idx], mesh.nodes.y[idx], mesh.nodes.z[idx]]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn avg4(a: [f64; 3], b: [f64; 3], c: [f64; 3], d: [f64; 3]) -> [f64; 3] {
    [
        (a[0] + b[0] + c[0] + d[0]) / 4.0,
        (a[1] + b[1] + c[1] + d[1]) / 4.0,
        (a[2] + b[2] + c[2] + d[2]) / 4.0,
    ]
}

fn face_normal_and_center(mesh: &MeshData, face_idx: usize) -> ([f64; 3], [f64; 3]) {
    let nodes = face_nodes(mesh, face_idx);
    assert_eq!(nodes.len(), 4);
    let p0 = node_point(mesh, nodes[0]);
    let p1 = node_point(mesh, nodes[1]);
    let p2 = node_point(mesh, nodes[2]);
    let p3 = node_point(mesh, nodes[3]);
    let normal = cross(sub(p1, p0), sub(p2, p0));
    let center = avg4(p0, p1, p2, p3);
    (normal, center)
}

fn cell_center(cell: u32, ny: usize, nz: usize, origin: [f64; 3], h: [f64; 3]) -> [f64; 3] {
    let cell = cell as usize;
    let k = cell % nz;
    let j = (cell / nz) % ny;
    let i = cell / (nz * ny);
    [
        origin[0] + (i as f64 + 0.5) * h[0],
        origin[1] + (j as f64 + 0.5) * h[1],
        origin[2] + (k as f64 + 0.5) * h[2],
    ]
}

fn assert_counts_and_patches(mesh: &MeshData, nx: usize, ny: usize, nz: usize) {
    let (internal, boundary, total) = counts(nx, ny, nz);
    assert_eq!(mesh.nodes.x.len(), (nx + 1) * (ny + 1) * (nz + 1));
    assert_eq!(mesh.face_offsets.len(), total + 1);
    assert_eq!(
        mesh.face_offsets,
        (0..=total).map(|i| (i * 4) as u32).collect::<Vec<_>>()
    );
    assert_eq!(mesh.face_nodes.len(), total * 4);
    assert_eq!(mesh.owner.len(), total);
    assert_eq!(mesh.neighbour.len(), internal);
    assert_eq!(mesh.boundaries, expected_patches(nx, ny, nz));
    assert_eq!(
        mesh.boundaries
            .iter()
            .map(|p| p.n_faces as usize)
            .sum::<usize>(),
        boundary
    );

    let n_cells = nx * ny * nz;
    let mut cell_face_counts = vec![0usize; n_cells];
    for &cell in &mesh.owner {
        cell_face_counts[cell as usize] += 1;
    }
    for &cell in &mesh.neighbour {
        cell_face_counts[cell as usize] += 1;
    }
    assert!(
        cell_face_counts.iter().all(|&n| n == 6),
        "{cell_face_counts:?}"
    );

    let mut unique_faces = HashSet::new();
    for face_idx in 0..total {
        let nodes = face_nodes(mesh, face_idx);
        assert_eq!(nodes.len(), 4);
        let mut key = nodes.to_vec();
        key.sort_unstable();
        assert_eq!(key.len(), 4);
        assert!(key.windows(2).all(|pair| pair[0] < pair[1]));
        assert!(key.iter().all(|&n| (n as usize) < mesh.nodes.x.len()));
        assert!(unique_faces.insert(key), "duplicate face at {face_idx}");
    }
    assert_eq!(unique_faces.len(), total);
}

fn assert_orientation(params: &HexParams) {
    let nx = params.cells[0] as usize;
    let ny = params.cells[1] as usize;
    let nz = params.cells[2] as usize;
    let h = [
        params.lengths[0] / nx as f64,
        params.lengths[1] / ny as f64,
        params.lengths[2] / nz as f64,
    ];
    let mesh = generate_hex_box(params).unwrap();
    let (internal, _, total) = counts(nx, ny, nz);
    for face_idx in 0..total {
        let (normal, center) = face_normal_and_center(&mesh, face_idx);
        assert!(dot(normal, normal) > 1e-20, "degenerate face {face_idx}");
        if face_idx < internal {
            let owner = cell_center(mesh.owner[face_idx], ny, nz, params.origin, h);
            let neighbour = cell_center(mesh.neighbour[face_idx], ny, nz, params.origin, h);
            assert!(
                dot(normal, sub(neighbour, owner)) > 0.0,
                "internal face {face_idx} points away from neighbour"
            );
        } else {
            let owner = cell_center(mesh.owner[face_idx], ny, nz, params.origin, h);
            assert!(
                dot(normal, sub(center, owner)) > 0.0,
                "boundary face {face_idx} does not point outward"
            );
        }
    }
}

#[test]
fn unit_cube_has_exact_faces_patches_and_owner() {
    let mesh = generate_hex_box(&HexParams::cube(1)).unwrap();
    assert_eq!(mesh.face_offsets, vec![0, 4, 8, 12, 16, 20, 24]);
    assert_eq!(mesh.owner, vec![0; 6]);
    assert!(mesh.neighbour.is_empty());
    assert_eq!(
        mesh.boundaries,
        vec![
            BoundaryPatch {
                name: "left".into(),
                start_face: 0,
                n_faces: 1
            },
            BoundaryPatch {
                name: "right".into(),
                start_face: 1,
                n_faces: 1
            },
            BoundaryPatch {
                name: "bottom".into(),
                start_face: 2,
                n_faces: 1
            },
            BoundaryPatch {
                name: "top".into(),
                start_face: 3,
                n_faces: 1
            },
            BoundaryPatch {
                name: "back".into(),
                start_face: 4,
                n_faces: 1
            },
            BoundaryPatch {
                name: "front".into(),
                start_face: 5,
                n_faces: 1
            },
        ]
    );
    assert_eq!(
        mesh.face_nodes,
        vec![
            0, 1, 3, 2, // left
            4, 6, 7, 5, // right
            0, 4, 5, 1, // bottom
            2, 3, 7, 6, // top
            0, 2, 6, 4, // back
            1, 5, 7, 3, // front
        ]
    );
}

#[test]
fn unit_cube_face_normals_follow_right_hand_rule() {
    let mesh = generate_hex_box(&HexParams::cube(1)).unwrap();
    let expected = [
        [-1.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, -1.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, -1.0],
        [0.0, 0.0, 1.0],
    ];
    for (face_idx, expected_normal) in expected.iter().enumerate() {
        let (normal, _) = face_normal_and_center(&mesh, face_idx);
        let scale = dot(normal, *expected_normal);
        assert!(scale > 0.0, "face {face_idx} normal {normal:?}");
        assert!(dot(cross(normal, *expected_normal), [0.0, 0.0, 0.0]).abs() < 1e-12);
    }
}

#[test]
fn two_by_one_by_one_has_x_internal_face_and_expected_patches() {
    let params = HexParams {
        origin: [0.0; 3],
        lengths: [1.0; 3],
        cells: [2, 1, 1],
    };
    let mesh = generate_hex_box(&params).unwrap();
    assert_eq!(node_id(1, 1, 1, 1, 1), 7);
    assert_eq!(cell_id(1, 0, 0, 1, 1), 1);
    assert_counts_and_patches(&mesh, 2, 1, 1);
    assert_eq!(mesh.neighbour, vec![1]);
    assert_eq!(face_nodes(&mesh, 0), &[4, 6, 7, 5]);
    assert_eq!(mesh.owner, vec![0, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1]);
}

#[test]
fn one_by_two_by_one_has_y_internal_face_and_expected_patches() {
    let params = HexParams {
        origin: [0.0; 3],
        lengths: [1.0; 3],
        cells: [1, 2, 1],
    };
    let mesh = generate_hex_box(&params).unwrap();
    assert_counts_and_patches(&mesh, 1, 2, 1);
    assert_eq!(mesh.neighbour, vec![cell_id(0, 1, 0, 2, 1)]);
    assert_eq!(face_nodes(&mesh, 0), &[2, 3, 9, 8]);
}

#[test]
fn one_by_one_by_two_has_z_internal_face_and_expected_patches() {
    let params = HexParams {
        origin: [0.0; 3],
        lengths: [1.0; 3],
        cells: [1, 1, 2],
    };
    let mesh = generate_hex_box(&params).unwrap();
    assert_counts_and_patches(&mesh, 1, 1, 2);
    assert_eq!(mesh.neighbour, vec![cell_id(0, 0, 1, 1, 2)]);
    assert_eq!(face_nodes(&mesh, 0), &[1, 7, 10, 4]);
}

#[test]
fn two_cube_has_documented_internal_face_order_and_owner_neighbour() {
    let mesh = generate_hex_box(&HexParams::cube(2)).unwrap();
    assert_counts_and_patches(&mesh, 2, 2, 2);

    let expected_owner = vec![
        0, 1, 2, 3, // x internal
        0, 1, 4, 5, // y internal
        0, 2, 4, 6, // z internal
    ];
    let expected_neighbour = vec![
        4, 5, 6, 7, // x internal
        2, 3, 6, 7, // y internal
        1, 3, 5, 7, // z internal
    ];
    assert_eq!(mesh.neighbour, expected_neighbour);
    assert_eq!(&mesh.owner[..12], expected_owner.as_slice());
}

#[test]
fn general_grids_match_counts_uniqueness_and_incidence() {
    for (nx, ny, nz) in [(2, 2, 2), (3, 2, 4), (2, 3, 1), (1, 3, 2)] {
        let params = HexParams {
            origin: [0.0; 3],
            lengths: [1.0; 3],
            cells: [nx as u32, ny as u32, nz as u32],
        };
        let mesh = generate_hex_box(&params).unwrap();
        assert_counts_and_patches(&mesh, nx, ny, nz);
    }
}

#[test]
fn face_orientation_holds_for_default_and_non_default_boxes() {
    assert_orientation(&HexParams::cube(2));
    assert_orientation(&HexParams::cube(1));
    assert_orientation(&HexParams {
        origin: [1.0, -2.0, 0.5],
        lengths: [2.0, 3.0, 4.0],
        cells: [3, 2, 2],
    });
    assert_orientation(&HexParams {
        origin: [0.0; 3],
        lengths: [1.0; 3],
        cells: [1, 1, 1],
    });
}

#[test]
fn generation_is_deterministic() {
    let params = HexParams {
        origin: [-1.0, 0.5, 2.0],
        lengths: [3.0, 2.0, 1.5],
        cells: [2, 3, 2],
    };
    let first = generate_hex_box(&params).unwrap();
    let second = generate_hex_box(&params).unwrap();
    assert_eq!(first, second);
}
