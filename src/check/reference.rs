// tet-mesher - src/check/reference.rs
// Comparison of the mesh boundary with the surface it was meshed from.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The mesher splits surface triangles at computed midpoints, which lie on
//! the surface only up to rounding, so the comparison uses a distance
//! tolerance: every boundary face of every part must have its corners and
//! its centroid on the reference surface, and every reference triangle its
//! corners and centroid on the boundary. The boundary area must equal the
//! reference area and the summed tetrahedron volume the volume the shells
//! enclose, each within the relative volume tolerance. Overlapping
//! tetrahedra raise the summed volume above the enclosed one.

use crate::formats::{Surface, TetMesh};

use super::locate::Locator;
use super::report::{Collector, Kind};
use super::tets::Boundary;

type P = [f64; 3];

fn area(t: [P; 3]) -> f64 {
    let u = [0, 1, 2].map(|axis| t[1][axis] - t[0][axis]);
    let v = [0, 1, 2].map(|axis| t[2][axis] - t[0][axis]);
    let n = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    0.5 * (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt()
}

fn probes(t: [P; 3]) -> [P; 4] {
    let centroid = [0, 1, 2].map(|axis| (t[0][axis] + t[1][axis] + t[2][axis]) / 3.0);
    [t[0], t[1], t[2], centroid]
}

fn enclosed(surface: &Surface) -> f64 {
    let mut volumes = vec![0.0; surface.shell_count()];
    for (triangle, shell) in surface.triangles.iter().zip(&surface.shells) {
        let [a, b, c] = triangle.map(|at| surface.points[at]);
        let cross = [
            b[1] * c[2] - b[2] * c[1],
            b[2] * c[0] - b[0] * c[2],
            b[0] * c[1] - b[1] * c[0],
        ];
        volumes[*shell] += (a[0] * cross[0] + a[1] * cross[1] + a[2] * cross[2]) / 6.0;
    }
    volumes.iter().map(|volume| volume.abs()).sum()
}

fn mismatch(found: &mut Collector, what: &str, mesh: f64, reference: f64, limit: f64) {
    let relative = (mesh - reference).abs() / reference.abs().max(f64::MIN_POSITIVE);
    found.note(format!(
        "{what}: mesh {mesh:.9e}, reference {reference:.9e}, relative difference {relative:.2e}"
    ));
    if relative > limit {
        found.add(Kind::Mismatch, || {
            format!("{what} differs by {relative:.2e}")
        });
    }
}

/// Compares the boundary and the volume of the mesh with the reference.
pub fn compare(
    mesh: &TetMesh,
    boundary: &Boundary,
    reference: &Surface,
    volume: f64,
    [tolerance, relative]: [f64; 2],
    found: &mut Collector,
) {
    let on_reference = Locator::new(&reference.points, &reference.triangles, tolerance);
    let mut boundary_area = 0.0;
    for (at, triangle) in boundary.triangles.iter().enumerate() {
        let corners = triangle.map(|node| mesh.points[node]);
        boundary_area += area(corners);
        if !probes(corners)
            .iter()
            .all(|probe| on_reference.near(*probe))
        {
            found.add(Kind::OffSurface, || {
                let ids = triangle.map(|node| mesh.node_ids[node]);
                let tet = mesh.tet_ids[boundary.owners[at]];
                format!("face {} {} {} of tetrahedron {tet}", ids[0], ids[1], ids[2])
            });
        }
    }
    let on_boundary = Locator::new(&mesh.points, &boundary.triangles, tolerance);
    let mut reference_area = 0.0;
    for (at, triangle) in reference.triangles.iter().enumerate() {
        let corners = triangle.map(|node| reference.points[node]);
        reference_area += area(corners);
        if !probes(corners).iter().all(|probe| on_boundary.near(*probe)) {
            found.add(Kind::Uncovered, || format!("reference triangle {}", at + 1));
        }
    }
    mismatch(
        found,
        "boundary area",
        boundary_area,
        reference_area,
        relative,
    );
    mismatch(found, "volume", volume, enclosed(reference), relative);
}
