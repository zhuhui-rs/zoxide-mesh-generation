# zoxide-mesh-generation

Standalone mesh generation subsystem for the zoxide CFD project.

Current MVP: regular hexahedral subdivision of a cube, written as TOML Face-Cell topology (OpenFOAM polyMesh style).

- [mesh-generation-plan.md](mesh-generation-plan.md) — current simplified MVP plan (cube regular hex).
- [mesh-generation-plan-advanced-archive.md](mesh-generation-plan-advanced-archive.md) — archived earlier plan (Delaunay/CDT/type-level etc.), not current MVP.

Independent from the solver; only consumes/produces validated mesh data (`ValidatedMesh` / `mesh.toml`).
