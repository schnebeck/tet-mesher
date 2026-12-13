// tet-mesher - src/check/pairs.rs
// Whether two surface triangles intersect beyond what they share.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Triangles that share corners by index may meet there and nowhere else.
//! With one common corner v, they meet elsewhere exactly when the edge
//! opposite v of one triangle meets the other triangle: the meeting set
//! starts at v and ends on such an edge. With a common edge, they overlap
//! only when they are coplanar and lie on the same side of the edge.
//!
//! Within one shell every further meeting is a self-intersection. Between
//! shells, triangles that only touch are contact: one lies on one closed
//! side of the other's plane, or both are coplanar with opposite normals or
//! without common interior points. Everything else between shells is a
//! penetration. The decision looks at one pair at a time: two shells that
//! cross exactly along a common edge or through a common corner are not
//! seen, and a crossing that runs exactly along the edges of one shell
//! counts as contact. Meshes with a reference surface are caught by the
//! volume comparison in those cases.

use super::exact::{
    drop_axis, flat, interiors_overlap, segment_meets_triangle, side, triangles_meet, turn,
};

type P = [f64; 3];

/// How two triangles meet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Meeting {
    /// Not at all, or only where they share corners.
    Clear,
    /// Touching triangles of different shells.
    Touch,
    /// Overlap or crossing within one shell.
    SelfIntersection,
    /// Crossing or same-sided overlap of triangles of different shells.
    Penetration,
}

fn mixed(signs: [i8; 3]) -> bool {
    signs.contains(&1) && signs.contains(&-1)
}

/// Whether the coplanar triangles turn opposite ways.
fn opposite(s: [P; 3], t: [P; 3]) -> bool {
    let axis = drop_axis(s[0], s[1], s[2]);
    let turned = |x: [P; 3]| {
        let [a, b, c] = x.map(|corner| flat(corner, axis));
        turn(a, b, c)
    };
    turned(s) * turned(t) < 0
}

/// Touch or penetration of meeting triangles of different shells.
fn between_shells(s: [P; 3], t: [P; 3]) -> Meeting {
    let of_s = s.map(|corner| side(t[0], t[1], t[2], corner));
    let of_t = t.map(|corner| side(s[0], s[1], s[2], corner));
    if of_s == [0, 0, 0] {
        return if opposite(s, t) || !interiors_overlap(s, t) {
            Meeting::Touch
        } else {
            Meeting::Penetration
        };
    }
    if !mixed(of_s) || !mixed(of_t) {
        Meeting::Touch
    } else {
        Meeting::Penetration
    }
}

fn verdict(meet: bool, same_shell: bool, s: [P; 3], t: [P; 3]) -> Meeting {
    match (meet, same_shell) {
        (false, _) => Meeting::Clear,
        (true, true) => Meeting::SelfIntersection,
        (true, false) => between_shells(s, t),
    }
}

/// Rotates the triangle so the corner at `at` comes first.
fn rotate(triangle: [usize; 3], at: usize) -> [usize; 3] {
    [triangle[at], triangle[(at + 1) % 3], triangle[(at + 2) % 3]]
}

/// How the non-degenerate triangles `s` and `t` over the points meet.
pub fn meeting(points: &[P], s: [usize; 3], t: [usize; 3], same_shell: bool) -> Meeting {
    let place = |x: [usize; 3]| x.map(|at| points[at]);
    let common: Vec<(usize, usize)> = (0..3)
        .flat_map(|i| (0..3).map(move |j| (i, j)))
        .filter(|(i, j)| s[*i] == t[*j])
        .collect();
    match common.len() {
        0 => verdict(
            triangles_meet(place(s), place(t)),
            same_shell,
            place(s),
            place(t),
        ),
        1 => {
            let (i, j) = common[0];
            let [_, a, b] = place(rotate(s, i));
            let [_, c, d] = place(rotate(t, j));
            let meet =
                segment_meets_triangle(a, b, place(t)) || segment_meets_triangle(c, d, place(s));
            verdict(meet, same_shell, place(s), place(t))
        }
        2 => {
            let shared = [s[common[0].0], s[common[1].0]];
            let a = s
                .iter()
                .find(|at| !shared.contains(at))
                .copied()
                .unwrap_or(s[0]);
            let b = t
                .iter()
                .find(|at| !shared.contains(at))
                .copied()
                .unwrap_or(t[0]);
            let [u, v] = shared.map(|at| points[at]);
            let [a, b] = [points[a], points[b]];
            if side(u, v, a, b) != 0 {
                return Meeting::Clear;
            }
            let axis = drop_axis(u, v, a);
            let [fu, fv] = [flat(u, axis), flat(v, axis)];
            let same_side = turn(fu, fv, flat(a, axis)) * turn(fu, fv, flat(b, axis)) > 0;
            verdict(same_side, same_shell, place(s), place(t))
        }
        _ if same_shell => Meeting::SelfIntersection,
        _ if opposite(place(s), place(t)) => Meeting::Clear,
        _ => Meeting::Penetration,
    }
}
