// tet-mesher - src/improve.rs
// Quality improvement of the mesh by flips, smoothing and peeling.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Quality improvement of the volume mesh: orientation, split of flat
//! tetrahedra, flips of bad tetrahedra and smoothing of the inner points,
//! removal of flat tetrahedra on free surfaces, with a count of the
//! smallest dihedral angles before and after.

use std::collections::HashSet;
use std::fmt;

use crate::boundary::rebuild;
use crate::flat::unflatten;
use crate::flip::flips;
use crate::peel::peel;
use crate::quality::enclosed_volume;
use crate::shape::{positive, smallest_dihedral};
use crate::smooth::smooth;
use crate::volume::Mesh;

/// Rounds of flips and smoothing.
const ROUNDS: usize = 4;

/// Counts of tetrahedra by their smallest dihedral angle.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Angles {
    pub tets: usize,
    pub below_one: usize,
    pub below_five: usize,
    pub below_ten: usize,
    /// Smallest dihedral angle of all tetrahedra in degrees.
    pub smallest: f64,
    /// Bad tetrahedra (below five degrees) with all corners on the surface.
    pub bad_on_surface: usize,
}

impl fmt::Display for Angles {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            out,
            "{} tets, min {:.2} deg, <1: {}, <5: {} ({} all on surface), <10: {}",
            self.tets,
            self.smallest,
            self.below_one,
            self.below_five,
            self.bad_on_surface,
            self.below_ten
        )
    }
}

/// What the improvement did, with the angles before and after.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Improvement {
    pub before: Angles,
    pub after: Angles,
    /// Flat tetrahedra split at the crossing of their diagonals.
    pub split: usize,
    pub flips: usize,
    pub moves: usize,
    /// Flat tetrahedra removed from free surfaces.
    pub peeled: usize,
}

impl fmt::Display for Improvement {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            out,
            "before [{}], after [{}], {} split, {} flips, {} moves, {} peeled",
            self.before, self.after, self.split, self.flips, self.moves, self.peeled
        )
    }
}

/// Points of the shell triangles; the improvement never moves them.
pub fn fixed(mesh: &Mesh) -> HashSet<usize> {
    let mut points = HashSet::new();
    for shell in &mesh.shells {
        for triangle in &shell.triangles {
            points.extend(triangle.iter().copied());
        }
    }
    points
}

pub fn angles(mesh: &Mesh, surface: &HashSet<usize>) -> Angles {
    let mut counts = Angles {
        smallest: 180.0,
        ..Angles::default()
    };
    for block in &mesh.blocks {
        for tet in &block.tets {
            let angle = smallest_dihedral(tet.map(|at| mesh.points[at]));
            counts.tets += 1;
            counts.smallest = counts.smallest.min(angle);
            counts.below_one += usize::from(angle < 1.0);
            counts.below_ten += usize::from(angle < 10.0);
            if angle < 5.0 {
                counts.below_five += 1;
                let on = tet.iter().all(|at| surface.contains(at));
                counts.bad_on_surface += usize::from(on);
            }
        }
    }
    counts
}

/// Flips and smoothing of the points off the `surface` in rounds, until a
/// round changes nothing; returns the flips and the moves. A caller that
/// moves points after `improve`, for example onto a curved surface, can
/// polish the mesh again with the points of `fixed` held.
pub fn polish(mesh: &mut Mesh, surface: &HashSet<usize>) -> [usize; 2] {
    let mut done = [0, 0];
    for _ in 0..ROUNDS {
        let flips_now = flips(mesh);
        let moves_now = smooth(mesh, surface);
        done[0] += flips_now;
        done[1] += moves_now;
        if flips_now + moves_now == 0 {
            break;
        }
    }
    done
}

/// Improves the mesh in place: orients every tetrahedron, splits flat ones,
/// flips and smooths in rounds and peels flat tetrahedra off free
/// surfaces. Points of the shells never move. A peeled tetrahedron hands
/// its two inner faces to the shell of its block.
pub fn improve(mesh: &mut Mesh) -> Improvement {
    for block in &mut mesh.blocks {
        for tet in &mut block.tets {
            *tet = positive(&mesh.points, *tet);
        }
    }
    let split = unflatten(mesh);
    crate::trace::line(|| format!("tet improve: {split} flat tetrahedra split"));
    let surface = fixed(mesh);
    let before = angles(mesh, &surface);
    let [mut flipped, moved] = polish(mesh, &surface);
    let outward: Vec<bool> = mesh
        .shells
        .iter()
        .map(|shell| enclosed_volume(&mesh.points, shell) >= 0.0)
        .collect();
    let peeled = peel(mesh);
    if peeled > 0 {
        flipped += flips(mesh);
        rebuild(mesh, &outward);
    }
    Improvement {
        before,
        after: angles(mesh, &surface),
        split,
        flips: flipped,
        moves: moved,
        peeled,
    }
}
