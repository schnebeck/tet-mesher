# Changelog

All notable changes of `tet-mesher`, newest first. The project follows
[Semantic Versioning](https://semver.org/).

## 0.2.0

- **Triangle kinds:** `Face` (bottom, top, wall) and `Shell::with_faces` let the caller say which triangles are
  walls, for surfaces whose facets only nearly stand upright. The kinds decide the inside test and the Lawson flips
  of the recovery, survive edge splits, and a wrong count is refused with `Error::FaceCount`.
- **Point limit per part:** `Options::point_limit` counts the input and interior points of each part; the points
  of the surface recovery have a bound of their own.
- **After moving points:** `fixed()` names the points that must stay and `polish()` runs the flips and the
  smoothing once more.

## 0.1.0

First release of the volume mesher that was developed for the bolted-joint program MCalc, as a library of its
own.

- **Input:** points and closed, consistently oriented triangle shells, one shell per part. Parts that touch share
  the points and triangles of their common face and get conforming meshes there.
- **Size field:** the `SizeField` trait sets the wished edge length at every point; `UniformSize` gives one length
  everywhere.
- **Tetrahedralisation:** interior points from an octree graded by the size field, Delaunay insertion in Morton
  order with exact predicates, recovery of the surface triangles by edge splits and Lawson flips, and a flood that
  keeps the tetrahedra inside each shell.
- **Quality improvement:** split of flat tetrahedra, flips (2-3 and edge removal) and smoothing of interior points,
  both accepted only when the smallest dihedral angle grows, and peeling of flat tetrahedra on free surfaces.
- **Report:** point and tetrahedron counts, recovery points and rounds, smallest dihedral angle and counts of bad
  tetrahedra before and after the improvement.
- **Checks and errors:** the input is checked before meshing (closed shells, valid triangles, finite points,
  size field bounds); every refusal is an `Error` variant, including a configurable point limit (default 60 000).
- **Examples:** `cube` prints counts and angles; `gmsh` writes a Gmsh mesh file in format 2.2 ASCII.
