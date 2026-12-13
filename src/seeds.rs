// tet-mesher - src/seeds.rs
// Interior points of a part, spaced by the size field.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! An octree over the box of the part splits every cell whose edge exceeds
//! the local length. The centre of each leaf inside the part, moved by a
//! small fixed pseudo-random amount so no four points share a sphere by
//! construction, becomes a point when no earlier point, surface point
//! included, lies closer than `SPACING` times the local length and the point
//! lies in no diametral ball of a surface triangle.

use crate::balls::Balls;
use crate::field::SizeField;
use crate::solid::Solid;

/// Points keep at least this share of the local length to each other.
pub const SPACING: f64 = 0.75;
/// Points keep at least this share of the local length to the surface points.
pub const CLEARANCE: f64 = 0.7;
/// Depth of the octree, at most.
const DEPTH: usize = 14;
/// Leaves, at most.
const LEAVES: usize = 2_000_000;
/// Share of the local length by which a leaf centre moves.
const JITTER: f64 = 0.12;

/// Points of a hash grid for nearest neighbour queries within a radius.
pub struct Grid {
    cell: f64,
    cells: std::collections::HashMap<[i64; 3], Vec<[f64; 3]>>,
}

impl Grid {
    pub fn new(cell: f64) -> Grid {
        Grid {
            cell,
            cells: std::collections::HashMap::new(),
        }
    }

    fn key(&self, point: [f64; 3]) -> [i64; 3] {
        point.map(|value| (value / self.cell).floor() as i64)
    }

    pub fn add(&mut self, point: [f64; 3]) {
        let key = self.key(point);
        self.cells.entry(key).or_default().push(point);
    }

    /// Whether a point lies closer than `radius` to `point`. A radius of
    /// many cells visits the occupied cells instead of every cell in reach,
    /// so the cost stays bounded by the points in the grid.
    pub fn near(&self, point: [f64; 3], radius: f64) -> bool {
        let reach = (radius / self.cell).ceil() as i64;
        let center = self.key(point);
        let close = |other: &[f64; 3]| {
            let d: f64 = (0..3).map(|axis| (other[axis] - point[axis]).powi(2)).sum();
            d < radius * radius
        };
        let span = (2 * reach + 1) as f64;
        if span.powi(3) > self.cells.len() as f64 {
            let within =
                |key: &[i64; 3]| (0..3).all(|axis| (key[axis] - center[axis]).abs() <= reach);
            return self
                .cells
                .iter()
                .filter(|(key, _)| within(key))
                .any(|(_, points)| points.iter().any(close));
        }
        for dx in -reach..=reach {
            for dy in -reach..=reach {
                for dz in -reach..=reach {
                    let key = [center[0] + dx, center[1] + dy, center[2] + dz];
                    let Some(points) = self.cells.get(&key) else {
                        continue;
                    };
                    if points.iter().any(close) {
                        return true;
                    }
                }
            }
        }
        false
    }
}

/// A fixed pseudo-random number in -1..1 from an integer.
fn noise(seed: u64) -> f64 {
    let mut value = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32_D192_ED03;
    value ^= value >> 29;
    value = value.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    value ^= value >> 32;
    (value as f64 / u64::MAX as f64) * 2.0 - 1.0
}

/// Leaves of the octree: centre and half edge.
fn leaves(field: &dyn SizeField, low: [f64; 3], high: [f64; 3]) -> Vec<([f64; 3], f64)> {
    let half = (0..3)
        .map(|axis| high[axis] - low[axis])
        .fold(0.0, f64::max)
        / 2.0;
    let center = [0, 1, 2].map(|axis| 0.5 * (low[axis] + high[axis]));
    let mut stack = vec![(center, half, 0usize)];
    let mut result = Vec::new();
    while let Some((center, half, depth)) = stack.pop() {
        if result.len() + stack.len() > LEAVES {
            break;
        }
        let outside =
            (0..3).any(|axis| center[axis] + half < low[axis] || center[axis] - half > high[axis]);
        if outside {
            continue;
        }
        if 2.0 * half > field.size_at(center) && depth < DEPTH {
            for corner in 0..8 {
                let sign = |bit: usize| if corner >> bit & 1 == 1 { 0.5 } else { -0.5 };
                let child = [0, 1, 2].map(|axis| center[axis] + sign(axis) * half);
                stack.push((child, half / 2.0, depth + 1));
            }
        } else {
            result.push((center, half));
        }
    }
    result
}

/// Interior points of the part with the surface points `surface`.
pub fn seeds(
    field: &dyn SizeField,
    solid: &Solid,
    surface: &[[f64; 3]],
    balls: &Balls,
) -> Vec<[f64; 3]> {
    let low = [0, 1, 2].map(|axis| surface.iter().map(|p| p[axis]).fold(f64::MAX, f64::min));
    let high = [0, 1, 2].map(|axis| surface.iter().map(|p| p[axis]).fold(f64::MIN, f64::max));
    let mut boundary = Grid::new(field.smallest());
    for point in surface {
        boundary.add(*point);
    }
    let mut placed = Grid::new(field.smallest());
    let mut cells = leaves(field, low, high);
    cells.sort_by(|a, b| b.1.total_cmp(&a.1));
    let mut result = Vec::new();
    for (index, (center, _)) in cells.iter().enumerate() {
        let size = field.size_at(*center);
        let shift = |axis: u64| JITTER * size * noise(4 * index as u64 + axis);
        let point = [
            center[0] + shift(0),
            center[1] + shift(1),
            center[2] + shift(2),
        ];
        if !solid.inside(point) || balls.inside(point, 1.0) {
            continue;
        }
        if boundary.near(point, CLEARANCE * size) || placed.near(point, SPACING * size) {
            continue;
        }
        placed.add(point);
        result.push(point);
    }
    result
}
