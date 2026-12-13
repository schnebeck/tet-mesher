// tet-mesher - tests/check_surface.rs
// Every surface check of the validator on a sound and on a deliberately broken surface.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

mod common;

use common::box_surface;
use tet_mesher::check::{validate_surface, Checks, Kind};
use tet_mesher::formats::Surface;

/// The surface of the box from the origin to 2 with a crossing triangle inside.
fn with_crossing_triangle() -> Surface {
    let mut surface = box_surface([0, 0, 0], [2, 2, 2]);
    let base = surface.points.len();
    surface
        .points
        .extend([[1.0, 1.0, -1.0], [1.0, 1.0, 3.0], [1.5, 0.5, 1.0]]);
    surface.triangles.push([base, base + 1, base + 2]);
    surface.shells.push(0);
    surface
}

#[test]
fn sound_surface_passes() {
    let report = validate_surface(&box_surface([0, 0, 0], [2, 2, 2]), &Checks::default());
    assert!(report.passed(), "{report}");
}

#[test]
fn degenerate_triangle_is_found() {
    let mut surface = box_surface([0, 0, 0], [2, 2, 2]);
    let [a, b, _] = surface.triangles[0];
    surface.triangles.push([a, b, a]);
    surface.shells.push(0);
    let report = validate_surface(&surface, &Checks::default());
    assert_eq!(report.count(Kind::DegenerateTriangle), 1, "{report}");
}

#[test]
fn open_and_non_manifold_edges_are_found() {
    let mut open = box_surface([0, 0, 0], [2, 2, 2]);
    open.triangles.pop();
    open.shells.pop();
    let report = validate_surface(&open, &Checks::default());
    assert_eq!(report.count(Kind::OpenEdge), 3, "{report}");
    let mut fin = box_surface([0, 0, 0], [2, 2, 2]);
    let [a, b, _] = fin.triangles[0];
    fin.points.push([-1.0, -1.0, -1.0]);
    fin.triangles.push([a, b, fin.points.len() - 1]);
    fin.shells.push(0);
    let report = validate_surface(&fin, &Checks::default());
    assert_eq!(report.count(Kind::NonManifoldEdge), 1, "{report}");
}

#[test]
fn flipped_triangle_is_found() {
    let mut surface = box_surface([0, 0, 0], [2, 2, 2]);
    surface.triangles[5].swap(0, 1);
    let report = validate_surface(&surface, &Checks::default());
    assert_eq!(report.count(Kind::Orientation), 3, "{report}");
}

#[test]
fn self_intersection_is_found() {
    let report = validate_surface(&with_crossing_triangle(), &Checks::default());
    assert!(report.count(Kind::SelfIntersection) >= 2, "{report}");
}

#[test]
fn penetration_and_shared_faces_between_shells() {
    let mut shifted = box_surface([1, 1, 1], [3, 3, 3]);
    shifted.points.iter_mut().for_each(|point| {
        point[0] += 0.5;
        point[1] += 0.3;
        point[2] += 0.7;
    });
    let overlapping = Surface::merge(&[box_surface([0, 0, 0], [2, 2, 2]), shifted]);
    let report = validate_surface(&overlapping, &Checks::default());
    assert!(report.count(Kind::Penetration) > 0, "{report}");
    let sharing = Surface::merge(&[
        box_surface([0, 0, 0], [2, 2, 2]),
        box_surface([2, 0, 0], [4, 2, 2]),
    ]);
    let report = validate_surface(&sharing, &Checks::default());
    assert!(report.passed(), "{report}");
}

#[test]
fn separate_touching_nodes_are_contact_not_penetration() {
    let left = box_surface([0, 0, 0], [2, 2, 2]);
    let mut right = box_surface([2, 0, 0], [4, 2, 2]);
    right.points.iter_mut().for_each(|point| point[1] += 0.5);
    let pair = Surface::merge(&[left, right]);
    let report = validate_surface(&pair, &Checks::default());
    assert_eq!(report.count(Kind::Penetration), 0, "{report}");
    assert!(
        report.notes.iter().any(|note| note.contains("touch")),
        "{report}"
    );
}

#[test]
fn duplicate_surface_node_is_found() {
    let mut surface = box_surface([0, 0, 0], [2, 2, 2]);
    let copy = surface.points[surface.triangles[0][0]];
    surface.points.push(copy);
    let last = surface.points.len() - 1;
    surface.triangles[0][0] = last;
    let report = validate_surface(&surface, &Checks::default());
    assert_eq!(report.count(Kind::DuplicateNode), 1, "{report}");
}

#[test]
fn quick_checks_leave_out_the_expensive_ones() {
    let report = validate_surface(&with_crossing_triangle(), &Checks::quick());
    assert_eq!(report.count(Kind::SelfIntersection), 0, "{report}");
    assert_eq!(report.count(Kind::OpenEdge), 3, "{report}");
}
