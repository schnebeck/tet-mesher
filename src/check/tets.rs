// tet-mesher - src/check/tets.rs
// Checks of the tetrahedra: orientation, shape, faces and the boundary.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A tetrahedron is positive when the triple product of its edges from the
//! first corner is positive, decided by the exact orientation predicate.
//! Faces are matched by sorting their corner triples. A face of one
//! tetrahedron is boundary; a face of two must have their fourth corners
//! on opposite sides, else the two overlap; a face of more is an error.
//! Each part's boundary holds its faces without a partner in the same
//! part, turned outward, so faces between parts belong to both.

use crate::formats::TetMesh;
use crate::shape::{smallest_dihedral, volume6};

use super::exact::side;
use super::report::{Collector, Kind};

/// Faces of a tetrahedron, outward for a positive one, by the opposite corner.
pub const OUTWARD: [[usize; 3]; 4] = [[1, 2, 3], [0, 3, 2], [0, 1, 3], [0, 2, 1]];

/// Figures of the element check.
#[derive(Debug, Default)]
pub struct Shapes {
    pub smallest: f64,
    pub below: [usize; 3],
    pub volumes: Vec<f64>,
    pub bad: usize,
}

/// Reports inverted and degenerate tetrahedra and sums up their shapes.
pub fn elements(mesh: &TetMesh, min_angle: f64, found: &mut Collector) -> Shapes {
    let mut shapes = Shapes {
        smallest: 180.0,
        volumes: vec![0.0; mesh.names.len()],
        ..Shapes::default()
    };
    for (at, tet) in mesh.tets.iter().enumerate() {
        let p = tet.map(|node| mesh.points[node]);
        shapes.volumes[mesh.parts[at]] += volume6(p) / 6.0;
        let label = || format!("tetrahedron {}", mesh.tet_ids[at]);
        let orientation = side(p[0], p[1], p[2], p[3]);
        if orientation > 0 {
            shapes.bad += 1;
            found.add(Kind::InvertedTet, label);
            continue;
        }
        let angle = if orientation == 0 {
            0.0
        } else {
            smallest_dihedral(p)
        };
        shapes.smallest = shapes.smallest.min(angle);
        for (count, limit) in shapes.below.iter_mut().zip([1.0, 5.0, 10.0]) {
            *count += usize::from(angle < limit);
        }
        if angle < min_angle || orientation == 0 {
            shapes.bad += 1;
            let label = || {
                format!(
                    "tetrahedron {}, smallest dihedral {angle:.3e} deg",
                    mesh.tet_ids[at]
                )
            };
            found.add(Kind::DegenerateTet, label);
        }
    }
    shapes
}

/// Outward boundary faces of every part and the faces of the whole boundary.
#[derive(Debug, Default)]
pub struct Boundary {
    pub triangles: Vec<[usize; 3]>,
    /// Part of every face.
    pub parts: Vec<usize>,
    /// Tetrahedron of every face.
    pub owners: Vec<usize>,
    /// Whether the face lies on the boundary of the whole mesh.
    pub outer: Vec<bool>,
}

/// Reports faces of more than two tetrahedra and folded faces; returns the boundary.
pub fn faces(mesh: &TetMesh, found: &mut Collector) -> Boundary {
    let mut all: Vec<([u32; 3], u32, u8)> = Vec::with_capacity(4 * mesh.tets.len());
    for (at, tet) in mesh.tets.iter().enumerate() {
        for (skip, face) in OUTWARD.iter().enumerate() {
            let mut key = face.map(|corner| tet[corner] as u32);
            key.sort_unstable();
            all.push((key, at as u32, skip as u8));
        }
    }
    all.sort_unstable();
    let mut boundary = Boundary::default();
    let mut push = |tet: usize, skip: usize, outer: bool| {
        let corners = mesh.tets[tet];
        boundary
            .triangles
            .push(OUTWARD[skip].map(|corner| corners[corner]));
        boundary.parts.push(mesh.parts[tet]);
        boundary.owners.push(tet);
        boundary.outer.push(outer);
    };
    let mut start = 0;
    while start < all.len() {
        let mut end = start + 1;
        while end < all.len() && all[end].0 == all[start].0 {
            end += 1;
        }
        let [(key, first, one), (_, second, two)] = [all[start], all[end - 1]];
        let label = || {
            let ids = key.map(|node| mesh.node_ids[node as usize]);
            format!("face {} {} {}", ids[0], ids[1], ids[2])
        };
        match end - start {
            1 => push(first as usize, one as usize, true),
            2 => {
                let [s, t] = [first as usize, second as usize];
                let p = key.map(|node| mesh.points[node as usize]);
                let apex = |tet: usize, skip: u8| mesh.points[mesh.tets[tet][skip as usize]];
                let sides = [apex(s, one), apex(t, two)].map(|q| side(p[0], p[1], p[2], q));
                if sides[0] * sides[1] > 0 {
                    found.add(Kind::FoldedFace, label);
                }
                if mesh.parts[s] != mesh.parts[t] {
                    push(s, one as usize, false);
                    push(t, two as usize, false);
                }
            }
            _ => found.add(Kind::OverfullFace, label),
        }
        start = end;
    }
    boundary
}
