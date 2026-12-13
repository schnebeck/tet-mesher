// tet-mesher - src/check/locate.rs
// Distance queries from points to a set of triangles.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Each triangle is listed in the hash cells its box, widened by the
//! tolerance, covers; a query compares the point with the triangles of its
//! cell only. The closest point of a triangle follows the region test of
//! Ericson, Real-Time Collision Detection, section 5.1.5.

use std::collections::HashMap;

use super::grid::bounds;

type P = [f64; 3];

fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: P, b: P) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn along(a: P, edge: P, t: f64) -> P {
    [a[0] + t * edge[0], a[1] + t * edge[1], a[2] + t * edge[2]]
}

/// The point of the triangle closest to `p`.
pub fn closest(p: P, [a, b, c]: [P; 3]) -> P {
    let [ab, ac, ap] = [sub(b, a), sub(c, a), sub(p, a)];
    let [d1, d2] = [dot(ab, ap), dot(ac, ap)];
    if d1 <= 0.0 && d2 <= 0.0 {
        return a;
    }
    let bp = sub(p, b);
    let [d3, d4] = [dot(ab, bp), dot(ac, bp)];
    if d3 >= 0.0 && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return along(a, ab, d1 / (d1 - d3));
    }
    let cp = sub(p, c);
    let [d5, d6] = [dot(ab, cp), dot(ac, cp)];
    if d6 >= 0.0 && d5 <= d6 {
        return c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return along(a, ac, d2 / (d2 - d6));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        return along(b, sub(c, b), (d4 - d3) / ((d4 - d3) + (d5 - d6)));
    }
    let scale = 1.0 / (va + vb + vc);
    let [v, w] = [vb * scale, vc * scale];
    [0, 1, 2].map(|axis| a[axis] + ab[axis] * v + ac[axis] * w)
}

/// Triangles in hash cells for distance queries.
pub struct Locator<'a> {
    points: &'a [P],
    triangles: &'a [[usize; 3]],
    cell: f64,
    tolerance: f64,
    cells: HashMap<[i64; 3], Vec<u32>>,
}

impl<'a> Locator<'a> {
    pub fn new(points: &'a [P], triangles: &'a [[usize; 3]], tolerance: f64) -> Locator<'a> {
        let boxes: Vec<[P; 2]> = triangles
            .iter()
            .map(|t| bounds(&t.map(|at| points[at])))
            .collect();
        let corners: Vec<P> = boxes.iter().flat_map(|b| [b[0], b[1]]).collect();
        let all = bounds(&corners);
        let extent = (0..3)
            .map(|axis| all[1][axis] - all[0][axis])
            .fold(0.0, f64::max);
        let largest = |b: &[P; 2]| {
            (0..3)
                .map(|axis| b[1][axis] - b[0][axis])
                .fold(0.0, f64::max)
        };
        let mean = boxes.iter().map(largest).sum::<f64>() / boxes.len().max(1) as f64;
        let cell = (2.0 * mean)
            .max(extent / 256.0)
            .max(tolerance)
            .max(f64::MIN_POSITIVE);
        let mut locator = Locator {
            points,
            triangles,
            cell,
            tolerance,
            cells: HashMap::new(),
        };
        for (at, b) in boxes.iter().enumerate() {
            let low = locator.key(b[0].map(|value| value - tolerance));
            let high = locator.key(b[1].map(|value| value + tolerance));
            for x in low[0]..=high[0] {
                for y in low[1]..=high[1] {
                    for z in low[2]..=high[2] {
                        locator.cells.entry([x, y, z]).or_default().push(at as u32);
                    }
                }
            }
        }
        locator
    }

    fn key(&self, point: P) -> [i64; 3] {
        point.map(|value| (value / self.cell).floor() as i64)
    }

    /// Whether some triangle is at most the tolerance away from the point.
    pub fn near(&self, point: P) -> bool {
        let Some(list) = self.cells.get(&self.key(point)) else {
            return false;
        };
        list.iter().any(|at| {
            let corners = self.triangles[*at as usize].map(|node| self.points[node]);
            let gap = sub(point, closest(point, corners));
            dot(gap, gap).sqrt() <= self.tolerance
        })
    }
}
