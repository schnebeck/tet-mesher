# Using tet-mesher

This guide walks through a complete meshing run: adding the crate, describing the geometry, choosing edge lengths,
calling the mesher and reading what comes back. For what happens inside, see [algorithm.md](algorithm.md).

## Add the dependency

The crate is not on crates.io; add it as a git dependency:

```toml
[dependencies]
tet-mesher = { git = "https://github.com/schnebeck/tet-mesher" }
```

Pin a commit with `rev = "..."` if your build must be reproducible. The crate
itself pulls in one dependency, `robust`, for exact geometric predicates.

## Describe the geometry

The mesher reads an `Input`: one list of points and one or more shells over them.

```rust
use tet_mesher::{Input, Shell};

let points: Vec<[f64; 3]> = vec![/* x, y, z */];
let shell = Shell::new(0, vec![/* [a, b, c] triangles as indices into points */]);
let input = Input { points, shells: vec![shell] };
```

Each shell bounds one part, and its `part` number reappears on the tetrahedra of that part. A shell has to be

- **closed:** every edge belongs to exactly two triangles of the shell,
- **consistently oriented:** those two triangles run through the edge in opposite directions. Whether all normals
  point outward or all inward does not matter,
- **free of self-intersections** and of points with equal coordinates.

A shell may have any genus, so through holes are fine. A cavity that is completely enclosed by an
inner surface of the same shell is not kept free; it is filled with tetrahedra.

**Several parts.** Give each part its own shell over the same point list. Where two parts touch, both shells must
use the same points and the same triangles (in opposite orientation); the mesher then keeps that face identical in
both parts, and the tetrahedra meet node to node.

**Surface resolution.** The mesher keeps your surface triangles. It splits them where the boundary recovery needs
it, but it never coarsens, moves or remeshes them. Make the surface triangles about as long as the size field asks
for near the surface; a surface that is much coarser than the field gives flat tetrahedra at the boundary, a much
finer one simply gives small tetrahedra there.

**Walls.** Triangles whose projection onto the x-z plane has no area are walls; the inside test along y leaves
them out, and the recovery never flips them. A surface built from flat faces and walls, such as a cylinder whose
facets only nearly stand upright, can say which triangles are walls, one `Face` per triangle:

```rust
use tet_mesher::{Face, Shell};

let shell = Shell::new(0, triangles).with_faces(kinds); // kinds: Vec<Face>, one per triangle
```

The kinds then decide in place of the corners, and both halves of a split triangle keep the kind.

You can check a shell before meshing with `tet_mesher::closed(&shell)`, list its unpaired edges with
`open_edges(&shell)` and get its volume with `enclosed_volume(&points, &shell)` (positive for outward normals).

## Choose a size field

The size field tells the mesher how long the edges of the interior tetrahedra should be. For one length
everywhere, use `UniformSize`:

```rust
use tet_mesher::UniformSize;

let field = UniformSize::new(2.5);
```

For a graded mesh, implement the `SizeField` trait:

```rust
use tet_mesher::SizeField;

/// Fine near the origin, coarser further away.
struct Graded;

impl SizeField for Graded {
    fn size_at(&self, point: [f64; 3]) -> f64 {
        let distance = (point[0] * point[0] + point[1] * point[1] + point[2] * point[2]).sqrt();
        (0.5 + 0.3 * distance).min(5.0)
    }
    fn smallest(&self) -> f64 {
        0.5
    }
    fn largest(&self) -> f64 {
        5.0
    }
}
```

`smallest()` and `largest()` must be true bounds of `size_at()`: they set the cell sizes of internal search grids.
A field whose length grows by about half a unit per unit of distance, or slower, gives smooth transitions; jumps in the
field give jumps in the element size.

## Call the mesher

The usual call does both steps, tetrahedralization and quality improvement:

```rust
use tet_mesher::{mesh, Options};

let (result, report) = mesh(&input, &field, &Options::default())?;
println!("{report}");
```

`Options::point_limit` caps the input and interior points of each part (default 60 000); the points the surface
recovery adds come on top and have their own bound. The limit protects you from a field that is far too fine for
the geometry; raise it when you need larger meshes:

```rust
let options = Options { point_limit: 500_000 };
```

The two steps are also available on their own, for instance to look at the mesh before improvement:

```rust
use tet_mesher::{improve, tetrahedralize};

let mut result = tetrahedralize(&input, &field, &options)?;
let improvement = improve(&mut result);
println!("smallest dihedral angle {:.1} -> {:.1} degrees",
    improvement.before.smallest, improvement.after.smallest);
```

If you move points of the improved mesh yourself, for instance onto a true circle, leave the points of `fixed(&result)`
where they are and call `polish(&mut result)` afterwards; it runs the flips and the smoothing once more.

## Read the result

`Mesh` holds

- `points`: your input points with their original indices, followed by the interior points and the points the
  recovery and the improvement added,
- `blocks`: one `Block` per shell in the order of the shells, with its `part` number and its `tets`,
- `shells`: the shells as they are now; every triangle is a face of a tetrahedron of the block with the same index,
- `recovered` and `rounds`: what the boundary recovery needed.

Each tetrahedron `[a, b, c, d]` is linear with four corner nodes, ordered so that `shape::volume6` of its corners is
positive (the corners `a`, `b`, `c` turn counterclockwise seen from `d`). Convert to your solver's numbering by
adding the offset it expects; the example `gmsh` shows how a file in Gmsh format 2.2 is written.

The `Report` returned by `mesh()` sums up the run: point and tetrahedron counts, recovery points and rounds, and
an `Improvement` with the smallest dihedral angle and the counts below 1, 5 and 10 degrees before and after, plus
the number of splits, flips, smoothing moves and peeled tetrahedra.

The module `shape` offers `volume6`, `smallest_dihedral` and `mean_ratio` for your own quality checks.

## Typical errors

| Error | Usual cause | What helps |
|---|---|---|
| `OpenShell { shell }` | a gap, a duplicated triangle, a flipped triangle, or two parts that use different points on their common face | check with `open_edges`, merge duplicate points, orient all triangles alike |
| `BadTriangle { shell, triangle }` | an index past the end of `points` or a triangle with a repeated corner | fix the triangle list |
| `NonFinitePoint { point }` | NaN or infinity in a coordinate | fix the point |
| `SizeField` | `smallest()` or `largest()` is zero, negative, infinite, or smallest > largest | return true positive bounds |
| `FaceCount { shell }` | `with_faces` got more or fewer kinds than the shell has triangles | give one `Face` per triangle |
| `TooManyPoints { points, limit }` | the field is too fine for the size of the geometry | coarsen the field or raise `point_limit`; `points` tells how far over the limit the part is |
| `Triangulation` | self-intersecting shells, duplicate coordinates, or very poor surface triangles (long slivers whose diametral balls reach far across the part) | repair the surface, make its triangles better shaped and closer to the field size |

Set the environment variable `TET_MESHER_TRACE` to see on standard error what each stage did; after a failed
recovery it lists the triangles that could not be brought into the mesh.
