// tet-mesher - src/lib.rs
// Linear tetrahedral meshes of closed triangle surfaces, graded by a size field.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! `tet-mesher` fills closed triangle shells with linear tetrahedra. Each
//! shell bounds one part; parts that touch share the points and triangles
//! of their common face and get matching meshes there.
//!
//! The pipeline: interior points from an octree graded by a [`SizeField`],
//! Delaunay insertion of all points in Morton order with exact predicates,
//! recovery of the surface triangles by edge splits, a flood that keeps the
//! tetrahedra inside each shell, and quality improvement by flips,
//! smoothing of the interior points and peeling of flat tetrahedra on free
//! surfaces.
//!
//! [`formats`] reads surfaces from STL and OFF files and reads and writes
//! tetrahedral meshes as CalculiX/Abaqus input decks and Gmsh files;
//! [`check`] validates surfaces and meshes, also those of other tools. The
//! command line program `tet-mesh` puts both in front of the mesher.
//!
//! ```
//! use tet_mesher::{mesh, Input, Options, Shell, UniformSize};
//!
//! let points = vec![
//!     [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0],
//!     [0.0, 0.0, 1.0], [1.0, 0.0, 1.0], [1.0, 1.0, 1.0], [0.0, 1.0, 1.0],
//! ];
//! let triangles = vec![
//!     [0, 2, 1], [0, 3, 2], [4, 5, 6], [4, 6, 7],
//!     [0, 1, 5], [0, 5, 4], [2, 3, 7], [2, 7, 6],
//!     [1, 2, 6], [1, 6, 5], [0, 4, 7], [0, 7, 3],
//! ];
//! let input = Input { points, shells: vec![Shell::new(0, triangles)] };
//! let (result, report) = mesh(&input, &UniformSize::new(0.3), &Options::default())?;
//! assert_eq!(result.blocks[0].tets.len(), report.tets);
//! # Ok::<(), tet_mesher::Error>(())
//! ```

// Index loops over parallel arrays of tetrahedra, neighbours and marks
// read more clearly than zipped iterators.
#![allow(clippy::needless_range_loop)]

mod balls;
mod boundary;
pub mod check;
mod classify;
mod delaunay;
mod error;
mod field;
mod flat;
mod flip;
pub mod formats;
mod improve;
mod input;
mod insert;
mod lawson;
mod peel;
mod quality;
mod recover;
mod seeds;
pub mod shape;
mod shell;
mod smooth;
mod solid;
mod star;
mod stuck;
mod trace;
mod volume;
mod work;

use std::fmt;

pub use error::Error;
pub use field::{SizeField, UniformSize};
pub use improve::{fixed, improve, polish, Angles, Improvement};
pub use input::{Input, Options, DEFAULT_POINT_LIMIT};
pub use quality::{closed, enclosed_volume, open_edges};
pub use shell::{Face, Shell};
pub use volume::{tetrahedralize, Block, Mesh};

/// Counts of a finished mesh and what the improvement did.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Report {
    /// Points of the mesh, input points included.
    pub points: usize,
    /// Tetrahedra over all parts.
    pub tets: usize,
    /// Points the recovery of the surface added.
    pub recovered: usize,
    /// Rounds of the recovery.
    pub rounds: usize,
    pub improvement: Improvement,
}

impl fmt::Display for Report {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            out,
            "{} points, {} tets, {} recovered in {} rounds; {}",
            self.points, self.tets, self.recovered, self.rounds, self.improvement
        )
    }
}

/// Tetrahedralizes the input and improves the quality of the mesh.
pub fn mesh(
    input: &Input,
    field: &dyn SizeField,
    options: &Options,
) -> Result<(Mesh, Report), Error> {
    let mut result = tetrahedralize(input, field, options)?;
    let improvement = improve(&mut result);
    let report = Report {
        points: result.points.len(),
        tets: result.tet_count(),
        recovered: result.recovered,
        rounds: result.rounds,
        improvement,
    };
    Ok((result, report))
}
