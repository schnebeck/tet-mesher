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
//! faces down or up by the sign of the y part of its normal. A caller that
//! builds its surface from flat faces and walls may give the kinds itself,
//! so that a wall which only approximates a surface parallel to y, such as
//! a cylinder with a slightly varying radius, stays a wall. Splitting a
//! triangle at the midpoint of an edge gives both halves the kind of the
//! triangle.

/// Kind of a shell triangle: facing down or up, or a wall parallel to y.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Face {
    Bottom,
    Top,
    Wall,
}

/// A closed, consistently oriented triangle surface that bounds one part.
/// The corners index the common point list, so two parts that touch share
/// the points and triangles of their common face.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shell {
    /// Number of the part the shell bounds; the tetrahedra inside carry it.
    pub part: usize,
    /// Triangles over the common point list.
    pub triangles: Vec<[usize; 3]>,
    /// Kind of every triangle as the caller gives it; without them the
    /// kinds follow from the corners.
    pub faces: Option<Vec<Face>>,
}

impl Shell {
    /// A shell of the part `part` with the triangles `triangles`.
    pub fn new(part: usize, triangles: Vec<[usize; 3]>) -> Shell {
        Shell {
            part,
            triangles,
            faces: None,
        }
    }

    /// The shell with the kind of every triangle given, in the order of
    /// the triangles.
    pub fn with_faces(mut self, faces: Vec<Face>) -> Shell {
        self.faces = Some(faces);
        self
    }

    /// The kind of the triangle at `at`.
    pub fn face(&self, points: &[[f64; 3]], at: usize) -> Face {
        match &self.faces {
            Some(faces) => faces[at],
            None => face(points, self.triangles[at]),
        }
    }

    /// Replaces the triangle at `at` by its halves `first` and `second`;
    /// `second` goes to the end and takes the kind of the triangle.
    pub(crate) fn split_at(&mut self, at: usize, first: [usize; 3], second: [usize; 3]) {
        self.triangles[at] = first;
        self.triangles.push(second);
        if let Some(faces) = &mut self.faces {
            let kind = faces[at];
            faces.push(kind);
        }
    }
}

/// The kind of the triangle over the points, from its corners.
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
