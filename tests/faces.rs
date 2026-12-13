// tet-mesher - tests/faces.rs
// Kinds of the shell triangles given by the caller.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The walls of a box are parallel to y, so kinds given from the faces of
//! the box agree with the kinds the mesher finds from the corners: both
//! meshes are the same. Given kinds pass the splits of the recovery and the
//! improvement, one per triangle.

mod common;

use common::{assert_faces, assert_positive, Builder};
use tet_mesher::{mesh, Error, Face, Input, Options, Shell, UniformSize};

/// The kind of a box triangle from its corners: a wall when all corners
/// share x or z, else facing down or up.
fn kinds(points: &[[f64; 3]], shell: &Shell) -> Vec<Face> {
    let kind = |triangle: &[usize; 3]| {
        let corners = triangle.map(|at| points[at]);
        let along = |axis: usize| corners.iter().all(|point| point[axis] == corners[0][axis]);
        if along(0) || along(2) {
            return Face::Wall;
        }
        let [a, b, c] = corners;
        let normal_y = (c[0] - a[0]) * (b[2] - a[2]) - (b[0] - a[0]) * (c[2] - a[2]);
        if normal_y > 0.0 {
            Face::Top
        } else {
            Face::Bottom
        }
    };
    shell.triangles.iter().map(kind).collect()
}

fn boxes() -> Input {
    let mut builder = Builder::new(0.25);
    let left = builder.cuboid(0, [0, 0, 0], [4, 3, 4]);
    let right = builder.cuboid(1, [4, 0, 0], [6, 3, 4]);
    builder.input(vec![left, right])
}

fn with_kinds(input: &Input) -> Input {
    let given = |shell: &Shell| {
        let found = kinds(&input.points, shell);
        shell.clone().with_faces(found)
    };
    Input {
        points: input.points.clone(),
        shells: input.shells.iter().map(given).collect(),
    }
}

#[test]
fn given_kinds_of_a_box_give_the_same_mesh() {
    let plain = boxes();
    let given = with_kinds(&plain);
    let field = UniformSize::new(0.2);
    let (first, _) = mesh(&plain, &field, &Options::default()).expect("boxes mesh");
    let (second, _) = mesh(&given, &field, &Options::default()).expect("boxes mesh");
    assert_eq!(first.points, second.points);
    assert_eq!(first.blocks, second.blocks);
    for (one, two) in first.shells.iter().zip(&second.shells) {
        assert_eq!(one.triangles, two.triangles);
    }
    assert_positive(&second);
    assert_faces(&second);
}

#[test]
fn given_kinds_pass_the_splits() {
    let given = with_kinds(&boxes());
    let field = UniformSize::new(0.15);
    let (result, _) = mesh(&given, &field, &Options::default()).expect("boxes mesh");
    for shell in &result.shells {
        let faces = shell.faces.as_ref().expect("kinds stay given");
        assert_eq!(faces.len(), shell.triangles.len());
        assert_eq!(*faces, kinds(&result.points, shell));
    }
}

#[test]
fn kinds_for_another_number_of_triangles_are_refused() {
    let mut input = with_kinds(&boxes());
    if let Some(faces) = input.shells[1].faces.as_mut() {
        faces.pop();
    }
    let result = mesh(&input, &UniformSize::new(0.25), &Options::default());
    assert_eq!(result.err(), Some(Error::FaceCount { shell: 1 }));
}
