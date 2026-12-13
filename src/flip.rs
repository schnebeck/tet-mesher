// tet-mesher - src/flip.rs
// Flips that raise the smallest dihedral angle of bad tetrahedra.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Flips that raise the smallest dihedral angle: two tetrahedra at an inner
//! face become three, and the ring of tetrahedra around an inner edge
//! becomes a fan of tetrahedra over a triangulation of the ring, which
//! covers the 3-2 and 4-4 flips. Every triangle of the fan keeps the turn of
//! the ring, so a fan that folds over itself gives a negative tetrahedron
//! and is refused. Shell faces are never touched: a face of
//! one tetrahedron of the block has no partner, and an edge on the shell has
//! no closed ring.

use crate::shape::volume6;
use crate::star::{angle, worst, Star};
use crate::volume::Mesh;

/// Tetrahedra with a smaller dihedral angle in degrees are worked on.
const BAD: f64 = 20.0;
/// Largest ring of tetrahedra around an edge that is removed.
const RING: usize = 7;
/// Passes over the bad tetrahedra of a block.
const PASSES: usize = 3;
/// Least gain in degrees for a flip.
const GAIN: f64 = 1e-3;

fn positive(points: &[[f64; 3]], tet: [usize; 4]) -> bool {
    volume6(tet.map(|at| points[at])) > 0.0
}

/// Replaces the old tetrahedra by the new ones if they are all positive and
/// raise the smallest angle.
fn exchange(star: &mut Star, points: &[[f64; 3]], old: &[usize], new: &[[usize; 4]]) -> bool {
    if !new.iter().all(|tet| positive(points, *tet)) {
        return false;
    }
    let before: Vec<[usize; 4]> = old.iter().map(|id| star.tets[*id]).collect();
    if worst(points, new) <= worst(points, &before) + GAIN {
        return false;
    }
    for id in old {
        star.remove(*id);
    }
    for tet in new {
        star.add(*tet);
    }
    true
}

/// Two tetrahedra at the face opposite slot `skip` of `id` become three.
fn two_three(star: &mut Star, points: &[[f64; 3]], id: usize, skip: usize) -> bool {
    let tet = star.tets[id];
    let face: Vec<usize> = (0..4)
        .filter(|slot| *slot != skip)
        .map(|slot| tet[slot])
        .collect();
    let partners: Vec<usize> = star
        .holding(&face)
        .into_iter()
        .filter(|other| *other != id)
        .collect();
    let [other] = partners[..] else {
        return false;
    };
    let Some(apex) = star.tets[other]
        .iter()
        .copied()
        .find(|corner| !face.contains(corner))
    else {
        return false;
    };
    let mut new = Vec::with_capacity(3);
    for slot in (0..4).filter(|slot| *slot != skip) {
        let mut changed = tet;
        changed[slot] = apex;
        new.push(changed);
    }
    exchange(star, points, &[id, other], &new)
}

/// The other corners around the edge in their order, if the ring is closed.
fn ring(star: &Star, ids: &[usize], a: usize, b: usize) -> Option<Vec<usize>> {
    let links: Vec<[usize; 2]> = ids
        .iter()
        .map(|id| {
            let mut rest = star.tets[*id].into_iter().filter(|c| *c != a && *c != b);
            [rest.next().unwrap_or(a), rest.next().unwrap_or(a)]
        })
        .collect();
    let mut order = vec![links[0][0], links[0][1]];
    let mut used = vec![false; links.len()];
    used[0] = true;
    while order.len() < links.len() {
        let last = *order.last()?;
        let next = (0..links.len()).find(|at| !used[*at] && links[*at].contains(&last))?;
        used[next] = true;
        let link = links[next];
        order.push(if link[0] == last { link[1] } else { link[0] });
    }
    let last = *order.last()?;
    let closing = links[(0..links.len()).find(|at| !used[*at])?];
    let closed = closing.contains(&last) && closing.contains(&order[0]);
    closed.then_some(order)
}

/// The ring around the edge becomes a fan from one of its corners.
fn remove_edge(star: &mut Star, points: &[[f64; 3]], a: usize, b: usize) -> bool {
    let ids = star.holding(&[a, b]);
    if ids.len() < 3 || ids.len() > RING {
        return false;
    }
    let Some(order) = ring(star, &ids, a, b) else {
        return false;
    };
    let count = order.len();
    // Triangles in ring order wind like the ring; the sign of a tetrahedron
    // of the ring tells on which side of them a lies.
    let a_below = !positive(points, [order[0], order[1], a, b]);
    let old: Vec<[usize; 4]> = ids.iter().map(|id| star.tets[*id]).collect();
    let floor = worst(points, &old);
    let mut best: Option<(f64, Vec<[usize; 4]>)> = None;
    for start in 0..count {
        let mut new = Vec::with_capacity(2 * (count - 2));
        for step in 1..count - 1 {
            let triangle = [
                order[start],
                order[(start + step) % count],
                order[(start + step + 1) % count],
            ];
            let [p, q, r] = triangle;
            let upper = if a_below { [p, q, r, a] } else { [q, p, r, a] };
            new.push(upper);
            new.push([upper[1], upper[0], upper[2], b]);
        }
        if !new.iter().all(|tet| positive(points, *tet)) {
            continue;
        }
        let score = worst(points, &new);
        if score > floor + GAIN && best.as_ref().is_none_or(|(top, _)| score > *top) {
            best = Some((score, new));
        }
    }
    match best {
        Some((_, new)) => exchange(star, points, &ids, &new),
        None => false,
    }
}

fn try_tet(star: &mut Star, points: &[[f64; 3]], id: usize) -> bool {
    let tet = star.tets[id];
    for (i, j) in [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)] {
        if remove_edge(star, points, tet[i], tet[j]) {
            return true;
        }
    }
    (0..4).any(|skip| star.alive[id] && two_three(star, points, id, skip))
}

/// Flips in all blocks; returns the number of flips.
pub fn flips(mesh: &mut Mesh) -> usize {
    let points = &mesh.points;
    let mut count = 0;
    for block in &mut mesh.blocks {
        let mut star = Star::new(&block.tets);
        for _ in 0..PASSES {
            let mut bad: Vec<(f64, usize)> = (0..star.tets.len())
                .filter(|id| star.alive[*id])
                .map(|id| (angle(points, star.tets[id]), id))
                .filter(|(value, _)| *value < BAD)
                .collect();
            bad.sort_by(|x, y| x.0.total_cmp(&y.0));
            let mut done = 0;
            for (_, id) in bad {
                if star.alive[id] && try_tet(&mut star, points, id) {
                    done += 1;
                }
            }
            count += done;
            if done == 0 {
                break;
            }
        }
        block.tets = star.living();
    }
    count
}
