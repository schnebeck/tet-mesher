// tet-mesher - src/peel.rs
// Removal of flat tetrahedra that lie on a free surface.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Removal of flat tetrahedra that lie on a free surface: two of their faces
//! are boundary faces of the block that no other block shares, and these
//! two faces lie nearly in one plane. Without the tetrahedron its two inner
//! faces become the boundary; the surface keeps its shape and the volume
//! changes by the volume of the flat tetrahedron.

use std::collections::HashMap;

use crate::star::angle;
use crate::volume::Mesh;
use crate::work::sorted;

/// Tetrahedra with a smaller dihedral angle in degrees are removed.
const FLAT: f64 = 5.0;
/// Smallest angle in degrees between the two boundary faces at their edge.
const OPEN: f64 = 175.0;

/// The face opposite the slot.
fn face(tet: [usize; 4], skip: usize) -> [usize; 3] {
    let mut corners = [0usize; 3];
    let mut at = 0;
    for (slot, corner) in tet.iter().enumerate() {
        if slot != skip {
            corners[at] = *corner;
            at += 1;
        }
    }
    sorted(corners)
}

/// Angle in degrees at the edge `a`-`b` between the faces towards `c` and `d`.
fn angle_at(points: &[[f64; 3]], [a, b, c, d]: [usize; 4]) -> f64 {
    let [p, q] = [points[a], points[b]];
    let axis = [0, 1, 2].map(|i| q[i] - p[i]);
    let span: f64 = axis.iter().map(|part| part * part).sum();
    let across = |point: [f64; 3]| {
        let offset = [0, 1, 2].map(|i| point[i] - p[i]);
        let along = offset.iter().zip(&axis).map(|(o, x)| o * x).sum::<f64>() / span;
        [0, 1, 2].map(|i| offset[i] - along * axis[i])
    };
    let [u, v] = [across(points[c]), across(points[d])];
    let dot: f64 = u.iter().zip(&v).map(|(x, y)| x * y).sum();
    let norms =
        (u.iter().map(|x| x * x).sum::<f64>() * v.iter().map(|x| x * x).sum::<f64>()).sqrt();
    if span <= 0.0 || norms <= 0.0 {
        return 0.0;
    }
    (dot / norms).clamp(-1.0, 1.0).acos().to_degrees()
}

/// Counts of every face over all blocks.
fn uses(mesh: &Mesh) -> HashMap<[usize; 3], usize> {
    let mut counts = HashMap::new();
    for block in &mesh.blocks {
        for tet in &block.tets {
            for skip in 0..4 {
                *counts.entry(face(*tet, skip)).or_insert(0) += 1;
            }
        }
    }
    counts
}

/// Removes the flat tetrahedra on free surfaces; returns their number.
pub fn peel(mesh: &mut Mesh) -> usize {
    let counts = uses(mesh);
    let points = &mesh.points;
    let mut removed = 0;
    for block in &mut mesh.blocks {
        let before = block.tets.len();
        block.tets.retain(|tet| {
            if angle(points, *tet) >= FLAT {
                return true;
            }
            let free: Vec<usize> = (0..4)
                .filter(|skip| counts[&face(*tet, *skip)] == 1)
                .collect();
            let [first, second] = free[..] else {
                return true;
            };
            // The two free faces meet at the edge of the other two corners.
            let edge: Vec<usize> = (0..4)
                .filter(|slot| *slot != first && *slot != second)
                .collect();
            let corners = [tet[edge[0]], tet[edge[1]], tet[first], tet[second]];
            angle_at(points, corners) < OPEN
        });
        removed += before - block.tets.len();
    }
    removed
}
