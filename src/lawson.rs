// tet-mesher - src/lawson.rs
// Edge flips that make the flat faces of the shells Delaunay in their plane.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A Delaunay tetrahedralisation holds a flat surface triangle only if the
//! triangle is Delaunay among the points of its plane. Edge splits during
//! the recovery spoil that property for triangles in a plane of constant y,
//! so Lawson's flips restore it: an edge between two triangles of the same
//! height, whose quadrilateral is convex and whose fourth point lies inside
//! the circle of the other three, gets the other diagonal. An edge is
//! flipped only when every shell that holds it holds the same two
//! triangles, so shared faces stay identical; the outline of every flat
//! region stays fixed, since its edges border triangles of another height.

use std::collections::HashMap;

use robust::{incircle, orient2d, Coord};

use crate::shell::{face, Face, Shell};

/// Flips per edge, at most, on average.
const FLIPS: usize = 8;

fn plan(point: [f64; 3]) -> Coord<f64> {
    Coord {
        x: point[0],
        y: point[2],
    }
}

/// The triangle rotated so it starts with the edge `a`, `b` in either direction.
fn rotated(triangle: [usize; 3], a: usize, b: usize) -> Option<[usize; 3]> {
    (0..3)
        .map(|at| [triangle[at], triangle[(at + 1) % 3], triangle[(at + 2) % 3]])
        .find(|t| (t[0] == a && t[1] == b) || (t[0] == b && t[1] == a))
}

type Holders = HashMap<[usize; 2], Vec<(usize, usize)>>;

fn edges(triangle: [usize; 3]) -> [[usize; 2]; 3] {
    [0, 1, 2].map(|at| {
        let a = triangle[at];
        let b = triangle[(at + 1) % 3];
        [a.min(b), a.max(b)]
    })
}

fn holders(shells: &[Shell]) -> Holders {
    let mut map: Holders = HashMap::new();
    for (index, shell) in shells.iter().enumerate() {
        for (at, triangle) in shell.triangles.iter().enumerate() {
            for edge in edges(*triangle) {
                map.entry(edge).or_default().push((index, at));
            }
        }
    }
    map
}

/// The two new triangles of one shell, if flipping `edge` there is legal and wanted.
fn flip_pair(
    points: &[[f64; 3]],
    shell: &Shell,
    edge: [usize; 2],
    pair: [usize; 2],
) -> Option<([usize; 3], [usize; 3])> {
    if pair
        .iter()
        .any(|at| face(points, shell.triangles[*at]) == Face::Wall)
    {
        return None;
    }
    let one = rotated(shell.triangles[pair[0]], edge[0], edge[1])?;
    let [p, q, c] = one;
    let two = rotated(shell.triangles[pair[1]], q, p)?;
    if two[0] != q {
        return None;
    }
    let d = two[2];
    let height = points[p][1];
    if [q, c, d].iter().any(|at| points[*at][1] != height) {
        return None;
    }
    let [pp, qq, cc, dd] = [p, q, c, d].map(|at| plan(points[at]));
    let side = orient2d(pp, qq, cc);
    let apart = orient2d(cc, dd, pp) * orient2d(cc, dd, qq) < 0.0;
    let inside = incircle(pp, qq, cc, dd) * side > 0.0;
    (apart && inside).then_some(([p, d, c], [q, c, d]))
}

/// The flip of `edge` as new triangles per holding triangle, if every holder agrees.
fn flip(
    points: &[[f64; 3]],
    shells: &[Shell],
    edge: [usize; 2],
    held: &[(usize, usize)],
) -> Option<Vec<(usize, usize, [usize; 3])>> {
    let mut by_shell: Vec<(usize, Vec<usize>)> = Vec::new();
    for (shell, at) in held {
        match by_shell.iter_mut().find(|(known, _)| known == shell) {
            Some((_, ats)) => ats.push(*at),
            None => by_shell.push((*shell, vec![*at])),
        }
    }
    let mut result = Vec::new();
    let mut diagonal: Option<[usize; 2]> = None;
    for (shell, ats) in by_shell {
        let [first, second] = ats[..] else {
            return None;
        };
        let (one, two) = flip_pair(points, &shells[shell], edge, [first, second])?;
        let new = [one[1].min(one[2]), one[1].max(one[2])];
        if diagonal.is_some_and(|known| known != new) {
            return None;
        }
        diagonal = Some(new);
        result.push((shell, first, one));
        result.push((shell, second, two));
    }
    Some(result)
}

/// Flips edges of the flat faces until every one is Delaunay in its plane.
/// Returns the number of flips.
pub fn lawson(points: &[[f64; 3]], shells: &mut [Shell]) -> usize {
    let mut flips = 0;
    let mut map = holders(shells);
    let limit = FLIPS * map.len();
    let mut queue: Vec<[usize; 2]> = map.keys().copied().collect();
    queue.sort_unstable();
    while let Some(edge) = queue.pop() {
        if flips >= limit {
            break;
        }
        let Some(held) = map.get(&edge).filter(|held| !held.is_empty()).cloned() else {
            continue;
        };
        let Some(changes) = flip(points, shells, edge, &held) else {
            continue;
        };
        for (shell, at, triangle) in changes {
            for old in edges(shells[shell].triangles[at]) {
                if let Some(list) = map.get_mut(&old) {
                    list.retain(|holder| *holder != (shell, at));
                }
                queue.push(old);
            }
            shells[shell].triangles[at] = triangle;
            for new in edges(triangle) {
                map.entry(new).or_default().push((shell, at));
            }
        }
        flips += 1;
    }
    flips
}
