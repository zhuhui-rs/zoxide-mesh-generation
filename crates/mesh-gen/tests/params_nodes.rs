use mesh_gen::{generate_hex_box, GenError, HexParams};

fn assert_close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= 1e-12,
        "expected {expected:?}, got {actual:?}"
    );
}

fn base_params() -> HexParams {
    HexParams {
        origin: [0.0, 0.0, 0.0],
        lengths: [1.0, 1.0, 1.0],
        cells: [1, 1, 1],
    }
}

#[test]
fn cube_constructor_uses_unit_cube_defaults() {
    assert_eq!(
        HexParams::cube(4),
        HexParams {
            origin: [0.0, 0.0, 0.0],
            lengths: [1.0, 1.0, 1.0],
            cells: [4, 4, 4],
        }
    );
}

#[test]
fn cube_with_side_constructor_sets_all_lengths() {
    assert_eq!(
        HexParams::cube_with_side(2, 2.5),
        HexParams {
            origin: [0.0, 0.0, 0.0],
            lengths: [2.5, 2.5, 2.5],
            cells: [2, 2, 2],
        }
    );
}

#[test]
fn rejects_zero_cells_on_each_axis() {
    for axis in 0..3 {
        let mut params = base_params();
        params.cells[axis] = 0;
        let err = generate_hex_box(&params).unwrap_err();
        assert!(matches!(err, GenError::ZeroCells { axis: got } if got == axis));
    }
}

#[test]
fn rejects_zero_and_negative_lengths_on_each_axis() {
    for axis in 0..3 {
        for value in [0.0, -1.5] {
            let mut params = base_params();
            params.lengths[axis] = value;
            let err = generate_hex_box(&params).unwrap_err();
            assert!(matches!(
                err,
                GenError::NonPositiveLength { axis: got_axis, value: got_value }
                    if got_axis == axis && got_value == value
            ));
        }
    }
}

#[test]
fn rejects_non_finite_origin_components() {
    for (axis, name) in [(0, "origin[0]"), (1, "origin[1]"), (2, "origin[2]")] {
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let mut params = base_params();
            params.origin[axis] = bad;
            let err = generate_hex_box(&params).unwrap_err();
            assert!(matches!(err, GenError::NonFiniteParameter { name: got } if got == name));
        }
    }
}

#[test]
fn rejects_non_finite_length_components() {
    for (axis, name) in [(0, "lengths[0]"), (1, "lengths[1]"), (2, "lengths[2]")] {
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let mut params = base_params();
            params.lengths[axis] = bad;
            let err = generate_hex_box(&params).unwrap_err();
            assert!(matches!(err, GenError::NonFiniteParameter { name: got } if got == name));
        }
    }
}

#[test]
fn unit_cube_generates_expected_axis_coordinates() {
    let mesh = generate_hex_box(&HexParams::cube(1)).unwrap();
    assert_eq!(mesh.nodes.x, vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0]);
    assert_eq!(mesh.nodes.y, vec![0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0, 1.0]);
    assert_eq!(mesh.nodes.z, vec![0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0]);
    assert_eq!(mesh.nodes.x.len(), 8);
    assert_eq!(mesh.nodes.y.len(), 8);
    assert_eq!(mesh.nodes.z.len(), 8);
}

#[test]
fn node_counts_match_grid_formula() {
    for (cells, expected) in [
        ([1, 1, 1], 8usize),
        ([2, 1, 1], 12),
        ([1, 2, 1], 12),
        ([1, 1, 2], 12),
        ([2, 2, 2], 27),
        ([3, 2, 4], 60),
    ] {
        let params = HexParams {
            origin: [0.0, 0.0, 0.0],
            lengths: [1.0, 1.0, 1.0],
            cells,
        };
        let mesh = generate_hex_box(&params).unwrap();
        assert_eq!(mesh.nodes.x.len(), expected, "cells={cells:?}");
        assert_eq!(mesh.nodes.y.len(), expected, "cells={cells:?}");
        assert_eq!(mesh.nodes.z.len(), expected, "cells={cells:?}");
    }
}

#[test]
fn non_default_box_uses_documented_axis_index_and_coordinates() {
    let params = HexParams {
        origin: [1.0, -2.0, 0.5],
        lengths: [2.0, 3.0, 4.0],
        cells: [2, 1, 1],
    };
    // nx=2, ny=1, nz=1 -> h=(1,3,4), 12 nodes.
    // node(i,j,k) = (i*(ny+1)+j)*(nz+1)+k
    let mesh = generate_hex_box(&params).unwrap();
    assert_eq!(mesh.nodes.x.len(), 12);
    assert_eq!(mesh.nodes.y.len(), 12);
    assert_eq!(mesh.nodes.z.len(), 12);

    let nx = 2usize;
    let ny = 1usize;
    let nz = 1usize;
    let h = [1.0, 3.0, 4.0];
    for i in 0..=nx {
        for j in 0..=ny {
            for k in 0..=nz {
                let idx = (i * (ny + 1) + j) * (nz + 1) + k;
                assert_close(mesh.nodes.x[idx], 1.0 + i as f64 * h[0]);
                assert_close(mesh.nodes.y[idx], -2.0 + j as f64 * h[1]);
                assert_close(mesh.nodes.z[idx], 0.5 + k as f64 * h[2]);
            }
        }
    }
}
