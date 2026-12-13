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

## What it expects, and where it stops

`tet-mesher` does one job and expects a clean input for it:

- **The surface is the user's.** Each shell must be closed, consistently oriented and free of self-intersections,
  without duplicate points. The mesher checks closure and orientation; it does not repair or detect
  self-intersections.
- **The surface is kept.** Input triangles are split where needed, never coarsened or moved. Surface triangles
  about as long as the field asks for give the best elements.
- **Linear tetrahedra.** Four-node elements on the given straight-sided triangles. Curved geometry is represented
  by the triangulation you pass in; mid-side nodes for quadratic elements are up to the caller.
- **Through holes yes, enclosed cavities no.** A shell may have any genus; a void sealed inside the same shell is
  filled with tetrahedra.
- **Point limit.** A configurable limit (default 60 000 input and interior points per part) stops runs whose
  field is far too fine for the geometry.
- **Up is y.** The inside test casts rays along y, and triangles parallel to y count as walls. A caller that knows
  better, for nearly upright facets, passes the kind of each triangle with `Shell::with_faces`.
- **Single-threaded.** Each run uses the calling thread; separate runs can go in parallel threads.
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

- [docs/howto.md](docs/howto.md): input, size fields, calling the mesher, reading the result, typical errors
- [docs/algorithm.md](docs/algorithm.md): the pipeline stage by stage, with its constants
- [examples/cube.rs](examples/cube.rs): `cargo run --example cube -- 0.1` meshes a unit cube and prints counts and
  angles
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
