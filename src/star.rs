// tet-mesher - src/star.rs
// Tetrahedra of one block with the tetrahedra around every point.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Tetrahedra of one block with the tetrahedra around every point, for
//! local changes of the mesh.

use std::collections::HashMap;

use crate::shape::smallest_dihedral;

#[derive(Debug, Clone, Default)]
pub struct Star {
    pub tets: Vec<[usize; 4]>,
    pub alive: Vec<bool>,
    pub around: HashMap<usize, Vec<usize>>,
}

impl Star {
    pub fn new(tets: &[[usize; 4]]) -> Star {
        let mut star = Star::default();
        for tet in tets {
            star.add(*tet);
        }
        star
    }

    pub fn add(&mut self, tet: [usize; 4]) -> usize {
        let id = self.tets.len();
        self.tets.push(tet);
        self.alive.push(true);
        for corner in tet {
            self.around.entry(corner).or_default().push(id);
        }
        id
    }

    pub fn remove(&mut self, id: usize) {
        self.alive[id] = false;
        for corner in self.tets[id] {
            if let Some(list) = self.around.get_mut(&corner) {
                list.retain(|other| *other != id);
            }
        }
    }

    /// Living tetrahedra that hold all the points.
    pub fn holding(&self, points: &[usize]) -> Vec<usize> {
        let Some(first) = self.around.get(&points[0]) else {
            return Vec::new();
        };
        first
            .iter()
            .copied()
            .filter(|id| {
                points[1..]
                    .iter()
                    .all(|point| self.tets[*id].contains(point))
            })
            .collect()
    }

    /// The living tetrahedra in their stored order.
    pub fn living(&self) -> Vec<[usize; 4]> {
        self.tets
            .iter()
            .zip(&self.alive)
            .filter(|(_, alive)| **alive)
            .map(|(tet, _)| *tet)
            .collect()
    }
}

/// Smallest dihedral angle of the tetrahedron over the coordinates.
pub fn angle(points: &[[f64; 3]], tet: [usize; 4]) -> f64 {
    smallest_dihedral(tet.map(|at| points[at]))
}

/// Smallest dihedral angle among the tetrahedra.
pub fn worst(points: &[[f64; 3]], tets: &[[usize; 4]]) -> f64 {
    tets.iter()
        .map(|tet| angle(points, *tet))
        .fold(180.0, f64::min)
}
