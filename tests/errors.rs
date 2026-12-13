// tet-mesher - tests/errors.rs
// Refusals of inputs the mesher cannot work on.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

mod common;

use common::Builder;
use tet_mesher::{mesh, tetrahedralize, Error, Input, Options, UniformSize};

fn cube() -> Input {
    let mut builder = Builder::new(1.0);
    let shell = builder.cuboid(0, [0, 0, 0], [1, 1, 1]);
    builder.input(vec![shell])
}

#[test]
fn point_limit_refuses_a_fine_mesh() {
    let options = Options { point_limit: 100 };
    let result = tetrahedralize(&cube(), &UniformSize::new(0.05), &options);
    match result {
        Err(Error::TooManyPoints { points, limit }) => {
            assert_eq!(limit, 100);
            assert!(points > limit);
        }
        other => panic!("expected the point limit, got {other:?}"),
    }
}

#[test]
fn point_limit_counts_the_input_points() {
    let options = Options { point_limit: 4 };
    let result = mesh(&cube(), &UniformSize::new(1.0), &options);
    match result {
        Err(Error::TooManyPoints { points, limit }) => {
            assert_eq!(limit, 4);
            assert!(points >= 8);
        }
        other => panic!("expected the point limit, got {other:?}"),
    }
}

#[test]
fn open_shell_is_refused() {
    let mut input = cube();
    input.shells[0].triangles.pop();
    let result = mesh(&input, &UniformSize::new(0.5), &Options::default());
    assert_eq!(result.err(), Some(Error::OpenShell { shell: 0 }));
}

#[test]
fn missing_point_is_refused() {
    let mut input = cube();
    input.shells[0].triangles[2][1] = 99;
    let result = mesh(&input, &UniformSize::new(0.5), &Options::default());
    assert_eq!(
        result.err(),
        Some(Error::BadTriangle {
            shell: 0,
            triangle: 2
        })
    );
}

#[test]
fn size_field_without_positive_bounds_is_refused() {
    let result = mesh(&cube(), &UniformSize::new(0.0), &Options::default());
    assert_eq!(result.err(), Some(Error::SizeField));
}

#[test]
fn empty_input_is_refused() {
    let result = mesh(
        &Input::default(),
        &UniformSize::new(1.0),
        &Options::default(),
    );
    assert_eq!(result.err(), Some(Error::NoShells));
    let text = Error::TooManyPoints {
        points: 9,
        limit: 4,
    }
    .to_string();
    assert_eq!(text, "the mesh needs 9 points, the limit is 4");
}
