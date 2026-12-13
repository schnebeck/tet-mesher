// tet-mesher - tests/cube.rs
// Meshes of a unit cube.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

mod common;

use common::{assert_faces, assert_positive, assert_volumes, Builder};
use tet_mesher::check::{validate_mesh, Checks};
use tet_mesher::{improve, mesh, tetrahedralize, Options, UniformSize};

#[test]
fn coarse_cube_from_eight_corners() {
    let mut builder = Builder::new(1.0);
    let shell = builder.cuboid(0, [0, 0, 0], [1, 1, 1]);
    let input = builder.input(vec![shell]);
    let field = UniformSize::new(0.3);
    let (result, report) = mesh(&input, &field, &Options::default()).expect("cube meshes");
    assert!(report.tets > 8);
    assert_eq!(report.tets, result.tet_count());
    assert_eq!(report.points, result.points.len());
    assert_positive(&result);
    assert_volumes(&result, &input);
    assert_faces(&result);
}

#[test]
fn cube_with_a_surface_grid() {
    let mut builder = Builder::new(0.25);
    let shell = builder.cuboid(3, [0, 0, 0], [4, 4, 4]);
    let input = builder.input(vec![shell]);
    let field = UniformSize::new(0.25);
    let mut result = tetrahedralize(&input, &field, &Options::default()).expect("cube meshes");
    assert_eq!(result.blocks.len(), 1);
    assert_eq!(result.blocks[0].part, 3);
    assert!(result.points.len() > input.points.len());
    assert_volumes(&result, &input);
    assert_faces(&result);
    let improvement = improve(&mut result);
    assert!(improvement.after.smallest >= improvement.before.smallest);
    assert!(improvement.after.smallest > 0.0);
    assert_positive(&result);
    assert_volumes(&result, &input);
    assert_faces(&result);
}

#[test]
fn graded_size_field_puts_more_points_near_a_corner() {
    struct Corner;
    impl tet_mesher::SizeField for Corner {
        fn size_at(&self, point: [f64; 3]) -> f64 {
            let distance = point.iter().map(|value| value * value).sum::<f64>().sqrt();
            (0.08 + 0.4 * distance).min(0.4)
        }
        fn smallest(&self) -> f64 {
            0.08
        }
        fn largest(&self) -> f64 {
            0.4
        }
    }
    let mut builder = Builder::new(0.125);
    let shell = builder.cuboid(0, [0, 0, 0], [8, 8, 8]);
    let input = builder.input(vec![shell]);
    let (result, report) = mesh(&input, &Corner, &Options::default()).expect("cube meshes");
    let near = result.points.iter().filter(|p| p.iter().all(|v| *v < 0.5));
    let far = result.points.iter().filter(|p| p.iter().all(|v| *v > 0.5));
    assert!(near.count() > far.count());
    assert!(report.improvement.after.smallest >= report.improvement.before.smallest);
    assert_positive(&result);
    assert_volumes(&result, &input);
    assert_faces(&result);
}

#[test]
fn coarse_surface_with_a_fine_field_gives_a_valid_mesh() {
    let mut builder = Builder::new(10.0);
    let shell = builder.cuboid(0, [0, 0, 0], [1, 1, 1]);
    let input = builder.input(vec![shell]);
    for size in [2.0, 1.0] {
        let field = UniformSize::new(size);
        let (result, _) = mesh(&input, &field, &Options::default()).expect("cube meshes");
        assert_positive(&result);
        assert_volumes(&result, &input);
        let report = validate_mesh(&result, &Checks::default());
        assert!(report.passed(), "{report}");
    }
}
