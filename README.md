# zoxide-mesh-generation

Standalone mesh generation subsystem for the zoxide CFD project.

Current MVP: regular hexahedral subdivision of a cube or rectangular box,
exported as TOML Face-Cell topology (OpenFOAM polyMesh style). The crate set is
independent of the Solver; all topology and geometry validation belongs to the
Solver, not to this repository.

## Workspace

- `crates/mesh-core`: plain Face-Cell data types and schema constants.
  - `MeshData`, `NodeCoords`, `BoundaryPatch`
  - `MESH_FORMAT = "zoxide-mesh"`, `MESH_SCHEMA_VERSION = 1`, `MESH_DIMENSION = 3`
- `crates/mesh-toml`: TOCTOU-free TOML Face-Cell reader/writer.
  - Parses TOML syntax/schema fields and checks `format`, `schema_version`, `dimension`.
  - Does not validate topology or geometry; raw arrays are preserved in `MeshData`.
- `crates/mesh-gen`: regular hexahedral cube/box generator, library API, and `mesh-gen` CLI.

Planning and decision documents are kept outside this repository and are ignored
by Git.

## Mesh conventions

### Grid parameters
- Regular box: origin `(ox, oy, oz)`, side lengths `(lx, ly, lz)`, cell counts `(nx, ny, nz)`.
- Defaults: origin `(0, 0, 0)`, lengths `(1, 1, 1)`, cells `(4, 4, 4)`.
- Uniform spacing per axis: `hx = lx / nx`, etc.

### Indexing
- Node id: `node(i, j, k) = (i * (ny + 1) + j) * (nz + 1) + k`.
- Node coordinates: `x = ox + i * hx`, `y = oy + j * hy`, `z = oz + k * hz`.
- Cell id: `cell(i, j, k) = (i * ny + j) * nz + k`.

### Face and patch ordering
- Internal faces are emitted first in x, y, z order, each in lexicographic
  `i, j, k` order; owner is the lower cell id and neighbour the higher cell id.
- Boundary faces follow in the fixed patch order:
  `left, right, bottom, top, back, front` (contiguous ranges).
- Face node order follows the right-hand rule: internal normals point from owner
  to neighbour; boundary normals point outward.
- `other` is reserved as the CaseConfig catch-all and is not a mesh patch name.
- All face arrays are flat `u32` index arrays; `face_offsets` is CSR with length
  `n_faces + 1`.

## TOML Face-Cell schema

```toml
format = "zoxide-mesh"
schema_version = 1
dimension = 3

[nodes]
x = [ ... ]
y = [ ... ]
z = [ ... ]

[faces]
offsets = [0, 4, 8, ...]
nodes = [ ... ]          # 4 node ids per quad in this MVP

[owner]
labels = [ ... ]         # length n_faces

[neighbour]
labels = [ ... ]         # length n_internal_faces

[[boundaries]]
name = "left"
start_face = 12
n_faces = 4
```

The reader is strict about TOML syntax and schema fields (unknown/missing fields
and wrong types are rejected), but intentionally accepts topologically invalid
raw data so the Solver can own validation.

## Library usage

```rust
use mesh_gen::{generate_hex_box, HexParams};
use mesh_toml::write_mesh_toml_str;

let params = HexParams {
    origin: [0.0, 0.0, 0.0],
    lengths: [1.0, 1.0, 1.0],
    cells: [2, 2, 2],
};
let mesh = generate_hex_box(&params).expect("valid parameters");
let text = write_mesh_toml_str(&mesh).expect("serialize mesh");
```

Generated meshes can be written to / read from files with
`write_mesh_toml_file` and `read_mesh_toml_file`.

## CLI

```bash
# Default unit cube 4x4x4 at origin, write mesh.toml
cargo run -p mesh-gen -- --output mesh.toml

# Explicit box/cells
cargo run -p mesh-gen -- --nx 2 --ny 2 --nz 2 --lx 1 --ly 1 --lz 1 --output mesh.toml

# Uniform cell count shorthand with non-default origin
cargo run -p mesh-gen -- --n 3 --ox 1 --oy -2 --oz 0.5 --output mesh.toml
```

- `--output <path>` is required.
- `--n N` sets all three cell counts; it cannot be combined with `--nx`/`--ny`/`--nz`.
- Supported flags: `--nx --ny --nz --lx --ly --lz --ox --oy --oz --n --output`.
- Invalid parameters, unknown flags, missing values, and I/O errors return a
  non-zero exit code with an `error: ...` message on stderr.

## Toolchain and build (Windows + MSYS2 UCRT64)

The workspace pins `stable-x86_64-pc-windows-msvc` so `cargo llvm-cov` works;
the locally installed GNU target lacks `profiler_builtins`. Run from an MSYS2
UCRT64 terminal (ensure `cargo`, `rustc`, and `gcc` are on `PATH`):

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
cargo llvm-cov --workspace --all-targets --summary-only
```

Current status: T0–T5 complete.

- 47 tests passing across the workspace.
- Line coverage: 100% (415/415 lines); function coverage: 100%.
- `cargo fmt --check` and `cargo clippy -- -D warnings` pass.
