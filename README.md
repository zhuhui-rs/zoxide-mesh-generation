# zoxide-mesh-generation

Standalone mesh generation subsystem for the zoxide CFD project.

Current MVP: regular hexahedral subdivision of a cube, written as TOML Face-Cell topology (OpenFOAM polyMesh style).

- Mesh data types and TOML Face-Cell I/O: `mesh-core`, `mesh-toml`.
- Cube regular hex generator: `mesh-gen` (independent of the solver).
- Validation of topology and geometry belongs to the Solver, not this repository.

Planning and decision documents are intentionally kept outside this repository and are ignored by Git.

Status: initial project setup.
