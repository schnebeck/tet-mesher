// tet-mesher - src/shell.rs
// Closed triangle shells of the input and the kind of their triangles.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The kind of a triangle follows from its corners: a triangle whose
//! projection onto the x-z plane has no area is a wall, every other one
//! faces down or up by the sign of the y part of its normal. Splitting a
//! triangle at the midpoint of an edge keeps the kind of both halves, so
//! the kind is looked up from the corners wherever it is needed.

/// A closed, consistently oriented triangle surface that bounds one part.
/// The corners index the common point list, so two parts that touch share
/// the points and triangles of their common face.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shell {
    /// Number of the part the shell bounds; the tetrahedra inside carry it.
    pub part: usize,
    /// Triangles over the common point list.
    pub triangles: Vec<[usize; 3]>,
}

impl Shell {
    /// A shell of the part `part` with the triangles `triangles`.
    pub fn new(part: usize, triangles: Vec<[usize; 3]>) -> Shell {
        Shell { part, triangles }
    }
}

/// Kind of a shell triangle: facing down or up, or a wall parallel to y.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Face {
    Bottom,
    Top,
    Wall,
}

/// The kind of the triangle over the points.
pub(crate) fn face(points: &[[f64; 3]], triangle: [usize; 3]) -> Face {
    let [a, b, c] = triangle.map(|at| points[at]);
    let normal_y = (c[0] - a[0]) * (b[2] - a[2]) - (b[0] - a[0]) * (c[2] - a[2]);
    if normal_y > 0.0 {
        Face::Top
    } else if normal_y < 0.0 {
        Face::Bottom
    } else {
        Face::Wall
    }
}
