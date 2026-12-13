// tet-mesher - src/check/grid.rs
// Pairs of overlapping bounding boxes from a uniform grid.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The cell edge is twice the mean largest extent of the boxes, at least a
//! 1024th of the largest extent of all boxes, so a typical box covers one
//! to eight cells. Each box is listed in every cell it covers; the lists
//! come from one sort, not from a hash map. A pair of boxes is reported in
//! the one cell that holds the lowest corner of their overlap, so every
//! pair appears once. The cost grows with the number of boxes times the
//! boxes per cell, near linear for meshes of similar triangle sizes.

/// Lowest and highest corner of an axis-aligned box.
pub type Bounds = [[f64; 3]; 2];

/// The box around the points.
pub fn bounds(points: &[[f64; 3]]) -> Bounds {
    let mut result = [[f64::INFINITY; 3], [f64::NEG_INFINITY; 3]];
    for point in points {
        for axis in 0..3 {
            result[0][axis] = result[0][axis].min(point[axis]);
            result[1][axis] = result[1][axis].max(point[axis]);
        }
    }
    result
}

fn overlap(a: &Bounds, b: &Bounds) -> bool {
    (0..3).all(|axis| a[0][axis] <= b[1][axis] && b[0][axis] <= a[1][axis])
}

struct Cells {
    low: [f64; 3],
    size: f64,
    dims: [u64; 3],
}

impl Cells {
    fn new(boxes: &[Bounds]) -> Cells {
        let corners: Vec<[f64; 3]> = boxes.iter().flat_map(|b| [b[0], b[1]]).collect();
        let all = bounds(&corners);
        let extent = (0..3)
            .map(|axis| all[1][axis] - all[0][axis])
            .fold(0.0, f64::max);
        let largest = |b: &Bounds| {
            (0..3)
                .map(|axis| b[1][axis] - b[0][axis])
                .fold(0.0, f64::max)
        };
        let mean = boxes.iter().map(largest).sum::<f64>() / boxes.len().max(1) as f64;
        let size = (2.0 * mean).max(extent / 1024.0).max(f64::MIN_POSITIVE);
        let dims = [0, 1, 2].map(|axis| ((all[1][axis] - all[0][axis]) / size) as u64 + 1);
        Cells {
            low: all[0],
            size,
            dims,
        }
    }

    fn index(&self, point: [f64; 3]) -> [u64; 3] {
        [0, 1, 2].map(|axis| {
            let steps = ((point[axis] - self.low[axis]) / self.size).max(0.0) as u64;
            steps.min(self.dims[axis] - 1)
        })
    }

    fn key(&self, cell: [u64; 3]) -> u64 {
        cell[0] + self.dims[0] * (cell[1] + self.dims[1] * cell[2])
    }
}

/// Calls `visit` once for every pair `(i, j)`, `i < j`, of boxes that
/// overlap or touch.
pub fn pairs(boxes: &[Bounds], mut visit: impl FnMut(usize, usize)) {
    if boxes.len() < 2 {
        return;
    }
    let cells = Cells::new(boxes);
    let mut listed: Vec<(u64, u32)> = Vec::with_capacity(2 * boxes.len());
    for (at, b) in boxes.iter().enumerate() {
        let [low, high] = [cells.index(b[0]), cells.index(b[1])];
        for k in low[2]..=high[2] {
            for j in low[1]..=high[1] {
                for i in low[0]..=high[0] {
                    listed.push((cells.key([i, j, k]), at as u32));
                }
            }
        }
    }
    listed.sort_unstable();
    let mut start = 0;
    while start < listed.len() {
        let key = listed[start].0;
        let mut end = start + 1;
        while end < listed.len() && listed[end].0 == key {
            end += 1;
        }
        for first in start..end {
            let i = listed[first].1 as usize;
            for second in first + 1..end {
                let j = listed[second].1 as usize;
                if !overlap(&boxes[i], &boxes[j]) {
                    continue;
                }
                let corner = [0, 1, 2].map(|axis| boxes[i][0][axis].max(boxes[j][0][axis]));
                if cells.key(cells.index(corner)) == key {
                    visit(i.min(j), i.max(j));
                }
            }
        }
        start = end;
    }
}
