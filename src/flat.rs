// tet-mesher - src/flat.rs
// Split of the flat tetrahedra on quadrilaterals of four points on a circle.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Four points on a plane and a circle, such as two edges straight above
//! each other, give the Delaunay mesh a tetrahedron without volume. Its two
//! crossing edges are the diagonals of a flat quadrilateral. A point where
//! they cross splits both diagonals in every tetrahedron and shell triangle
//! that holds them; the flat tetrahedron falls apart into pieces with a
//! repeated corner, which are dropped, and every other piece keeps its side.

use crate::shape::volume6;
use crate::volume::Mesh;

/// Mesh over the cube of the longest edge below which a tetrahedron is flat.
const FLAT: f64 = 1e-12;
/// Least share of a diagonal on either side of the crossing.
const INNER: f64 = 0.01;
/// Largest gap between the diagonals over their length.
const GAP: f64 = 1e-6;
/// Flat tetrahedra handled at most, so that a defect cannot spin.
const LIMIT: usize = 10_000;

fn minus(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn longest(corners: [[f64; 3]; 4]) -> f64 {
    let mut most: f64 = 0.0;
    for a in 0..4 {
        for b in a + 1..4 {
            let span = minus(corners[a], corners[b]);
            most = most.max(dot(span, span).sqrt());
        }
    }
    most
}

/// The crossing of the segments `a`-`b` and `c`-`d`, if both pass well
/// inside each other and come close.
fn crossing(a: [f64; 3], b: [f64; 3], c: [f64; 3], d: [f64; 3]) -> Option<[f64; 3]> {
    let u = minus(b, a);
    let v = minus(d, c);
    let w = minus(a, c);
    let (uu, uv, vv) = (dot(u, u), dot(u, v), dot(v, v));
    let (uw, vw) = (dot(u, w), dot(v, w));
    let denominator = uu * vv - uv * uv;
    if denominator <= 1e-12 * uu * vv {
        return None;
    }
    let s = (uv * vw - vv * uw) / denominator;
    let t = (uu * vw - uv * uw) / denominator;
    let inside = |share: f64| (INNER..=1.0 - INNER).contains(&share);
    if !inside(s) || !inside(t) {
        return None;
    }
    let on_first = [0, 1, 2].map(|axis| a[axis] + s * u[axis]);
    let on_second = [0, 1, 2].map(|axis| c[axis] + t * v[axis]);
    let gap = minus(on_first, on_second);
    if dot(gap, gap).sqrt() > GAP * uu.sqrt().max(vv.sqrt()) {
        return None;
    }
    Some([0, 1, 2].map(|axis| 0.5 * (on_first[axis] + on_second[axis])))
}

/// The two crossing diagonals of a flat tetrahedron and their crossing.
fn diagonals(mesh: &Mesh, tet: [usize; 4]) -> Option<([usize; 2], [usize; 2], [f64; 3])> {
    let pairs = [([0, 1], [2, 3]), ([0, 2], [1, 3]), ([0, 3], [1, 2])];
    for (first, second) in pairs {
        let [a, b] = first.map(|slot| tet[slot]);
        let [c, d] = second.map(|slot| tet[slot]);
        let point = |at: usize| mesh.points[at];
        if let Some(at) = crossing(point(a), point(b), point(c), point(d)) {
            return Some(([a, b], [c, d], at));
        }
    }
    None
}

/// Puts `middle` on the edge `a`-`b` in every tetrahedron and triangle.
fn split(mesh: &mut Mesh, [a, b]: [usize; 2], middle: usize) {
    for block in &mut mesh.blocks {
        let mut pieces = Vec::new();
        block.tets.retain(|tet| {
            if !(tet.contains(&a) && tet.contains(&b)) {
                return true;
            }
            for end in [a, b] {
                pieces.push(tet.map(|corner| if corner == end { middle } else { corner }));
            }
            false
        });
        block.tets.extend(pieces);
    }
    for shell in &mut mesh.shells {
        let mut triangles = Vec::new();
        let mut faces = Vec::new();
        for (at, triangle) in shell.triangles.iter().enumerate() {
            let kind = shell.faces.as_ref().map(|given| given[at]);
            if !(triangle.contains(&a) && triangle.contains(&b)) {
                triangles.push(*triangle);
                faces.extend(kind);
                continue;
            }
            for end in [a, b] {
                triangles.push(triangle.map(|corner| if corner == end { middle } else { corner }));
                faces.extend(kind);
            }
        }
        shell.triangles = triangles;
        if shell.faces.is_some() {
            shell.faces = Some(faces);
        }
    }
}

fn repeated(tet: &[usize; 4]) -> bool {
    (0..4).any(|a| (a + 1..4).any(|b| tet[a] == tet[b]))
}

fn first_flat(mesh: &Mesh) -> Option<[usize; 4]> {
    for block in &mesh.blocks {
        for tet in &block.tets {
            let corners = tet.map(|at| mesh.points[at]);
            if volume6(corners) <= FLAT * longest(corners).powi(3)
                && diagonals(mesh, *tet).is_some()
            {
                return Some(*tet);
            }
        }
    }
    None
}

/// Splits every flat tetrahedron at the crossing of its diagonals; returns
/// their number.
pub fn unflatten(mesh: &mut Mesh) -> usize {
    let mut count = 0;
    while count < LIMIT {
        let Some(tet) = first_flat(mesh) else {
            break;
        };
        let Some((first, second, at)) = diagonals(mesh, tet) else {
            break;
        };
        let middle = mesh.points.len();
        mesh.points.push(at);
        split(mesh, first, middle);
        split(mesh, second, middle);
        for block in &mut mesh.blocks {
            block.tets.retain(|tet| !repeated(tet));
        }
        count += 1;
    }
    count
}

#[cfg(test)]
#[path = "flat_tests.rs"]
mod tests;
