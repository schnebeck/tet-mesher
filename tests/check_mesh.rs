// tet-mesher - tests/check_mesh.rs
// Every mesh check of the validator on a sound and on a deliberately broken mesh.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

mod common;

use common::box_surface;
use tet_mesher::check::{validate, validate_mesh, Checks, Kind};
use tet_mesher::formats::TetMesh;
use tet_mesher::{mesh, Options, UniformSize};

fn cube_mesh() -> TetMesh {
    let input = box_surface([0, 0, 0], [2, 2, 2]).to_input();
    let (result, _) = mesh(&input, &UniformSize::new(0.5), &Options::default()).expect("mesh");
    TetMesh::from_mesh(&result)
}

/// A mesh of the given tetrahedra over the points, one part.
fn tets(points: Vec<[f64; 3]>, tets: Vec<[usize; 4]>) -> TetMesh {
    TetMesh {
        node_ids: (1..=points.len() as u64).collect(),
        tet_ids: (1..=tets.len() as u64).collect(),
        parts: vec![0; tets.len()],
        names: vec!["PART1".to_string()],
        points,
        tets,
        skipped: 0,
    }
}

fn corner_tet() -> Vec<[f64; 3]> {
    vec![
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
    ]
}

#[test]
fn mesh_of_the_mesher_passes_every_check() {
    let input = box_surface([0, 0, 0], [2, 2, 2]).to_input();
    let (result, _) = mesh(&input, &UniformSize::new(0.5), &Options::default()).expect("mesh");
    let report = validate_mesh(&result, &Checks::default());
    assert!(report.passed(), "{report}");
    let reference = box_surface([0, 0, 0], [2, 2, 2]);
    let report = validate(
        &TetMesh::from_mesh(&result),
        Some(&reference),
        &Checks::default(),
    );
    assert!(report.passed(), "{report}");
}

#[test]
fn inverted_and_degenerate_tetrahedra_are_found() {
    let mut mesh = cube_mesh();
    mesh.tets[0].swap(0, 1);
    let report = validate(&mesh, None, &Checks::default());
    assert_eq!(report.count(Kind::InvertedTet), 1, "{report}");
    let flat = vec![
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [1.0, 1.0, 1e-4],
    ];
    let report = validate(&tets(flat, vec![[0, 1, 2, 3]]), None, &Checks::default());
    assert_eq!(report.count(Kind::DegenerateTet), 1, "{report}");
}

#[test]
fn duplicate_mesh_node_is_found() {
    let mut mesh = cube_mesh();
    let corner = mesh.tets[0][0];
    mesh.points.push(mesh.points[corner]);
    mesh.node_ids.push(99_999);
    mesh.tets[0][0] = mesh.points.len() - 1;
    let report = validate(&mesh, None, &Checks::quick());
    assert_eq!(report.count(Kind::DuplicateNode), 1, "{report}");
}

#[test]
fn overfull_and_folded_faces_are_found() {
    let mut points = corner_tet();
    points.extend([[0.0, 0.0, -1.0], [0.2, 0.2, 0.5]]);
    let three = tets(
        points.clone(),
        vec![[0, 1, 2, 3], [0, 2, 1, 4], [0, 1, 2, 5]],
    );
    let report = validate(&three, None, &Checks::default());
    assert_eq!(report.count(Kind::OverfullFace), 1, "{report}");
    let folded = tets(points, vec![[0, 1, 2, 3], [0, 1, 2, 5]]);
    let report = validate(&folded, None, &Checks::default());
    assert_eq!(report.count(Kind::FoldedFace), 1, "{report}");
}

#[test]
fn ring_that_winds_twice_is_found() {
    let mut points = vec![[0.0, 0.0, -1.0], [0.0, 0.0, 1.0]];
    for k in 0..6 {
        let angle = (120.0 * k as f64).to_radians();
        let radius = if k % 2 == 0 { 1.0 } else { 2.0 };
        points.push([radius * angle.cos(), radius * angle.sin(), 0.0]);
    }
    let ring: Vec<[usize; 4]> = (0..6).map(|k| [2 + k, 2 + (k + 1) % 6, 0, 1]).collect();
    let mesh = tets(points, ring);
    let report = validate(&mesh, None, &Checks::default());
    assert_eq!(report.count(Kind::InvertedTet), 0, "{report}");
    assert_eq!(report.count(Kind::FoldedFace), 0, "{report}");
    assert_eq!(report.count(Kind::EdgeAngle), 1, "{report}");
}

#[test]
fn boundary_off_the_reference_is_found() {
    let mesh = cube_mesh();
    let larger = box_surface([0, 0, 0], [2, 2, 3]);
    let report = validate(&mesh, Some(&larger), &Checks::default());
    assert!(report.count(Kind::OffSurface) > 0, "{report}");
    assert!(report.count(Kind::Uncovered) > 0, "{report}");
    assert_eq!(report.count(Kind::Mismatch), 2, "{report}");
}

#[test]
fn overlapping_tetrahedra_raise_the_volume() {
    let mut mesh = cube_mesh();
    let copy = mesh.tets[0];
    mesh.tets.push(copy);
    mesh.tet_ids.push(99_999);
    mesh.parts.push(0);
    let reference = box_surface([0, 0, 0], [2, 2, 2]);
    let report = validate(&mesh, Some(&reference), &Checks::default());
    assert!(report.count(Kind::Mismatch) >= 1, "{report}");
    assert!(report.count(Kind::OverfullFace) > 0, "{report}");
}
