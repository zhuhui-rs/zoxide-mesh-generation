# zoxide-mesh-generation

Standalone mesh generation subsystem for the zoxide CFD project.

Current MVP: regular hexahedral subdivision of a cube/box written as TOML
Face-Cell topology (OpenFOAM polyMesh style).

## Workspace

- `crates/mesh-core`: plain Face-Cell mesh data types (`MeshData`, coordinates, patches).
- `crates/mesh-toml`: TOML Face-Cell reader/writer.
- `crates/mesh-gen`: regular hexahedral cube/box mesh generator and CLI.

Validation of mesh topology and geometry belongs to the Solver, not this repository.

Planning and decision documents are kept outside this repository and are ignored by Git.

## Toolchain and build (Windows + MSYS2 UCRT64)

The workspace pins the Rust MSVC toolchain (`stable-x86_64-pc-windows-msvc`) so
that `cargo llvm-cov` works. The locally installed GNU toolchain's Windows-GNU std
lacks `profiler_builtins`, so coverage instrumentation fails with that target.

Run commands from an MSYS2 UCRT64 terminal (ensure `cargo`, `rustc`, and `gcc`
are on `PATH`):

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
cargo llvm-cov --workspace --all-targets --summary-only
```

Line coverage target: >= 98%.

## CLI

```bash
# Default unit cube 4x4x4 at origin, write mesh.toml
cargo run -p mesh-gen -- --output mesh.toml

# Explicit box/cells
cargo run -p mesh-gen -- --nx 2 --ny 2 --nz 2 --lx 1 --ly 1 --lz 1 --output mesh.toml

# Uniform cell count shorthand
cargo run -p mesh-gen -- --n 3 --ox 1 --oy -2 --oz 0.5 --output mesh.toml
```

- `--output <path>` is required.
- `--n N` sets all three cell counts; it cannot be combined with `--nx`/`--ny`/`--nz`.
- Defaults: origin `(0,0,0)`, lengths `(1,1,1)`, cells `(4,4,4)`.

Status: T5 regular hex mesh generator, TOML reader/writer, and CLI export complete.
