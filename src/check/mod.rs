// tet-mesher - src/check/mod.rs
// Validation of triangle surfaces and tetrahedral meshes.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The checks find what makes a surface unfit for meshing or a mesh unfit
//! for a solver. [`Checks`] selects them, so a caller that validates after
//! every run can keep to the cheap ones. Every check is linear or near
//! linear in the size of the mesh: faces and edges are matched by sorting,
//! nodes by hashing, triangle pairs come from a uniform grid of their
//! boxes. Intersections are decided with exact predicates; the comparison
//! with a reference surface uses a distance tolerance (see `reference`).

mod angles;
mod exact;
mod grid;
mod locate;
mod nodes;
mod pairs;
mod reference;
mod report;
mod run;
mod surface;
mod tets;

pub use report::{Finding, Kind, Report};
pub use run::{validate, validate_mesh, validate_surface};

/// Which checks run, and their limits.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Checks {
    /// Degenerate triangles and open, non-manifold or inconsistently
    /// oriented edges of the surface, or of each part's boundary.
    pub edges: bool,
    /// Self-intersections and penetrations of the surface or the boundaries.
    pub intersections: bool,
    /// Inverted and degenerate tetrahedra.
    pub elements: bool,
    /// Nodes at the same place.
    pub duplicates: bool,
    /// Faces of more than two tetrahedra and folded faces.
    pub faces: bool,
    /// Angle sums around interior edges.
    pub edge_angles: bool,
    /// Boundary, area and volume against a reference surface, when one is given.
    pub reference: bool,
    /// Smallest dihedral angle in degrees below which a tetrahedron is degenerate.
    pub min_angle: f64,
    /// Distance tolerance for duplicate nodes and the reference, relative
    /// to the diagonal of the box around the nodes.
    pub tolerance: f64,
    /// Relative tolerance of volume and area against the reference.
    pub volume_tolerance: f64,
    /// Examples listed per kind of finding.
    pub listed: usize,
}

impl Default for Checks {
    /// All checks.
    fn default() -> Checks {
        Checks {
            edges: true,
            intersections: true,
            elements: true,
            duplicates: true,
            faces: true,
            edge_angles: true,
            reference: true,
            min_angle: 0.1,
            tolerance: 1e-9,
            volume_tolerance: 1e-6,
            listed: 10,
        }
    }
}

impl Checks {
    /// The checks that look at single elements, faces and nodes only:
    /// elements, faces, duplicates and edges; no intersections, angle sums
    /// or reference comparison.
    pub fn quick() -> Checks {
        Checks {
            intersections: false,
            edge_angles: false,
            reference: false,
            ..Checks::default()
        }
    }

    /// No check at all, a start for selecting single ones.
    pub fn none() -> Checks {
        Checks {
            edges: false,
            intersections: false,
            elements: false,
            duplicates: false,
            faces: false,
            edge_angles: false,
            reference: false,
            ..Checks::default()
        }
    }
}
