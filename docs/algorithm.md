# How tet-mesher builds a mesh

This page follows one call of `mesh()` from the input to the improved mesh. The numbers in it are the constants of
the source; the module that holds each stage is named in brackets.

`mesh()` runs two public steps: `tetrahedralize()` builds a valid mesh, `improve()` raises its quality. Both can
also be called on their own.

## 1. Input check (`input`)

Before any work the input is refused with an `Error` when

- it holds no shell (`NoShells`),
- a coordinate is not finite (`NonFinitePoint`),
- a triangle names a missing point or one point twice (`BadTriangle`),
- a shell is empty, not closed or not consistently oriented: every directed edge must be used exactly once, and its
  reverse exactly once (`OpenShell`),
- a shell gives triangle kinds (`Shell::with_faces`) for a different number of triangles than it has (`FaceCount`),
- the size field reports a smallest or largest length that is not positive and finite, or a smallest above the
  largest (`SizeField`).

Self-intersections are not detected; they lead to `Triangulation` later or to a wrong mesh.

## 2. One tetrahedralisation per part (`volume`, `work`)

Every shell is one part and gets a Delaunay tetrahedralisation of its own. Points that two shells share, such as
the points of a contact face, are inserted into both. A part's work keeps a table from its local point numbers to
the common numbering of the mesh: input points keep their numbers, interior and recovery points follow behind.

### 2.1 Inside test (`solid`)

A ray from a point in +y crosses the closed shell an odd number of times when the point lies inside. Wall
triangles never cross such a ray and are left out. A triangle is a wall when its projection onto the x-z plane has
no area, or when the caller gave it the kind `Face::Wall`; the others sit in the buckets
of a plan grid of at most 256 by 256 cells in x and z. The plan position is shifted by a tiny irrational amount so
the ray does not run through an edge of a triangulation on a regular grid.

### 2.2 Diametral balls (`balls`)

A surface triangle is a face of the Delaunay tetrahedralisation when no point lies inside its diametral ball, the
smallest ball through its three corners. The balls go into a hash grid with the cell size of half the largest
field length. A ball wider than four cells (a nearly straight triangle) is left out; the recovery deals with its
points instead.

### 2.3 Interior points (`seeds`)

An octree over the bounding cube of the part splits every cell whose edge is longer than the field length at its
centre, down to depth 14 and at most two million leaves. The leaves are visited from the largest to the smallest.
The centre of each leaf, moved by a fixed pseudo-random amount of up to 0.12 field lengths per axis so that no four
points share a sphere by construction, becomes an interior point when

- it lies inside the shell,
- it lies in no diametral ball of a surface triangle,
- no surface point is closer than 0.7 field lengths,
- no interior point taken so far is closer than 0.75 field lengths.

Two hash grids with the cell size of the smallest field length answer the distance questions. After the seeding
the input and interior points of the part are checked against the point limit (`TooManyPoints`).

### 2.4 Delaunay insertion (`delaunay`, `insert`)

The surface and interior points of the part are sorted along a Morton curve (21 bits per axis over the bounding
box of the part), so consecutive points lie near each other and the point location walks stay short.

The tetrahedralisation starts from one large tetrahedron around all points. Each point is inserted by
Bowyer-Watson:

1. A walk from the last created tetrahedron finds the tetrahedron that holds the point; it is bounded by the
   number of tetrahedra plus 1000 steps and then falls back to a scan of all tetrahedra.
2. The cavity grows from there across every face whose neighbour has the point strictly inside its circumsphere.
3. A boundary face of the cavity that the point does not see from inside (the point lies in its plane) adds the
   tetrahedron beyond it; at most 64 such widenings per point. So every new tetrahedron is positive.
4. The cavity is replaced by the fan of its boundary faces around the point.

Orientation and in-sphere tests use the exact adaptive predicates of the `robust` crate. A point that coincides
with an earlier point, a cavity that swallows a corner or a failed walk ends the run with `Triangulation`.

## 3. Boundary recovery (`recover`, `lawson`)

After the insertion some surface triangles are not yet faces of the tetrahedralisation. The recovery works in at
most 24 rounds:

1. **Lawson flips:** two shell triangles in one plane of constant y, neither of them a wall, whose quadrilateral
   is convex and whose fourth
   point lies inside the circle of the other three get the other diagonal. An edge is flipped only when every
   shell that holds it holds the same two triangles, so a common face of two parts stays identical. The outline of
   every flat region stays fixed, since its edges border triangles of another height. At most eight flips per edge
   on average.
2. **Edge splits:** for every shell triangle that is not a face of its part, its longest edge is split at the
   midpoint in every shell that holds the edge, and the midpoint is inserted into every part concerned. Smaller
   surface triangles have smaller diametral balls, which other points then do not reach (conforming Delaunay
   recovery).

The recovery succeeds when a round finds nothing to split. It fails with `Triangulation` when the added points
exceed the number of points before the recovery, or after 24 rounds. The point limit does not count the recovery
points; this bound keeps them in check. Both halves of a split triangle keep its kind.

## 4. Inside classification (`classify`)

Once every surface triangle is a face, the shell splits the tetrahedra into regions. A flood starts at all
tetrahedra that touch a corner of the enclosing tetrahedron and never crosses a shell face; it marks the outside.
Everything else is the part. A region that the flood cannot reach, such as a cavity enclosed by an inner surface of
the same shell, therefore counts as inside. The tetrahedra are handed out with a positive triple product of the
edges from the first corner.

## 5. Quality improvement (`improve`)

The improvement keeps every point of the shells in place and accepts a change only when it raises the smallest
dihedral angle of the tetrahedra concerned.

1. **Orientation:** every tetrahedron is put into the positive corner order.
2. **Flat tetrahedra** (`flat`): four points on one plane and circle, such as two edges straight above each other,
   can give a tetrahedron with a volume below 10^-12 times the cube of its longest edge. When its two diagonals
   cross well inside each other, a point at the crossing splits both diagonals in every tetrahedron and shell
   triangle that holds them; the pieces with a repeated corner are dropped. At most 10 000 such splits.
3. **Angles before:** the smallest dihedral angle and the counts below 1, 5 and 10 degrees are taken here.
4. **Flips and smoothing** in up to four rounds, until a round changes nothing:
   - **Flips** (`flip`): every tetrahedron with a dihedral angle below 20 degrees, worst first, tries to remove
     one of its edges (the ring of 3 to 7 tetrahedra around an inner edge becomes the best fan over a
     triangulation of the ring, which covers the 3-2 and 4-4 flips) and then the 2-3 flip at each of its faces.
     Every triangle of the fan keeps the turn of the ring, so a fan that folds over itself yields a negative
     tetrahedron. A flip must keep every tetrahedron positive and gain at least 0.001 degrees. Shell faces are never touched:
     a face on the shell has no partner tetrahedron and an edge on the shell has no closed ring. Up to three
     passes per part.
   - **Smoothing** (`smooth`): every interior point whose tetrahedra have a smallest angle below 30 degrees tries
     to move the full, half or quarter way towards the centre of its neighbours. The best position that keeps all
     its tetrahedra positive and gains at least 0.001 degrees is taken. Up to three passes per part.
5. **Peeling** (`peel`): a tetrahedron with a dihedral angle below 5 degrees whose two free faces (faces no other
   tetrahedron of any part holds) meet at an angle of at least 175 degrees lies flat on the surface. It is removed;
   its two inner faces become surface. The surface keeps its shape and the volume changes by the volume of the
   flat tetrahedron. When something was peeled, the flips run once more and every shell is rebuilt from the free
   faces of its part (`boundary`), so the shells stay the exact surface of the tetrahedra. Kept triangles keep
   their kind; the faces the peeling uncovers take the kind of their corners.
6. **Angles after:** the counts of step 3 again, now for the improved mesh.

## Properties that follow

- **Deterministic:** the jitter of the seeds is a fixed hash of the leaf number, and every place that iterates a
  hash map either sorts first or only asks yes/no questions. The same input gives the same mesh.
- **Single-threaded:** all stages run on the calling thread.
- **Conforming parts:** shared edges are split in every shell that holds them and shared points are inserted into
  every part, so the meshes of touching parts meet face to face.
- **Surface kept:** the input triangles are only split (recovery, flat tetrahedra), never coarsened or moved.

## Afterwards (`fixed`, `polish`)

A caller that moves points of the improved mesh, for instance onto a curved surface, can ask `fixed()` for the
points that belong to a shell and so must stay, and run `polish()` afterwards: the flips and the smoothing of
step 4 once more, without the splits and the peeling.

## Diagnostics

With the environment variable `TET_MESHER_TRACE` set, the stages write lines to standard error: seeding and
insertion times per part, each recovery round with its flips and splits, the surface triangles that could not be
recovered (by kind, smallest angle and circumradius over height) and the number of split flat tetrahedra.
