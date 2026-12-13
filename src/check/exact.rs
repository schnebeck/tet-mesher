// tet-mesher - src/check/exact.rs
// Exact intersection tests of segments and triangles.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! All decisions rest on the signs of the adaptive exact predicates
//! orient3d and orient2d, so they are exact for the given coordinates.
//! Segments and triangles are closed: touching counts as intersecting.
//! Coplanar cases are decided in the coordinate plane that drops the axis
//! of the largest normal component; that projection keeps every incidence
//! of points in the common plane.

use robust::{orient2d, Coord};

use crate::delaunay::orient;

type P = [f64; 3];

/// Sign of the orientation of `d` against the plane of a, b, c.
pub fn side(a: P, b: P, c: P, d: P) -> i8 {
    sign(orient(a, b, c, d))
}

fn sign(value: f64) -> i8 {
    if value > 0.0 {
        1
    } else if value < 0.0 {
        -1
    } else {
        0
    }
}

/// The axis to drop when projecting the plane of the triangle.
pub fn drop_axis(a: P, b: P, c: P) -> usize {
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let normal = [
        (u[1] * v[2] - u[2] * v[1]).abs(),
        (u[2] * v[0] - u[0] * v[2]).abs(),
        (u[0] * v[1] - u[1] * v[0]).abs(),
    ];
    if normal[0] >= normal[1] && normal[0] >= normal[2] {
        0
    } else if normal[1] >= normal[2] {
        1
    } else {
        2
    }
}

/// The point projected by dropping the axis.
pub fn flat(point: P, axis: usize) -> Coord<f64> {
    let [x, y] = [(axis + 1) % 3, (axis + 2) % 3];
    Coord {
        x: point[x],
        y: point[y],
    }
}

/// Sign of the turn a, b, c in the plane.
pub fn turn(a: Coord<f64>, b: Coord<f64>, c: Coord<f64>) -> i8 {
    sign(orient2d(a, b, c))
}

fn mixed(signs: [i8; 3]) -> bool {
    signs.contains(&1) && signs.contains(&-1)
}

fn within(p: Coord<f64>, a: Coord<f64>, b: Coord<f64>) -> bool {
    p.x >= a.x.min(b.x) && p.x <= a.x.max(b.x) && p.y >= a.y.min(b.y) && p.y <= a.y.max(b.y)
}

/// Whether the closed segments p-q and r-s of the plane meet.
pub fn segments_meet(p: Coord<f64>, q: Coord<f64>, r: Coord<f64>, s: Coord<f64>) -> bool {
    let [d1, d2] = [turn(r, s, p), turn(r, s, q)];
    let [d3, d4] = [turn(p, q, r), turn(p, q, s)];
    if d1 * d2 < 0 && d3 * d4 < 0 {
        return true;
    }
    (d1 == 0 && within(p, r, s))
        || (d2 == 0 && within(q, r, s))
        || (d3 == 0 && within(r, p, q))
        || (d4 == 0 && within(s, p, q))
}

/// Whether the point of the plane lies in the closed triangle a, b, c.
pub fn inside_flat(p: Coord<f64>, a: Coord<f64>, b: Coord<f64>, c: Coord<f64>) -> bool {
    !mixed([turn(a, b, p), turn(b, c, p), turn(c, a, p)])
}

fn segment_meets_flat_triangle(p: P, q: P, t: [P; 3]) -> bool {
    let axis = drop_axis(t[0], t[1], t[2]);
    let [p, q] = [flat(p, axis), flat(q, axis)];
    let [a, b, c] = t.map(|corner| flat(corner, axis));
    inside_flat(p, a, b, c)
        || inside_flat(q, a, b, c)
        || segments_meet(p, q, a, b)
        || segments_meet(p, q, b, c)
        || segments_meet(p, q, c, a)
}

/// Whether the closed segment p-q meets the closed, non-degenerate triangle.
pub fn segment_meets_triangle(p: P, q: P, t: [P; 3]) -> bool {
    let [a, b, c] = t;
    let [sp, sq] = [side(a, b, c, p), side(a, b, c, q)];
    if sp * sq > 0 {
        return false;
    }
    if sp == 0 && sq == 0 {
        return segment_meets_flat_triangle(p, q, t);
    }
    !mixed([side(p, q, a, b), side(p, q, b, c), side(p, q, c, a)])
}

/// Whether the closed triangles meet anywhere; both non-degenerate.
pub fn triangles_meet(s: [P; 3], t: [P; 3]) -> bool {
    let edges = [[0, 1], [1, 2], [2, 0]];
    let hits = |from: &[P; 3], into: [P; 3]| {
        edges
            .iter()
            .any(|[i, j]| segment_meets_triangle(from[*i], from[*j], into))
    };
    hits(&s, t) || hits(&t, s)
}

/// Whether the corners of the triangle lie on a line.
pub fn collinear(t: [P; 3]) -> bool {
    let axes = [0, 1, 2];
    axes.iter().all(|axis| {
        let [a, b, c] = t.map(|corner| flat(corner, *axis));
        turn(a, b, c) == 0
    })
}

/// Whether two coplanar, non-degenerate triangles share interior points.
/// They do not when an edge line of one has the other triangle on its
/// closed outer side, the separating axis test for convex polygons.
pub fn interiors_overlap(s: [P; 3], t: [P; 3]) -> bool {
    let axis = drop_axis(s[0], s[1], s[2]);
    let [s, t] = [s, t].map(|x| x.map(|corner| flat(corner, axis)));
    let separates = |x: [Coord<f64>; 3], y: [Coord<f64>; 3]| {
        (0..3).any(|at| {
            let [p, q, r] = [x[at], x[(at + 1) % 3], x[(at + 2) % 3]];
            let inner = turn(p, q, r);
            y.iter().all(|corner| turn(p, q, *corner) * inner <= 0)
        })
    };
    !separates(s, t) && !separates(t, s)
}
