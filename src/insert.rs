// tet-mesher - src/insert.rs
// Insertion of one point into the Delaunay tetrahedralisation.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The cavity grows from the tetrahedron that holds the point across every
//! face whose neighbour has the point strictly inside its circumsphere. Its
//! boundary faces, each with the outer neighbour, get the point as new
//! corner; the new tetrahedra meet each other across the faces that hold
//! the point, found by the pair of corners they share besides it.

use crate::delaunay::{Delaunay, CORNERS, NONE};
use crate::error::Error;

/// A boundary face of the cavity: tetrahedron, corner opposite the face,
/// neighbour beyond it and the index of the face in that neighbour.
#[derive(Debug, Clone, Copy)]
struct Rim {
    tet: u32,
    at: usize,
    outer: u32,
    back: usize,
}

/// Outcome of an insertion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Inserted {
    /// The index of the new point, counted from the first caller point.
    New(u32),
    /// The point coincides with this earlier point.
    Same(u32),
}

/// The error of a failed insertion, with its reason in the trace.
fn fail(reason: &str) -> Error {
    crate::trace::line(|| format!("tet insertion: {reason}"));
    Error::Triangulation
}

impl Delaunay {
    fn mark(&mut self, tet: u32) {
        self.stamp[tet as usize] = self.round;
    }

    fn marked(&self, tet: u32) -> bool {
        self.stamp[tet as usize] == self.round
    }

    fn cavity(&mut self, start: u32, point: [f64; 3]) -> Vec<u32> {
        self.round += 1;
        self.mark(start);
        let mut cavity = vec![start];
        let mut at = 0;
        while at < cavity.len() {
            let tet = cavity[at];
            at += 1;
            for side in 0..4 {
                let next = self.adjacent[tet as usize][side];
                if next != NONE && !self.marked(next) && self.holds(next, point) {
                    self.mark(next);
                    cavity.push(next);
                }
            }
        }
        cavity
    }

    /// Boundary faces of the cavity; a face the point does not see adds its
    /// outer tetrahedron and the search starts again.
    fn rims(&mut self, cavity: &mut Vec<u32>, point: [f64; 3]) -> Result<Vec<Rim>, Error> {
        for _ in 0..Delaunay::widen_limit() {
            let mut rims = Vec::with_capacity(cavity.len() * 2);
            let mut blocked = None;
            for &tet in cavity.iter() {
                for at in 0..4 {
                    let outer = self.adjacent[tet as usize][at];
                    if outer != NONE && self.marked(outer) {
                        continue;
                    }
                    if self.seen(tet, at, point) <= 0.0 {
                        blocked = Some(outer);
                        break;
                    }
                    let back = if outer == NONE {
                        0
                    } else {
                        let faces = self.adjacent[outer as usize];
                        faces
                            .iter()
                            .position(|face| *face == tet)
                            .ok_or_else(|| fail("neighbour without way back"))?
                    };
                    rims.push(Rim {
                        tet,
                        at,
                        outer,
                        back,
                    });
                }
                if blocked.is_some() {
                    break;
                }
            }
            match blocked {
                None => return Ok(rims),
                Some(NONE) => return Err(fail("hull face does not see the point")),
                Some(outer) => {
                    self.mark(outer);
                    cavity.push(outer);
                }
            }
        }
        Err(fail("cavity widens without end"))
    }

    fn allocate(&mut self, tet: [u32; 4]) -> u32 {
        if let Some(slot) = self.free.pop() {
            self.tets[slot as usize] = tet;
            self.adjacent[slot as usize] = [NONE; 4];
            self.alive[slot as usize] = true;
            return slot;
        }
        self.tets.push(tet);
        self.adjacent.push([NONE; 4]);
        self.alive.push(true);
        self.stamp.push(0);
        (self.tets.len() - 1) as u32
    }

    /// Inserts `point` and returns its index counted from the first caller point.
    pub fn insert(&mut self, point: [f64; 3]) -> Result<Inserted, Error> {
        let start = self.locate(point)?;
        for corner in self.tets[start as usize] {
            if self.points[corner as usize] == point {
                return Ok(Inserted::Same(corner.wrapping_sub(CORNERS)));
            }
        }
        let mut cavity = self.cavity(start, point);
        let rims = self.rims(&mut cavity, point)?;
        let index = self.points.len() as u32;
        self.points.push(point);
        let mut inside = std::collections::HashSet::new();
        for &tet in &cavity {
            inside.extend(self.tets[tet as usize]);
        }
        let mut outside = std::collections::HashSet::new();
        for rim in &rims {
            let corners = self.tets[rim.tet as usize];
            outside.extend((0..4).filter(|at| *at != rim.at).map(|at| corners[at]));
        }
        if inside.iter().any(|corner| !outside.contains(corner)) {
            self.points.pop();
            return Err(fail("cavity swallows a corner"));
        }
        let old: Vec<[u32; 4]> = rims.iter().map(|rim| self.tets[rim.tet as usize]).collect();
        for &tet in &cavity {
            self.alive[tet as usize] = false;
            self.free.push(tet);
        }
        let mut faces: Vec<([u32; 2], u32, usize)> = Vec::with_capacity(rims.len() * 3);
        for (rim, corners) in rims.iter().zip(old) {
            let mut fresh = corners;
            fresh[rim.at] = index;
            let tet = self.allocate(fresh);
            self.adjacent[tet as usize][rim.at] = rim.outer;
            if rim.outer != NONE {
                self.adjacent[rim.outer as usize][rim.back] = tet;
            }
            for side in (0..4).filter(|side| *side != rim.at) {
                let mut pair: Vec<u32> = (0..4)
                    .filter(|other| *other != side && *other != rim.at)
                    .map(|other| fresh[other])
                    .collect();
                pair.sort_unstable();
                faces.push(([pair[0], pair[1]], tet, side));
            }
        }
        faces.sort_unstable_by_key(|face| face.0);
        for twin in faces.chunks(2) {
            if twin.len() != 2 || twin[0].0 != twin[1].0 {
                return Err(fail("cavity boundary is no sphere"));
            }
            self.adjacent[twin[0].1 as usize][twin[0].2] = twin[1].1;
            self.adjacent[twin[1].1 as usize][twin[1].2] = twin[0].1;
        }
        self.last = faces.first().map_or(self.last, |face| face.1);
        Ok(Inserted::New(index - CORNERS))
    }
}
