// tet-mesher - src/flat_tests.rs
// Split of a flat tetrahedron on a square between two pyramids.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use super::unflatten;
use crate::shape::{positive, volume6};
use crate::volume::{Block, Mesh};

/// The square A B C D in the plane z = 0, the apex P above and Q below.
/// Above, the diagonal A-C splits the square; below, the diagonal B-D; the
/// flat tetrahedron A B C D joins the two sides.
fn octahedron() -> Mesh {
    let points = vec![
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [1.0, 1.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.5, 0.5, 1.0],
        [0.5, 0.5, -1.0],
    ];
    let tets = [
        [0, 1, 2, 3],
        [4, 0, 1, 2],
        [4, 0, 2, 3],
        [5, 0, 1, 3],
        [5, 1, 2, 3],
    ];
    let tets = tets.map(|tet| positive(&points, tet)).to_vec();
    Mesh {
        points,
        shells: Vec::new(),
        blocks: vec![Block { part: 0, tets }],
        recovered: 0,
        rounds: 0,
        seconds: 0.0,
    }
}

#[test]
fn flat_tetrahedron_splits_at_the_crossing_of_its_diagonals() {
    let mut mesh = octahedron();
    assert_eq!(unflatten(&mut mesh), 1);
    assert_eq!(mesh.points.len(), 7);
    let middle = mesh.points[6];
    assert!((middle[0] - 0.5).abs() < 1e-12);
    assert!((middle[1] - 0.5).abs() < 1e-12);
    assert!(middle[2].abs() < 1e-12);
    let tets = &mesh.blocks[0].tets;
    assert_eq!(tets.len(), 8);
    let mut total = 0.0;
    for tet in tets {
        let six = volume6(tet.map(|at| mesh.points[at]));
        assert!(six > 1e-6, "{tet:?} keeps no volume");
        total += six / 6.0;
    }
    assert!((total - 2.0 / 3.0).abs() < 1e-12);
}

#[test]
fn mesh_without_flat_tetrahedra_stays() {
    let mut mesh = octahedron();
    mesh.blocks[0].tets.remove(0);
    let before = mesh.blocks[0].tets.clone();
    assert_eq!(unflatten(&mut mesh), 0);
    assert_eq!(mesh.blocks[0].tets, before);
}
