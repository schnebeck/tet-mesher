// tet-mesher - src/recover.rs
// Recovery of the surface triangles in the tetrahedralisations by edge splits.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every round first flips the flat faces to Delaunay in their planes (see
//! `lawson`). A surface triangle that is no face of its part's tetrahedralisation has
//! its longest edge split at the midpoint, in every shell that holds the
//! edge, and the midpoint is inserted into every part concerned (conforming
//! Delaunay recovery: smaller surface triangles have smaller circumspheres,
//! which other points then do not reach). Shells of two parts that share an
//! edge stay identical, so contact pairs and bonded faces keep their common
//! points. The rounds and the added points are bounded.

use std::collections::{HashMap, HashSet};

use crate::error::Error;
use crate::lawson::lawson;
use crate::shell::Shell;
use crate::stuck::report;
use crate::work::{sorted, Work};

/// Rounds of splits, at most.
const ROUNDS: usize = 24;
/// Added points, at most, as share of the surface points.
const GROWTH: f64 = 1.0;

fn length(points: &[[f64; 3]], edge: [usize; 2]) -> f64 {
    let [a, b] = edge.map(|at| points[at]);
    (0..3)
        .map(|axis| (a[axis] - b[axis]).powi(2))
        .sum::<f64>()
        .sqrt()
}

fn longest(points: &[[f64; 3]], triangle: [usize; 3]) -> [usize; 2] {
    let edges = [0, 1, 2].map(|at| {
        let a = triangle[at];
        let b = triangle[(at + 1) % 3];
        [a.min(b), a.max(b)]
    });
    let mut best = edges[0];
    for edge in &edges[1..] {
        if length(points, *edge) > length(points, best) {
            best = *edge;
        }
    }
    best
}

/// Splits the edge `edge` at the new point `middle` in the shell.
fn split(shell: &mut Shell, edge: [usize; 2], middle: usize) -> bool {
    let mut hit = false;
    let mut at = 0;
    while at < shell.triangles.len() {
        let triangle = shell.triangles[at];
        let has = |point: usize| triangle.contains(&point);
        if has(edge[0]) && has(edge[1]) {
            let first = triangle.map(|point| if point == edge[1] { middle } else { point });
            let second = triangle.map(|point| if point == edge[0] { middle } else { point });
            shell.triangles[at] = first;
            shell.triangles.push(second);
            hit = true;
        }
        at += 1;
    }
    hit
}

/// Splits surface edges until every shell triangle is a face of its part.
/// Returns the number of rounds used.
pub fn recover(
    points: &mut Vec<[f64; 3]>,
    shells: &mut [Shell],
    works: &mut [Work],
) -> Result<usize, Error> {
    let surface_points = points.len();
    let budget = (GROWTH * surface_points as f64) as usize;
    let mut added = 0;
    for round in 0..ROUNDS {
        let flips = lawson(points, shells);
        let mut wanted: Vec<[usize; 2]> = Vec::new();
        for (shell, work) in shells.iter().zip(works.iter()) {
            let faces = work.faces();
            for triangle in &shell.triangles {
                if !faces.contains(&sorted(*triangle)) {
                    wanted.push(longest(points, *triangle));
                }
            }
        }
        wanted.sort_unstable();
        wanted.dedup();
        if round >= 8 {
            for edge in wanted.iter().take(4) {
                let [a, b] = edge.map(|at| points[at]);
                crate::trace::line(|| {
                    format!(
                        "tet recovery edge {a:.3?} {b:.3?} length {:.4}",
                        length(points, *edge)
                    )
                });
            }
        }
        crate::trace::line(|| {
            format!(
                "tet recovery round {round}: {flips} flips, {} edges to split",
                wanted.len()
            )
        });
        if wanted.is_empty() {
            return Ok(round);
        }
        added += wanted.len();
        if added > budget {
            crate::trace::line(|| {
                format!("tet recovery: {added} points exceed the budget {budget}")
            });
            report(points, shells, works);
            return Err(Error::Triangulation);
        }
        let mut holders: HashMap<[usize; 2], HashSet<usize>> = HashMap::new();
        for (index, shell) in shells.iter().enumerate() {
            for triangle in &shell.triangles {
                for at in 0..3 {
                    let a = triangle[at];
                    let b = triangle[(at + 1) % 3];
                    holders
                        .entry([a.min(b), a.max(b)])
                        .or_default()
                        .insert(index);
                }
            }
        }
        for edge in wanted {
            let [a, b] = edge.map(|at| points[at]);
            let middle = [0, 1, 2].map(|axis| 0.5 * (a[axis] + b[axis]));
            let index = points.len();
            points.push(middle);
            let owners = holders.get(&edge).cloned().unwrap_or_default();
            for owner in owners {
                if split(&mut shells[owner], edge, index) {
                    works[owner].add(index, middle).inspect_err(|_| {
                        crate::trace::line(|| {
                            format!("tet recovery: midpoint {middle:?} of part {owner} fails")
                        });
                    })?;
                }
            }
        }
    }
    crate::trace::line(|| format!("tet recovery: {ROUNDS} rounds do not suffice"));
    report(points, shells, works);
    Err(Error::Triangulation)
}
