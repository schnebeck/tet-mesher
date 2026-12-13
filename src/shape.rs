// tet-mesher - src/shape.rs
// Shape measures of a tetrahedron: signed volume, mean ratio, smallest dihedral angle.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Shape measures of a tetrahedron: signed volume, mean ratio and the
//! smallest dihedral angle.

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Six times the signed volume; positive when the first three corners turn
/// counterclockwise seen from the fourth.
pub fn volume6(p: [[f64; 3]; 4]) -> f64 {
    dot(sub(p[1], p[0]), cross(sub(p[2], p[0]), sub(p[3], p[0])))
}

/// Mean ratio between 0 for a flat and 1 for a regular tetrahedron; negative
/// for an inverted one.
pub fn mean_ratio(p: [[f64; 3]; 4]) -> f64 {
    let six = volume6(p);
    let mut squares = 0.0;
    for a in 0..4 {
        for b in a + 1..4 {
            let edge = sub(p[b], p[a]);
            squares += dot(edge, edge);
        }
    }
    if squares <= 0.0 {
        return 0.0;
    }
    let volume = six / 6.0;
    let scaled = 12.0 * (3.0 * volume.abs()).powf(2.0 / 3.0) / squares;
    scaled.copysign(volume)
}

/// Smallest dihedral angle in degrees: at every edge the angle between the
/// two faces, measured across the edge.
pub fn smallest_dihedral(p: [[f64; 3]; 4]) -> f64 {
    let edges = [
        (0, 1, 2, 3),
        (0, 2, 1, 3),
        (0, 3, 1, 2),
        (1, 2, 0, 3),
        (1, 3, 0, 2),
        (2, 3, 0, 1),
    ];
    let mut smallest = 180.0f64;
    for (i, j, k, l) in edges {
        let axis = sub(p[j], p[i]);
        let span = dot(axis, axis);
        if span <= 0.0 {
            return 0.0;
        }
        let across = |point: [f64; 3]| {
            let offset = sub(point, p[i]);
            let along = dot(offset, axis) / span;
            [0, 1, 2].map(|part| offset[part] - along * axis[part])
        };
        let [u, v] = [across(p[k]), across(p[l])];
        let norms = (dot(u, u) * dot(v, v)).sqrt();
        if norms <= 0.0 {
            return 0.0;
        }
        let angle = (dot(u, v) / norms).clamp(-1.0, 1.0).acos().to_degrees();
        smallest = smallest.min(angle);
    }
    smallest
}

/// Corners of the tetrahedron in the positive order.
pub fn positive(points: &[[f64; 3]], tet: [usize; 4]) -> [usize; 4] {
    let p = tet.map(|at| points[at]);
    if volume6(p) < 0.0 {
        [tet[0], tet[2], tet[1], tet[3]]
    } else {
        tet
    }
}
