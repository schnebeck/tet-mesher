// tet-mesher - tests/parts.rs
// Two touching boxes meshed as two parts with a common face.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

mod common;

use std::collections::HashSet;

use common::{assert_faces, assert_positive, assert_volumes, Builder};
use tet_mesher::{mesh, Input, Options, UniformSize};

fn two_boxes() -> Input {
    let mut builder = Builder::new(0.25);
    let left = builder.cuboid(0, [0, 0, 0], [4, 4, 4]);
    let right = builder.cuboid(1, [4, 0, 0], [6, 4, 4]);
    builder.input(vec![left, right])
}

/// Sorted triangles of the shell that lie in the plane x = `x`.
fn contact(points: &[[f64; 3]], triangles: &[[usize; 3]], x: f64) -> HashSet<[usize; 3]> {
    triangles
        .iter()
        .filter(|t| t.iter().all(|at| points[*at][0] == x))
        .map(|t| {
            let mut key = *t;
            key.sort_unstable();
            key
        })
        .collect()
}

#[test]
fn two_boxes_mesh_as_two_parts() {
    let input = two_boxes();
    let field = UniformSize::new(0.25);
    let (result, report) = mesh(&input, &field, &Options::default()).expect("boxes mesh");
    assert_eq!(result.blocks.len(), 2);
    assert_eq!(result.blocks[0].part, 0);
    assert_eq!(result.blocks[1].part, 1);
    assert!(result.blocks.iter().all(|block| !block.tets.is_empty()));
    assert!(report.improvement.after.smallest >= report.improvement.before.smallest);
    assert_positive(&result);
    assert_volumes(&result, &input);
    assert_faces(&result);
}

#[test]
fn common_face_stays_identical_in_both_parts() {
    let input = two_boxes();
    let field = UniformSize::new(0.2);
    let (result, _) = mesh(&input, &field, &Options::default()).expect("boxes mesh");
    let left = contact(&result.points, &result.shells[0].triangles, 1.0);
    let right = contact(&result.points, &result.shells[1].triangles, 1.0);
    assert!(!left.is_empty());
    assert_eq!(left, right);
}

#[test]
fn l_shaped_part_keeps_its_reentrant_corner() {
    let mut builder = Builder::new(0.25);
    let big = builder.cuboid(0, [0, 0, 0], [4, 4, 4]);
    let small = builder.cuboid(0, [4, 0, 0], [6, 2, 2]);
    let shell = Builder::union(0, big, small);
    assert!(tet_mesher::closed(&shell));
    let input = builder.input(vec![shell]);
    let field = UniformSize::new(0.25);
    let (result, _) = mesh(&input, &field, &Options::default()).expect("L shape meshes");
    let expected = 1.0 + 0.5 * 0.5 * 0.5;
    assert!((common::block_volume(&result, 0) - expected).abs() < 1e-9 * expected);
    assert_positive(&result);
    assert_volumes(&result, &input);
    assert_faces(&result);
}
