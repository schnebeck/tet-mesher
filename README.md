# tet-mesher

**English** · [Deutsch](README.de.md)

> **tet-mesher** – fills closed triangle surfaces with tetrahedra, graded by a size field, in pure Rust

`tet-mesher` turns a closed triangle surface into a volume mesh of linear tetrahedra, ready for a finite element
solver. You hand it the points and triangles of one or more parts and a function that says how long the edges
should be where; it returns the tetrahedra of every part, with matching nodes wherever two parts touch, and a short
report on the mesh quality.

It was developed as the volume mesher of the bolted-joint program MCalc, where it meshes stacks of plates, bolts and
washers with fine elements around the bolts and coarse ones far away. The library contains the generic core of
that mesher, free of anything joint-specific.

## Try it without writing code

The crate ships a command line program, `tet-mesh`, that reads surfaces from common files, writes meshes for
CalculiX, Abaqus and Gmsh, and checks surfaces and meshes, including meshes made by other tools. With a Rust
toolchain installed:

```bash
cargo install --git https://github.com/schnebeck/tet-mesher --bin tet-mesh
# or inside a clone: cargo build --release, then use target/release/tet-mesh
```

Two sample surfaces come with the repository, a cube with 10 mm edges (`data/cube.stl`) and a cylinder with a
through hole (`data/tube.off`):

```bash
# 2 mm tetrahedra, a CalculiX/Abaqus deck and a Gmsh file, checked right after meshing
tet-mesh mesh data/cube.stl -o cube.inp -o cube.msh --size 2 --check

# quadratic C3D10 elements, 2 mm in general, 0.8 mm at a point on the top edge, growing outward
tet-mesh mesh data/tube.off -o tube.inp --size 2 --refine 10,0,20,0.8 --quadratic

# check a mesh against the surface it was made from, or any surface or mesh on its own
tet-mesh check cube.inp --surface data/cube.stl
tet-mesh check other-tool.msh
tet-mesh check part.stl
```

`tet-mesh help` lists every option. The program prints the quality report of the mesher (point and element counts,
smallest dihedral angle before and after the improvement) and exits with 1 when meshing fails or a check finds an
error, with 2 for a wrong command line or an unreadable file.

| | reads | writes |
|---|---|---|
| surfaces | STL (ASCII and binary; every ASCII `solid` is one part), OFF | |
| meshes | CalculiX/Abaqus `.inp` (`*NODE`, `*ELEMENT` of the types C3D4* and C3D10*), Gmsh `.msh` 2.2 and 4.1 ASCII | `.inp` with C3D4 or C3D10, one element set per part; Gmsh `.msh` 2.2 ASCII with surface triangles |

Several surface files give several parts; points with equal coordinates are merged, so parts that share a face
with identical triangles get matching nodes there. Quadratic elements get their mid-side nodes on the straight
edges, shared between neighbouring elements and parts.

### The checks

The same checks are available in the library (`tet_mesher::check`, with `Checks` to pick them) and on the command
line:

- **surfaces and boundaries:** degenerate triangles, open and non-manifold edges, inconsistent orientation,
  self-intersections within a shell and penetrations between shells (touching shells count as contact, not as
  error), duplicate nodes;
- **tetrahedra:** inverted and degenerate elements (exact sign of the volume, smallest dihedral angle below a
  limit, 0.1 degrees by default), faces shared by more than two elements, folded faces where two neighbours lie on
  the same side, and angle sums around interior edges that differ from 360 degrees, which reveals overlapping
  elements even when every face looks right;
- **against the surface the mesh was made from:** every boundary face lies on the surface and every part of the
  surface is covered, and boundary area and volume agree with it; overlapping elements show up as excess volume.

Intersections and orientations are decided with exact predicates. Faces and edges are matched by sorting, nodes
by hashing, and triangle pairs come from a uniform grid, so the cost grows about linearly with the mesh. On a cube
of 894 000 tetrahedra (`cargo run --release --example cube -- 0.02`) meshing took 65 s, all checks 3.6 s (5.5 % of
the meshing time) and the quick checks (`Checks::quick()`, `--quick`) 1.4 s (2.1 %), on one thread of a four-core
desktop machine.

## What it does

- **Several parts in one run:** one closed shell per part. Parts that share a face get identical triangles and
  nodes on it, so contact pairs or bonded interfaces line up node to node.
- **Graded meshes:** the `SizeField` trait sets the wished edge length at every point; `UniformSize` covers the
  simple case. Interior points come from an octree that follows the field.
- **Robust Delaunay core:** Bowyer-Watson insertion in Morton order with exact adaptive predicates; the input
  surface is recovered by Lawson flips and edge splits, so the faces of the tetrahedra cover every input triangle
  exactly.
- **Quality improvement:** flat tetrahedra are split, bad ones are flipped (2-3 flips and edge removal), interior
  points are smoothed, and slivers lying flat on free surfaces are peeled off. Every change must raise the smallest
  dihedral angle, so the improvement never makes the worst element worse.
- **Clear outcome:** a `Report` with point and element counts and the smallest dihedral angle before and after;
  bad input is refused with a named `Error` before any work starts.
- **Deterministic and lean:** the same input always gives the same mesh. The only dependency is `robust`.
- **Files and checks:** readers for STL, OFF, `.inp` and `.msh`, writers for `.inp` and `.msh` (linear or
  quadratic), and a validator for surfaces and tetrahedral meshes, all usable from the library and from the
  command line program `tet-mesh`.

## What it expects, and where it stops

`tet-mesher` does one job and expects a clean input for it:

- **The surface is the user's.** Each shell must be closed, consistently oriented and free of self-intersections,
  without duplicate points. The mesher checks closure and orientation; it does not repair or detect
  self-intersections.
- **The surface is kept.** Input triangles are split where needed, never coarsened or moved. Surface triangles
  about as long as the field asks for give the best elements.
- **Linear tetrahedra.** Four-node elements on the given straight-sided triangles. Curved geometry is represented
  by the triangulation you pass in. The writers can add mid-side nodes for quadratic elements, at the midpoints of
  the straight edges; moving them onto a curved surface is up to the caller.
- **Through holes yes, enclosed cavities no.** A shell may have any genus; a void sealed inside the same shell is
  filled with tetrahedra.
- **Point limit.** A configurable limit (default 60 000 input and interior points per part) stops runs whose
  field is far too fine for the geometry.
- **Up is y.** The inside test casts rays along y, and triangles parallel to y count as walls. A caller that knows
  better, for nearly upright facets, passes the kind of each triangle with `Shell::with_faces`.
- **Single-threaded.** Each run uses the calling thread; separate runs can go in parallel threads.
- **Curved faces from CAD exports.** A cylinder exported as strips of rectangles, each split into two triangles,
  puts four corners of neighbouring triangles on one circle. The surface recovery then keeps splitting and gives up
  (`Triangulation`). Surfaces whose rings of points are turned against each other, like `data/tube.off`, or
  surfaces remeshed with near-equilateral triangles mesh well.
- **Limits of the checks.** Contact and penetration between shells are told apart one triangle pair at a time:
  shells that cross exactly along their common edges or corners are not seen, and a crossing that runs exactly
  along the edges of one shell counts as contact; the volume comparison against a reference surface still catches
  these. The comparison with a reference uses a distance tolerance (relative 1e-9 of the box diagonal) because the
  midpoints of split surface edges are rounded.
- **No angle guarantee.** The improvement raises the smallest dihedral angle as far as its flips and moves allow;
  it promises no fixed lower bound.

## Usage

```toml
[dependencies]
tet-mesher = { git = "https://github.com/schnebeck/tet-mesher" }
```

```rust
use tet_mesher::{mesh, Input, Options, Shell, UniformSize};

fn main() -> Result<(), tet_mesher::Error> {
    // A unit cube: eight corners, two triangles per side, normals outward.
    let points = vec![
        [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0], [1.0, 0.0, 1.0], [1.0, 1.0, 1.0], [0.0, 1.0, 1.0],
    ];
    let triangles = vec![
        [0, 2, 1], [0, 3, 2], [4, 5, 6], [4, 6, 7], [0, 1, 5], [0, 5, 4],
        [2, 3, 7], [2, 7, 6], [1, 2, 6], [1, 6, 5], [0, 4, 7], [0, 7, 3],
    ];
    let input = Input { points, shells: vec![Shell::new(0, triangles)] };

    let (result, report) = mesh(&input, &UniformSize::new(0.25), &Options::default())?;
    println!("{report}");
    let volume: f64 = result.blocks[0]
        .tets
        .iter()
        .map(|tet| tet_mesher::shape::volume6(tet.map(|at| result.points[at])) / 6.0)
        .sum();
    println!("meshed volume {volume:.6}");
    Ok(())
}
```

## Documentation and examples

- [docs/howto.md](docs/howto.md): the command line program, input, size fields, calling the mesher, reading the
  result, checking a mesh, file formats, typical errors
- [docs/algorithm.md](docs/algorithm.md): the pipeline stage by stage, with its constants
- [examples/cube.rs](examples/cube.rs): `cargo run --example cube -- 0.1` meshes a unit cube, prints counts and
  angles and times the checks against the meshing
- [data/](data): the sample surfaces `cube.stl` and `tube.off`
- [examples/gmsh.rs](examples/gmsh.rs): `cargo run --example gmsh -- boxes.msh` meshes two touching boxes and writes
  a Gmsh file (format 2.2, ASCII)
- [CHANGELOG.md](CHANGELOG.md)

## Development

```bash
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

Setting `TET_MESHER_TRACE` makes the mesher describe each stage on standard error.

## License

Copyright (C) 2026 Thorsten Schnebeck.

`tet-mesher` is free software under the GNU General Public License, version 3 or later
(`GPL-3.0-or-later`). The full text is in [COPYING](COPYING) and [LICENSES/GPL-3.0-or-later.txt](LICENSES/GPL-3.0-or-later.txt).
There is no warranty, to the extent permitted by law.
