// tet-mesher - src/solid.rs
// Inside test for the closed surface of one part.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A ray from the point in +y crosses the surface an odd number of times
//! when the point lies inside. Walls are parallel to y and never cross such
//! a ray, so only the other triangles count; they sit in buckets of a plan
//! grid in x and z. The plan position is shifted by a tiny irrational amount
//! so the ray does not run through an edge of a triangulation on a regular
//! grid.

use crate::shell::{Face, Shell};

/// Buckets of the plan grid along each axis, at most.
const BUCKETS: usize = 256;

#[derive(Debug, Clone)]
pub struct Solid {
    low: [f64; 2],
    cell: f64,
    columns: usize,
    rows: usize,
    buckets: Vec<Vec<[[f64; 3]; 3]>>,
    nudge: [f64; 2],
}

fn plan_box(triangle: &[[f64; 3]; 3]) -> [f64; 4] {
    let xs = triangle.map(|point| point[0]);
    let zs = triangle.map(|point| point[2]);
    let min = |values: [f64; 3]| values.iter().copied().fold(f64::MAX, f64::min);
    let max = |values: [f64; 3]| values.iter().copied().fold(f64::MIN, f64::max);
    [min(xs), min(zs), max(xs), max(zs)]
}

impl Solid {
    pub fn new(points: &[[f64; 3]], shell: &Shell) -> Solid {
        let flat: Vec<[[f64; 3]; 3]> = shell
            .triangles
            .iter()
            .enumerate()
            .filter(|(at, _)| shell.face(points, *at) != Face::Wall)
            .map(|(_, triangle)| triangle.map(|point| points[point]))
            .collect();
        let boxes: Vec<[f64; 4]> = flat.iter().map(plan_box).collect();
        let low = [0, 1].map(|axis| boxes.iter().map(|b| b[axis]).fold(f64::MAX, f64::min));
        let high = [2, 3].map(|axis| boxes.iter().map(|b| b[axis]).fold(f64::MIN, f64::max));
        let span = (high[0] - low[0]).max(high[1] - low[1]).max(1e-9);
        let cell = span / BUCKETS as f64;
        let columns = ((high[0] - low[0]) / cell).ceil() as usize + 1;
        let rows = ((high[1] - low[1]) / cell).ceil() as usize + 1;
        let mut buckets = vec![Vec::new(); columns * rows];
        for (triangle, bounds) in flat.iter().zip(&boxes) {
            let from = [
                ((bounds[0] - low[0]) / cell) as usize,
                ((bounds[1] - low[1]) / cell) as usize,
            ];
            let to = [
                ((bounds[2] - low[0]) / cell) as usize,
                ((bounds[3] - low[1]) / cell) as usize,
            ];
            for column in from[0]..=to[0].min(columns - 1) {
                for row in from[1]..=to[1].min(rows - 1) {
                    buckets[row * columns + column].push(*triangle);
                }
            }
        }
        let nudge = [
            span * 1.3e-9 * std::f64::consts::PI,
            span * 1.7e-9 * std::f64::consts::E,
        ];
        Solid {
            low,
            cell,
            columns,
            rows,
            buckets,
            nudge,
        }
    }

    /// Whether `point` lies inside the closed surface.
    pub fn inside(&self, point: [f64; 3]) -> bool {
        let x = point[0] + self.nudge[0];
        let z = point[2] + self.nudge[1];
        let column = ((x - self.low[0]) / self.cell).floor();
        let row = ((z - self.low[1]) / self.cell).floor();
        if column < 0.0 || row < 0.0 {
            return false;
        }
        let (column, row) = (column as usize, row as usize);
        if column >= self.columns || row >= self.rows {
            return false;
        }
        let mut crossings = 0;
        for triangle in &self.buckets[row * self.columns + column] {
            if let Some(height) = above(triangle, x, z) {
                if height > point[1] {
                    crossings += 1;
                }
            }
        }
        crossings % 2 == 1
    }
}

/// Height of the flat triangle over the plan point, if the point lies in it.
fn above(triangle: &[[f64; 3]; 3], x: f64, z: f64) -> Option<f64> {
    let [a, b, c] = *triangle;
    let det = (b[0] - a[0]) * (c[2] - a[2]) - (c[0] - a[0]) * (b[2] - a[2]);
    if det.abs() < 1e-300 {
        return None;
    }
    let u = ((x - a[0]) * (c[2] - a[2]) - (c[0] - a[0]) * (z - a[2])) / det;
    let v = ((b[0] - a[0]) * (z - a[2]) - (x - a[0]) * (b[2] - a[2])) / det;
    if u < 0.0 || v < 0.0 || u + v > 1.0 {
        return None;
    }
    Some(a[1] + u * (b[1] - a[1]) + v * (c[1] - a[1]))
}
