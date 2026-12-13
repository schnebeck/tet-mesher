// tet-mesher - tests/common/mod.rs
// Box surfaces on a grid and the checks every mesh must pass.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A box surface is a grid of squares on each of its six faces, every
//! square split along the same diagonal. Points are looked up by their grid
//! coordinates, so two boxes that touch share the points and triangles of
//! their common face.

#![allow(dead_code)]

use std::collections::{HashMap, HashSet};

use tet_mesher::formats::Surface;
use tet_mesher::shape::volume6;
use tet_mesher::{enclosed_volume, Input, Mesh, Shell};

/// Relative tolerance of the volume checks.
pub const VOLUME: f64 = 1e-9;

/// Points of several box surfaces on one common grid of spacing `step`.
pub struct Builder {
    pub step: f64,
    pub points: Vec<[f64; 3]>,
    keys: HashMap<[i64; 3], usize>,
}

impl Builder {
    pub fn new(step: f64) -> Builder {
        Builder {
            step,
            points: Vec::new(),
            keys: HashMap::new(),
        }
    }

    fn point(&mut self, key: [i64; 3]) -> usize {
        let next = self.points.len();
        let index = *self.keys.entry(key).or_insert(next);
        if index == next {
            self.points.push(key.map(|value| value as f64 * self.step));
        }
        index
    }

    /// The outward shell of the box from grid corner `low` to `high`.
    pub fn cuboid(&mut self, part: usize, low: [i64; 3], high: [i64; 3]) -> Shell {
        let mut triangles = Vec::new();
        for axis in 0..3 {
            let [u, v] = [(axis + 1) % 3, (axis + 2) % 3];
            for (side, sign) in [(low[axis], -1.0), (high[axis], 1.0)] {
                for i in low[u]..high[u] {
                    for j in low[v]..high[v] {
                        let corner = |di: i64, dj: i64| {
                            let mut key = [0; 3];
                            key[axis] = side;
                            key[u] = i + di;
                            key[v] = j + dj;
                            key
                        };
                        let quad = [corner(0, 0), corner(1, 0), corner(1, 1), corner(0, 1)];
                        let [a, b, c, d] = quad.map(|key| self.point(key));
                        // The corners turn counterclockwise around +axis.
                        let turn = if sign > 0.0 {
                            [[a, b, c], [a, c, d]]
                        } else {
                            [[a, c, b], [a, d, c]]
                        };
                        triangles.extend(turn);
                    }
                }
            }
        }
        Shell::new(part, triangles)
    }

    /// One shell of two touching shells: the triangles they share drop out.
    pub fn union(part: usize, first: Shell, second: Shell) -> Shell {
        let key = |triangle: &[usize; 3]| {
            let mut key = *triangle;
            key.sort_unstable();
            key
        };
        let one: HashSet<[usize; 3]> = first.triangles.iter().map(key).collect();
        let two: HashSet<[usize; 3]> = second.triangles.iter().map(key).collect();
        let mut triangles: Vec<[usize; 3]> = first.triangles.clone();
        triangles.extend(second.triangles);
        triangles
            .retain(|triangle| !(one.contains(&key(triangle)) && two.contains(&key(triangle))));
        Shell::new(part, triangles)
    }

    pub fn input(self, shells: Vec<Shell>) -> Input {
        Input {
            points: self.points,
            shells,
        }
    }
}

/// Sorted corners of the face opposite `skip`.
fn face(tet: [usize; 4], skip: usize) -> [usize; 3] {
    let mut corners: Vec<usize> = (0..4).filter(|at| *at != skip).map(|at| tet[at]).collect();
    corners.sort_unstable();
    [corners[0], corners[1], corners[2]]
}

/// Sum of the tetrahedron volumes of the block.
pub fn block_volume(mesh: &Mesh, block: usize) -> f64 {
    let tets = &mesh.blocks[block].tets;
    let six: f64 = tets
        .iter()
        .map(|tet| volume6(tet.map(|at| mesh.points[at])))
        .sum();
    six / 6.0
}

/// Every tetrahedron has a positive volume.
pub fn assert_positive(mesh: &Mesh) {
    for block in &mesh.blocks {
        for tet in &block.tets {
            let six = volume6(tet.map(|at| mesh.points[at]));
            assert!(six > 0.0, "tetrahedron {tet:?} has the volume {six}");
        }
    }
}

/// Every block fills the volume its input shell encloses.
pub fn assert_volumes(mesh: &Mesh, input: &Input) {
    for (index, shell) in input.shells.iter().enumerate() {
        let expected = enclosed_volume(&input.points, shell);
        let found = block_volume(mesh, index);
        let error = (found - expected).abs() / expected.abs();
        assert!(error < VOLUME, "block {index}: {found} for {expected}");
    }
}

/// Every shell triangle is a face of a tetrahedron of its block.
pub fn assert_faces(mesh: &Mesh) {
    for (shell, block) in mesh.shells.iter().zip(&mesh.blocks) {
        let mut faces = HashSet::new();
        for tet in &block.tets {
            for skip in 0..4 {
                faces.insert(face(*tet, skip));
            }
        }
        for triangle in &shell.triangles {
            let mut key = *triangle;
            key.sort_unstable();
            assert!(faces.contains(&key), "triangle {triangle:?} is no face");
        }
    }
}

/// The surface of the box from `low` to `high` on a grid of spacing 1, one shell.
pub fn box_surface(low: [i64; 3], high: [i64; 3]) -> Surface {
    let mut builder = Builder::new(1.0);
    let shell = builder.cuboid(0, low, high);
    let input = builder.input(vec![shell]);
    let shells = vec![0; input.shells[0].triangles.len()];
    Surface {
        points: input.points,
        triangles: input.shells[0].triangles.clone(),
        shells,
    }
}
