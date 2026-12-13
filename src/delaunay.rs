// tet-mesher - src/delaunay.rs
// Delaunay tetrahedralisation by Bowyer-Watson insertion with exact predicates.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The tetrahedralisation starts from one large tetrahedron around all
//! points; its four corners are the first four points and vanish at the end.
//! Every tetrahedron is positively oriented for orient3d, which counts the
//! fourth corner below the counterclockwise face of the first three; the
//! tetrahedra handed out of a part swap their first two corners so the
//! triple product of their edges from the first corner is positive. The
//! neighbour at index i lies across the face opposite corner i. A point is
//! found by a walk from the last tetrahedron, then the cavity of all
//! tetrahedra whose circumsphere holds it strictly is replaced by the fan of
//! its boundary faces. A boundary face that the point does not see from the
//! inside (a point in the plane of the face) takes the tetrahedron beyond the
//! face into the cavity, so every new tetrahedron is positive.

use robust::{insphere, orient3d, Coord3D};

use crate::error::Error;

/// Marks a missing neighbour.
pub const NONE: u32 = u32::MAX;
/// Corners of the enclosing tetrahedron at the start of the point list.
pub const CORNERS: u32 = 4;
/// Steps of a walk, at most, beyond the number of tetrahedra.
const WALK_SPARE: usize = 1000;
/// Widenings of one cavity, at most.
const WIDEN: usize = 64;

fn coord(point: [f64; 3]) -> Coord3D<f64> {
    Coord3D {
        x: point[0],
        y: point[1],
        z: point[2],
    }
}

/// Positive when `d` lies on the positive side of the face a, b, c.
pub fn orient(a: [f64; 3], b: [f64; 3], c: [f64; 3], d: [f64; 3]) -> f64 {
    orient3d(coord(a), coord(b), coord(c), coord(d))
}

/// Positive when `e` lies strictly inside the sphere of the positive a, b, c, d.
pub fn sphere(a: [f64; 3], b: [f64; 3], c: [f64; 3], d: [f64; 3], e: [f64; 3]) -> f64 {
    insphere(coord(a), coord(b), coord(c), coord(d), coord(e))
}

#[derive(Debug, Clone, Default)]
pub struct Delaunay {
    pub points: Vec<[f64; 3]>,
    pub tets: Vec<[u32; 4]>,
    pub adjacent: Vec<[u32; 4]>,
    pub alive: Vec<bool>,
    pub(crate) free: Vec<u32>,
    pub(crate) stamp: Vec<u32>,
    pub(crate) round: u32,
    pub(crate) last: u32,
}

impl Delaunay {
    /// An empty tetrahedralisation for points within the box `low`..`high`.
    pub fn new(low: [f64; 3], high: [f64; 3]) -> Delaunay {
        let center = [0, 1, 2].map(|axis| 0.5 * (low[axis] + high[axis]));
        let radius = (0..3)
            .map(|axis| (high[axis] - low[axis]).powi(2))
            .sum::<f64>()
            .sqrt()
            .max(1.0);
        let scale = 20.0 * radius * 3f64.sqrt();
        let signs = [
            [1.0, 1.0, 1.0],
            [1.0, -1.0, -1.0],
            [-1.0, 1.0, -1.0],
            [-1.0, -1.0, 1.0],
        ];
        let points: Vec<[f64; 3]> = signs
            .iter()
            .map(|sign| [0, 1, 2].map(|axis| center[axis] + scale * sign[axis]))
            .collect();
        let mut first = [0, 1, 2, 3];
        if orient(points[0], points[1], points[2], points[3]) < 0.0 {
            first.swap(0, 1);
        }
        Delaunay {
            points,
            tets: vec![first],
            adjacent: vec![[NONE; 4]],
            alive: vec![true],
            free: Vec::new(),
            stamp: vec![0],
            round: 0,
            last: 0,
        }
    }

    /// Corner points of the tetrahedron `tet` with corner `at` moved to `point`.
    pub(crate) fn corners_with(&self, tet: u32, at: usize, point: [f64; 3]) -> [[f64; 3]; 4] {
        let mut corners = self.tets[tet as usize].map(|corner| self.points[corner as usize]);
        corners[at] = point;
        corners
    }

    /// Orientation of the tetrahedron `tet` with corner `at` moved to `point`.
    pub(crate) fn seen(&self, tet: u32, at: usize, point: [f64; 3]) -> f64 {
        let [a, b, c, d] = self.corners_with(tet, at, point);
        orient(a, b, c, d)
    }

    /// Strictly inside the circumsphere of `tet`.
    pub(crate) fn holds(&self, tet: u32, point: [f64; 3]) -> bool {
        let [a, b, c, d] = self.tets[tet as usize].map(|corner| self.points[corner as usize]);
        sphere(a, b, c, d, point) > 0.0
    }

    /// The tetrahedron that holds `point`, by a walk from the last one.
    pub fn locate(&self, point: [f64; 3]) -> Result<u32, Error> {
        let mut tet = self.last;
        if !self.alive[tet as usize] {
            tet = self
                .alive
                .iter()
                .position(|alive| *alive)
                .ok_or(Error::Triangulation)? as u32;
        }
        let limit = self.tets.len() + WALK_SPARE;
        for step in 0..limit {
            let mut moved = false;
            for turn in 0..4 {
                let at = (turn + step) % 4;
                if self.seen(tet, at, point) < 0.0 {
                    let next = self.adjacent[tet as usize][at];
                    if next == NONE {
                        return Err(Error::Triangulation);
                    }
                    tet = next;
                    moved = true;
                    break;
                }
            }
            if !moved {
                return Ok(tet);
            }
        }
        self.scan(point)
    }

    /// The tetrahedron that holds `point`, by looking at all of them.
    fn scan(&self, point: [f64; 3]) -> Result<u32, Error> {
        let holds = |tet: usize| (0..4).all(|at| self.seen(tet as u32, at, point) >= 0.0);
        let found = (0..self.tets.len()).find(|tet| self.alive[*tet] && holds(*tet));
        found.map(|tet| tet as u32).ok_or(Error::Triangulation)
    }

    /// The widening limit of one cavity.
    pub(crate) const fn widen_limit() -> usize {
        WIDEN
    }
}
