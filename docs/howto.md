# Using tet-mesher

This guide starts with the command line program for meshing and checking without code, then walks through a
complete meshing run in Rust: adding the crate, describing the geometry, choosing edge lengths, calling the mesher,
reading what comes back, checking the mesh and reading and writing files. For what happens inside, see [algorithm.md](algorithm.md).

## Without code: the command line program

`tet-mesh` covers the common path from a surface file to a mesh file:

```bash
cargo install --git https://github.com/schnebeck/tet-mesher --bin tet-mesh
tet-mesh mesh part.stl -o part.inp --size 2.5
```

- **Input:** one or more `.stl` (ASCII or binary) or `.off` files. Every shell becomes a part: a binary STL or
  OFF file is one shell, an ASCII STL file has one shell per `solid`. Corners with bitwise equal coordinates are
  merged, within and across files; nearly equal ones are not, `tet-mesh check` reports them as duplicate nodes.
- **Edge length:** `--size L` everywhere; without it a twentieth of the box diagonal. `--refine x,y,z,s` asks for
  the length `s` at a point; the length grows by `--growth` (default 0.3) per unit of distance until it reaches
  `--size`. The option may be repeated. The surface triangles are kept, so make them about as long as the field
  asks for near the surface.
- **Output:** `-o file.inp` writes `*NODE` (node set `NALL`) and one `*ELEMENT` block per part with the element
  set `PART1`, `PART2`, ...; `-o file.msh` writes Gmsh format 2.2 ASCII with the surface triangles and the
  tetrahedra, both tagged with the part number plus one. `--quadratic` writes C3D10 (Gmsh type 11) with mid-side
  nodes on the straight edges. Nodes no element uses are left out and the rest numbered from 1.
- **Larger meshes:** `--point-limit N` raises the limit of input and interior points per part (default 60 000).
- **Check right away:** `--check` runs every check on the new mesh against its surface.

`tet-mesh check FILE` validates one file. A surface (`.stl`, `.off`) gets the surface checks; a mesh (`.inp`,
`.msh`) gets the element checks and the surface checks on the boundary of every part, and with
`--surface FILE` (repeatable) the comparison with the surface the mesh was made from. `--quick` keeps to the cheap
checks, `--skip NAME` leaves one out (`edges`, `intersections`, `elements`, `duplicates`, `faces`, `angles`,
`reference`), `--min-angle` sets the dihedral angle in degrees below which a tetrahedron counts as degenerate.

```text
$ tet-mesh check cube.inp --surface data/cube.stl
cube.inp:
  1320 tetrahedra in 1 parts, 383 nodes, 0 of them no corner
  smallest dihedral angle 20.03 deg; below 1/5/10 deg: 0/0/0
  volume 1.000000000e3
  boundary area: mesh 6.000000000e2, reference 6.000000000e2, relative difference 0.00e0
  volume: mesh 1.000000000e3, reference 1.000000000e3, relative difference 4.32e-15
passed (0.011 s)
```

Every kind of error is listed with its count and up to ten examples (`--listed N`), naming the node and element
numbers of the file. The exit code is 0 when everything passed, 1 when a check found errors or meshing failed, 2
for a wrong command line or an unreadable file.

The meshes of other tools are read as they are: from `.inp` the `*NODE` and `*ELEMENT` blocks (types starting with
C3D4 or C3D10, the first four nodes as corners; other element types are counted and left out, `*INCLUDE` is
refused), from `.msh` 2.2 and 4.1 ASCII the elements of type 4 and 11. The part of an element is its `ELSET` in an
input deck, its physical group in Gmsh 2.2 and its volume entity in Gmsh 4.1.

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

## Check a mesh

The validator takes a mesh of the mesher, a mesh read from a file, or a surface:

```rust
use tet_mesher::check::{validate, validate_mesh, validate_surface, Checks};
use tet_mesher::formats::{read_surface, read_tets};

let report = validate_mesh(&result, &Checks::default());   // against its own shells
assert!(report.passed(), "{report}");

let other = read_tets(std::path::Path::new("other.msh"))?;
let surface = read_surface(std::path::Path::new("part.stl"))?;
let report = validate(&other, Some(&surface), &Checks::quick());
println!("{report}");
```

`Checks` switches every check on or off and holds the limits: `min_angle` (degrees, default 0.1), `tolerance`
(distance tolerance relative to the box diagonal, default 1e-9), `volume_tolerance` (relative, default 1e-6) and
`listed` (examples per kind). `Checks::default()` runs everything, `Checks::quick()` only the checks that look at
single elements, faces, edges and nodes, `Checks::none()` is a start for picking single ones. The `Report` holds
one `Finding` per kind of error with its count and examples, notes with the figures of the mesh, and the seconds
the checks took; `report.count(Kind::FoldedFace)` asks for one kind.

What the kinds mean:

| Kind | Found when |
|---|---|
| `DegenerateTriangle` | a triangle repeats a corner or has its corners on one line |
| `OpenEdge`, `NonManifoldEdge` | a surface edge belongs to one, or to more than two, triangles of its shell |
| `Orientation` | two triangles run through their common edge in the same direction |
| `SelfIntersection` | two triangles of one shell meet beyond their common corners or edge |
| `Penetration` | triangles of two shells cross, or overlap coplanar with the same normal |
| `InvertedTet`, `DegenerateTet` | negative volume; zero volume or smallest dihedral angle below `min_angle` |
| `DuplicateNode` | two used nodes are at most the tolerance apart |
| `OverfullFace`, `FoldedFace` | a face of more than two tetrahedra; two tetrahedra on the same side of their face |
| `EdgeAngle` | the dihedral angles around an interior edge do not add up to 360 degrees |
| `OffSurface`, `Uncovered`, `Mismatch` | boundary faces off the reference, reference not covered, area or volume differ |

The cost grows about linearly with the mesh; on 894 000 tetrahedra all checks took 5.5 % of the meshing time, the
quick ones 2.1 %. The boundary checks look at the boundary faces only, so the volume checks dominate.

## Read and write files

`tet_mesher::formats` holds the readers and writers of the command line program: `read_surface` (STL, OFF),
`read_tets` (`.inp`, `.msh`), the same from text with `parse_stl`, `parse_off`, `parse_inp`, `parse_msh`, and
`write_inp(&mesh, quadratic)` and `write_msh(&mesh, quadratic)`, which return the file text. A `Surface` turns into
the mesher input with `to_input()`; `Surface::merge` joins several, merging equal points. Read errors are a
`FormatError` with the line number.

## Typical errors

| Error | Usual cause | What helps |
|---|---|---|
| `OpenShell { shell }` | a gap, a duplicated triangle, a flipped triangle, or two parts that use different points on their common face | check with `open_edges`, merge duplicate points, orient all triangles alike |
| `BadTriangle { shell, triangle }` | an index past the end of `points` or a triangle with a repeated corner | fix the triangle list |
| `NonFinitePoint { point }` | NaN or infinity in a coordinate | fix the point |
| `SizeField` | `smallest()` or `largest()` is zero, negative, infinite, or smallest > largest | return true positive bounds |
| `FaceCount { shell }` | `with_faces` got more or fewer kinds than the shell has triangles | give one `Face` per triangle |
| `TooManyPoints { points, limit }` | the field is too fine for the size of the geometry | coarsen the field or raise `point_limit`; `points` tells how far over the limit the part is |
| `Triangulation` | self-intersecting shells, duplicate coordinates, very poor surface triangles (long slivers whose diametral balls reach far across the part), or curved faces split into rectangles whose four corners lie on one circle | run `tet-mesh check` on the surface, repair it, make its triangles better shaped and closer to the field size, turn neighbouring rings of points against each other |

Set the environment variable `TET_MESHER_TRACE` to see on standard error what each stage did; after a failed
recovery it lists the triangles that could not be brought into the mesh.
