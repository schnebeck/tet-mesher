// tet-mesher - src/classify.rs
// Separation of the tetrahedra inside a part from those outside.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Once every surface triangle is a face, the surface splits the
//! tetrahedra into regions. A flood from the tetrahedra at the corners of the
//! enclosing tetrahedron, never crossing a surface face, marks the outside;
//! everything else is the part.

use std::collections::HashSet;

use crate::delaunay::{CORNERS, NONE};
use crate::shell::Shell;
use crate::work::{sorted, Work};

/// Tetrahedra of the part in volume numbering, with a positive triple product.
pub fn inside(work: &Work, shell: &Shell) -> Vec<[usize; 4]> {
    let delaunay = &work.delaunay;
    let barrier: HashSet<[usize; 3]> = shell.triangles.iter().map(|t| sorted(*t)).collect();
    let count = delaunay.tets.len();
    let mut outside = vec![false; count];
    let mut queue: Vec<usize> = (0..count)
        .filter(|tet| delaunay.alive[*tet])
        .filter(|tet| delaunay.tets[*tet].iter().any(|corner| *corner < CORNERS))
        .collect();
    for tet in &queue {
        outside[*tet] = true;
    }
    while let Some(tet) = queue.pop() {
        for side in 0..4 {
            let next = delaunay.adjacent[tet][side];
            if next == NONE || outside[next as usize] {
                continue;
            }
            if let Some(face) = work.face(tet, side) {
                if barrier.contains(&face) {
                    continue;
                }
            }
            outside[next as usize] = true;
            queue.push(next as usize);
        }
    }
    let mut result = Vec::new();
    for tet in 0..count {
        if !delaunay.alive[tet] || outside[tet] {
            continue;
        }
        let corners = delaunay.tets[tet].map(|corner| work.corner(corner));
        if let [Some(a), Some(b), Some(c), Some(d)] = corners {
            result.push([b, a, c, d]);
        }
    }
    result
}
