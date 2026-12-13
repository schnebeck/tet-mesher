// tet-mesher - src/smooth.rs
// Smoothing of the inner points towards the centre of their neighbours.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Smoothing of the inner points: a point moves towards the centre of its
//! neighbours only if the smallest dihedral angle of its tetrahedra grows
//! and none turns over. Points of the shells stay where they are.

use std::collections::HashSet;

use crate::shape::volume6;
use crate::star::{worst, Star};
use crate::volume::Mesh;

/// Passes over the inner points of a block.
const PASSES: usize = 3;
/// Shares of the way to the centre that are tried.
const STEPS: [f64; 3] = [1.0, 0.5, 0.25];
/// Least gain in degrees for a move.
const GAIN: f64 = 1e-3;
/// Points whose tetrahedra all have a larger smallest angle stay.
const GOOD: f64 = 30.0;

fn centre(points: &[[f64; 3]], tets: &[[usize; 4]], point: usize) -> [f64; 3] {
    let mut sum = [0.0; 3];
    let mut count = 0.0_f64;
    for tet in tets {
        for corner in tet.iter().filter(|corner| **corner != point) {
            for axis in 0..3 {
                sum[axis] += points[*corner][axis];
            }
            count += 1.0;
        }
    }
    sum.map(|part| part / count.max(1.0))
}

/// Moves the point if a step towards the centre is better.
fn relax(points: &mut [[f64; 3]], tets: &[[usize; 4]], point: usize) -> bool {
    let start = points[point];
    let floor = worst(points, tets);
    if floor >= GOOD {
        return false;
    }
    let target = centre(points, tets, point);
    let mut best = (floor + GAIN, None);
    for step in STEPS {
        let trial = [0, 1, 2].map(|axis| start[axis] + step * (target[axis] - start[axis]));
        points[point] = trial;
        let valid = tets
            .iter()
            .all(|tet| volume6(tet.map(|at| points[at])) > 0.0);
        if valid {
            let score = worst(points, tets);
            if score > best.0 {
                best = (score, Some(trial));
            }
        }
        points[point] = start;
    }
    match best.1 {
        Some(place) => {
            points[point] = place;
            true
        }
        None => false,
    }
}

/// Smooths the inner points of all blocks; returns the number of moves.
pub fn smooth(mesh: &mut Mesh, surface: &HashSet<usize>) -> usize {
    let points = &mut mesh.points;
    let mut moves = 0;
    for block in &mesh.blocks {
        let star = Star::new(&block.tets);
        let mut inner: Vec<usize> = star
            .around
            .keys()
            .copied()
            .filter(|point| !surface.contains(point))
            .collect();
        inner.sort_unstable();
        for _ in 0..PASSES {
            let mut done = 0;
            for point in &inner {
                let tets: Vec<[usize; 4]> =
                    star.around[point].iter().map(|id| star.tets[*id]).collect();
                if relax(points, &tets, *point) {
                    done += 1;
                }
            }
            moves += done;
            if done == 0 {
                break;
            }
        }
    }
    moves
}
