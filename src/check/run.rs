// tet-mesher - src/check/run.rs
// The validation runs over a surface, a mesh read from a file, or a mesh of the mesher.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::time::Instant;

use crate::formats::{Surface, TetMesh};
use crate::Mesh;

use super::angles::edge_sums;
use super::grid::bounds;
use super::nodes::duplicates;
use super::reference::compare;
use super::report::{Collector, Report};
use super::surface::Faces;
use super::tets::{elements, faces, Boundary};
use super::Checks;

fn diagonal(points: &[[f64; 3]], used: &[bool]) -> f64 {
    let kept: Vec<[f64; 3]> = points
        .iter()
        .zip(used)
        .filter(|(_, used)| **used)
        .map(|(point, _)| *point)
        .collect();
    if kept.is_empty() {
        return 0.0;
    }
    let [low, high] = bounds(&kept);
    (0..3)
        .map(|axis| (high[axis] - low[axis]).powi(2))
        .sum::<f64>()
        .sqrt()
}

fn surface_checks(faces: &Faces, checks: &Checks, found: &mut Collector) {
    let mut skip = vec![false; faces.triangles.len()];
    if checks.edges || checks.intersections {
        skip = faces.degenerate(found);
    }
    if checks.edges {
        faces.edges(found);
    }
    if checks.intersections {
        let touching = faces.intersections(&skip, found);
        if touching > 0 {
            found.note(format!(
                "{touching} triangle pairs of different shells touch (contact)"
            ));
        }
    }
}

/// Checks a triangle surface: degenerate triangles, edges, intersections
/// and duplicate nodes.
pub fn validate_surface(surface: &Surface, checks: &Checks) -> Report {
    let start = Instant::now();
    let mut found = Collector::new(checks.listed);
    let shells = surface.shell_count();
    let count = surface.triangles.len();
    found.note(format!(
        "{count} triangles in {shells} shells, {} points",
        surface.points.len()
    ));
    let node = |at: usize| (at + 1).to_string();
    let face = |at: usize| format!("triangle {} (shell {})", at + 1, surface.shells[at]);
    let faces = Faces {
        points: &surface.points,
        triangles: surface.triangles.clone(),
        shells: surface.shells.clone(),
        node: &node,
        face: &face,
    };
    surface_checks(&faces, checks, &mut found);
    if checks.duplicates {
        let mut used = vec![false; surface.points.len()];
        surface
            .triangles
            .iter()
            .flatten()
            .for_each(|at| used[*at] = true);
        let tolerance = checks.tolerance * diagonal(&surface.points, &used);
        duplicates(&surface.points, &used, tolerance, &node, &mut found);
    }
    found.finish(start.elapsed().as_secs_f64())
}

fn boundary_checks(mesh: &TetMesh, boundary: &Boundary, checks: &Checks, found: &mut Collector) {
    let node = |at: usize| mesh.node_ids[at].to_string();
    let face = |at: usize| {
        let ids = boundary.triangles[at].map(|corner| mesh.node_ids[corner]);
        let tet = mesh.tet_ids[boundary.owners[at]];
        let part = &mesh.names[boundary.parts[at]];
        format!(
            "face {} {} {} of tetrahedron {tet} ({part})",
            ids[0], ids[1], ids[2]
        )
    };
    let faces = Faces {
        points: &mesh.points,
        triangles: boundary.triangles.clone(),
        shells: boundary.parts.clone(),
        node: &node,
        face: &face,
    };
    surface_checks(&faces, checks, found);
}

/// Checks a tetrahedral mesh and, when given and selected, compares its
/// boundary and volume with the reference surface.
pub fn validate(mesh: &TetMesh, reference: Option<&Surface>, checks: &Checks) -> Report {
    let start = Instant::now();
    let mut found = Collector::new(checks.listed);
    let mut used = vec![false; mesh.points.len()];
    mesh.tets.iter().flatten().for_each(|at| used[*at] = true);
    let unused = used.iter().filter(|used| !**used).count();
    let parts = mesh.names.len();
    let tets = mesh.tets.len();
    let nodes = mesh.points.len();
    found.note(format!(
        "{tets} tetrahedra in {parts} parts, {nodes} nodes, {unused} of them no corner"
    ));
    if mesh.skipped > 0 {
        found.note(format!(
            "{} elements that are no tetrahedra were left out",
            mesh.skipped
        ));
    }
    let mut quiet = Collector::new(0);
    let sink = if checks.elements {
        &mut found
    } else {
        &mut quiet
    };
    let shapes = elements(mesh, checks.min_angle, sink);
    let [one, five, ten] = shapes.below;
    found.note(format!(
        "smallest dihedral angle {:.2} deg; below 1/5/10 deg: {one}/{five}/{ten}",
        shapes.smallest
    ));
    let volume: f64 = shapes.volumes.iter().sum();
    found.note(format!("volume {volume:.9e}"));
    let with_reference = checks.reference && reference.is_some();
    let needs_boundary =
        checks.edges || checks.intersections || checks.edge_angles || with_reference;
    let mut boundary = Boundary::default();
    if checks.faces || needs_boundary {
        let mut quiet = Collector::new(0);
        let sink = if checks.faces { &mut found } else { &mut quiet };
        boundary = faces(mesh, sink);
    }
    boundary_checks(mesh, &boundary, checks, &mut found);
    if checks.duplicates {
        let tolerance = checks.tolerance * diagonal(&mesh.points, &used);
        let node = |at: usize| mesh.node_ids[at].to_string();
        duplicates(&mesh.points, &used, tolerance, &node, &mut found);
    }
    if checks.edge_angles && shapes.bad == 0 {
        let outer = boundary
            .triangles
            .iter()
            .zip(&boundary.outer)
            .filter(|(_, outer)| **outer);
        edge_sums(mesh, outer.map(|(triangle, _)| *triangle), &mut found);
    } else if checks.edge_angles {
        found.note("angle sums skipped: the mesh has bad tetrahedra".to_string());
    }
    if let (true, Some(surface)) = (checks.reference, reference) {
        let tolerance = checks.tolerance * diagonal(&mesh.points, &used);
        compare(
            mesh,
            &boundary,
            surface,
            volume,
            [tolerance, checks.volume_tolerance],
            &mut found,
        );
    }
    found.finish(start.elapsed().as_secs_f64())
}

/// Checks a mesh of the mesher against its own shells, the input surface
/// with the splits of the recovery.
pub fn validate_mesh(mesh: &Mesh, checks: &Checks) -> Report {
    let tets = TetMesh::from_mesh(mesh);
    let shells = Surface::from_shells(mesh);
    validate(&tets, Some(&shells), checks)
}
