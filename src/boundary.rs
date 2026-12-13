// tet-mesher - src/boundary.rs
// Shells rebuilt from the free faces of their blocks.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The faces of a block that only one of its tetrahedra holds form the
//! closed surface of the block. A shell triangle that is still such a face
//! keeps its corner order; every other free face joins the shell, turned
//! outward or inward like the shell, and triangles that lost their
//! tetrahedron leave it. A kept triangle keeps its kind; a joining face
//! takes the kind of its corners.

use std::collections::{HashMap, HashSet};

use crate::shell::{face, Face};
use crate::volume::Mesh;
use crate::work::sorted;

/// Faces of a positive tetrahedron, each turned outward.
fn outer_faces(tet: [usize; 4]) -> [[usize; 3]; 4] {
    let [a, b, c, d] = tet;
    [[b, c, d], [a, d, c], [a, b, d], [a, c, b]]
}

/// Faces held by exactly one tetrahedron of the block, turned outward and
/// keyed by their sorted corners.
fn free_faces(tets: &[[usize; 4]]) -> HashMap<[usize; 3], [usize; 3]> {
    let mut seen: HashMap<[usize; 3], ([usize; 3], usize)> = HashMap::new();
    for tet in tets {
        for face in outer_faces(*tet) {
            let entry = seen.entry(sorted(face)).or_insert((face, 0));
            entry.1 += 1;
        }
    }
    seen.into_iter()
        .filter(|(_, (_, count))| *count == 1)
        .map(|(key, (face, _))| (key, face))
        .collect()
}

/// Rebuilds every shell from the free faces of its block; `outward` tells
/// for every shell whether its triangles face outward.
pub fn rebuild(mesh: &mut Mesh, outward: &[bool]) {
    let points = &mesh.points;
    for ((shell, block), out) in mesh.shells.iter_mut().zip(&mesh.blocks).zip(outward) {
        let free = free_faces(&block.tets);
        let mut kept: Vec<[usize; 3]> = Vec::with_capacity(free.len());
        let mut kinds: Vec<Face> = Vec::with_capacity(free.len());
        let mut known = HashSet::new();
        for (at, triangle) in shell.triangles.iter().enumerate() {
            if free.contains_key(&sorted(*triangle)) {
                kept.push(*triangle);
                kinds.push(shell.face(points, at));
                known.insert(sorted(*triangle));
            }
        }
        let mut added: Vec<[usize; 3]> = free
            .iter()
            .filter(|(key, _)| !known.contains(*key))
            .map(|(_, face)| {
                if *out {
                    *face
                } else {
                    [face[0], face[2], face[1]]
                }
            })
            .collect();
        added.sort_unstable();
        kinds.extend(added.iter().map(|triangle| face(points, *triangle)));
        kept.extend(added);
        shell.triangles = kept;
        if shell.faces.is_some() {
            shell.faces = Some(kinds);
        }
    }
}
