# zoxide-mesh-generation

Standalone mesh generation subsystem for the zoxide CFD project.

- Mesh format: TOML Face-Cell topology (OpenFOAM polyMesh style, arbitrary polyhedra).
- Shared validated mesh types, typestate builder, exact predicates and self-written cube mesh generator.
- Independent from the solver; only consumes/produces validated mesh data.

Design and implementation plan:

- [mesh-generation-plan.md](mesh-generation-plan.md)

Status: initial repository setup / planning phase.
