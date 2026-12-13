// tet-mesher - src/check/angles.rs
// Sum of the dihedral angles around every interior edge.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The tetrahedra around an edge inside the mesh fill a full turn, so their
//! dihedral angles at the edge add up to 360 degrees. Tetrahedra that wind
//! around an edge twice, or leave a gap, show up as a different sum even
//! when every face has exactly two neighbours that do not fold. Edges of
//! the outer boundary are left out.

use std::collections::HashSet;

use crate::formats::TetMesh;

use super::report::{Collector, Kind};

/// Largest deviation of a sum from 360 degrees, in degrees.
const SLACK: f64 = 1e-4;
const EDGES: [[usize; 4]; 6] = [
    [0, 1, 2, 3],
    [0, 2, 1, 3],
    [0, 3, 1, 2],
    [1, 2, 0, 3],
    [1, 3, 0, 2],
    [2, 3, 0, 1],
];

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Dihedral angle in degrees at the edge i-j between the faces towards k and l.
fn dihedral(p: [[f64; 3]; 4], [i, j, k, l]: [usize; 4]) -> f64 {
    let axis = sub(p[j], p[i]);
    let span = dot(axis, axis);
    let across = |point: [f64; 3]| {
        let offset = sub(point, p[i]);
        let along = dot(offset, axis) / span;
        [0, 1, 2].map(|part| offset[part] - along * axis[part])
    };
    let [u, v] = [across(p[k]), across(p[l])];
    let norms = (dot(u, u) * dot(v, v)).sqrt();
    (dot(u, v) / norms).clamp(-1.0, 1.0).acos().to_degrees()
}

/// Reports interior edges whose angles do not add up to a full turn.
pub fn edge_sums(mesh: &TetMesh, outer: impl Iterator<Item = [usize; 3]>, found: &mut Collector) {
    let mut boundary: HashSet<(u32, u32)> = HashSet::new();
    for [a, b, c] in outer {
        for (p, q) in [(a, b), (b, c), (c, a)] {
            boundary.insert((p.min(q) as u32, p.max(q) as u32));
        }
    }
    let mut sums: Vec<(u32, u32, f64)> = Vec::with_capacity(6 * mesh.tets.len());
    for tet in &mesh.tets {
        let p = tet.map(|node| mesh.points[node]);
        for edge in EDGES {
            let [a, b] = [tet[edge[0]] as u32, tet[edge[1]] as u32];
            let key = (a.min(b), a.max(b));
            if !boundary.contains(&key) {
                sums.push((key.0, key.1, dihedral(p, edge)));
            }
        }
    }
    sums.sort_unstable_by_key(|x| (x.0, x.1));
    let mut start = 0;
    while start < sums.len() {
        let mut end = start + 1;
        let mut total = sums[start].2;
        while end < sums.len() && (sums[end].0, sums[end].1) == (sums[start].0, sums[start].1) {
            total += sums[end].2;
            end += 1;
        }
        if (total - 360.0).abs() > SLACK {
            let [a, b] = [sums[start].0, sums[start].1].map(|node| mesh.node_ids[node as usize]);
            found.add(Kind::EdgeAngle, || {
                format!("edge {a} - {b}: {total:.6} deg")
            });
        }
        start = end;
    }
}
