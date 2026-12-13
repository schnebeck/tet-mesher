// tet-mesher - src/balls.rs
// Diametral balls of the surface triangles, to keep interior points out of them.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A surface triangle is a face of the Delaunay tetrahedralisation when no
//! point lies inside its diametral ball, the smallest ball through its three
//! corners. Interior points that would lie in such a ball are dropped, so the
//! recovery only has to deal with surface points near each other.

use std::collections::HashMap;

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Centre and radius of the circle through the three corners.
pub fn circumball(corners: [[f64; 3]; 3]) -> Option<([f64; 3], f64)> {
    let [a, b, c] = corners;
    let ab = sub(b, a);
    let ac = sub(c, a);
    let normal = cross(ab, ac);
    let area2 = dot(normal, normal);
    if area2 <= 0.0 {
        return None;
    }
    let first = cross(normal, ab).map(|value| value * dot(ac, ac));
    let second = cross(ac, normal).map(|value| value * dot(ab, ab));
    let offset = [0, 1, 2].map(|axis| (first[axis] + second[axis]) / (2.0 * area2));
    let center = [0, 1, 2].map(|axis| a[axis] + offset[axis]);
    Some((center, dot(offset, offset).sqrt()))
}

/// Largest radius of a ball in grid cells.
const WIDEST: f64 = 4.0;

pub struct Balls {
    cell: f64,
    cells: HashMap<[i64; 3], Vec<([f64; 3], f64)>>,
}

impl Balls {
    /// Balls of the triangles; `cell` is the grid spacing, best near the
    /// largest radius so a ball covers few cells.
    pub fn new(triangles: impl Iterator<Item = [[f64; 3]; 3]>, cell: f64) -> Balls {
        let mut balls = Balls {
            cell,
            cells: HashMap::new(),
        };
        for corners in triangles {
            let Some((center, radius)) = circumball(corners) else {
                continue;
            };
            // A nearly straight triangle has a ball far larger than the
            // mesh around it; the recovery deals with its points instead.
            if radius > WIDEST * cell {
                continue;
            }
            let low = center.map(|value| ((value - radius) / cell).floor() as i64);
            let high = center.map(|value| ((value + radius) / cell).floor() as i64);
            for x in low[0]..=high[0] {
                for y in low[1]..=high[1] {
                    for z in low[2]..=high[2] {
                        balls
                            .cells
                            .entry([x, y, z])
                            .or_default()
                            .push((center, radius));
                    }
                }
            }
        }
        balls
    }

    /// Whether `point` lies inside a ball, shrunk by `margin` as share of its radius.
    pub fn inside(&self, point: [f64; 3], margin: f64) -> bool {
        let key = point.map(|value| (value / self.cell).floor() as i64);
        let Some(balls) = self.cells.get(&key) else {
            return false;
        };
        balls.iter().any(|(center, radius)| {
            let offset = sub(point, *center);
            dot(offset, offset) < (radius * margin).powi(2)
        })
    }
}
