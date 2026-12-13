// tet-mesher - src/work.rs
// The tetrahedralisation of one part with its point numbering.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every part has a Delaunay tetrahedralisation of its own; points that two
//! parts share (contact faces, bonded structures) are inserted into both.
//! `global` turns the numbering of the tetrahedralisation, counted from its
//! first caller point, into the numbering of the volume.

use std::collections::HashSet;

use crate::delaunay::{Delaunay, CORNERS};
use crate::error::Error;
use crate::insert::Inserted;

#[derive(Debug, Clone)]
pub struct Work {
    pub delaunay: Delaunay,
    pub global: Vec<usize>,
}

/// A triangle with sorted corners.
pub fn sorted(mut face: [usize; 3]) -> [usize; 3] {
    face.sort_unstable();
    face
}

impl Work {
    pub fn new(low: [f64; 3], high: [f64; 3]) -> Work {
        let pad = (0..3)
            .map(|axis| high[axis] - low[axis])
            .fold(1.0, f64::max);
        let low = low.map(|value| value - pad);
        let high = high.map(|value| value + pad);
        Work {
            delaunay: Delaunay::new(low, high),
            global: Vec::new(),
        }
    }

    /// Inserts the volume point `at` with the coordinates `point`.
    pub fn add(&mut self, at: usize, point: [f64; 3]) -> Result<(), Error> {
        match self.delaunay.insert(point)? {
            Inserted::New(local) => {
                debug_assert_eq!(local as usize, self.global.len());
                self.global.push(at);
                Ok(())
            }
            Inserted::Same(_) => Err(Error::Triangulation),
        }
    }

    /// Mesh number of a corner, none for a corner of the enclosing tetrahedron.
    pub fn corner(&self, corner: u32) -> Option<usize> {
        if corner < CORNERS {
            return None;
        }
        Some(self.global[(corner - CORNERS) as usize])
    }

    /// The face of `tet` opposite `skip` in volume numbering, if it has no
    /// corner of the enclosing tetrahedron.
    pub fn face(&self, tet: usize, skip: usize) -> Option<[usize; 3]> {
        let corners = self.delaunay.tets[tet];
        let mut face = [0usize; 3];
        let mut at = 0;
        for (index, corner) in corners.iter().enumerate() {
            if index != skip {
                face[at] = self.corner(*corner)?;
                at += 1;
            }
        }
        Some(sorted(face))
    }

    /// All faces of living tetrahedra, sorted, in volume numbering.
    pub fn faces(&self) -> HashSet<[usize; 3]> {
        let mut faces = HashSet::new();
        for tet in 0..self.delaunay.tets.len() {
            if !self.delaunay.alive[tet] {
                continue;
            }
            for skip in 0..4 {
                if let Some(face) = self.face(tet, skip) {
                    faces.insert(face);
                }
            }
        }
        faces
    }
}
