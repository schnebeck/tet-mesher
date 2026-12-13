// tet-mesher - src/check/nodes.rs
// Nodes at the same place, found by hashing.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Only nodes that an element uses take part. With a tolerance of zero two
//! nodes are duplicates when their coordinates are equal; otherwise when
//! they are at most the tolerance apart. Nodes go into a hash grid whose
//! cell is the tolerance, and each node is compared with the nodes of the
//! 27 cells around it, so the cost is linear in the number of nodes.

use std::collections::HashMap;

use super::report::{Collector, Kind};

/// Reports pairs of used nodes closer than `tolerance`.
pub fn duplicates(
    points: &[[f64; 3]],
    used: &[bool],
    tolerance: f64,
    label: &dyn Fn(usize) -> String,
    found: &mut Collector,
) {
    let mut report = |a: usize, b: usize| {
        found.add(Kind::DuplicateNode, || {
            format!("nodes {} and {}", label(a), label(b))
        });
    };
    if tolerance <= 0.0 {
        let mut seen: HashMap<[u64; 3], usize> = HashMap::new();
        for (at, point) in points.iter().enumerate().filter(|(at, _)| used[*at]) {
            let key = point.map(|value| (value + 0.0).to_bits());
            if let Some(first) = seen.insert(key, at) {
                report(first, at);
            }
        }
        return;
    }
    let cell = |point: &[f64; 3]| point.map(|value| (value / tolerance).floor() as i64);
    let mut grid: HashMap<[i64; 3], Vec<usize>> = HashMap::new();
    for (at, point) in points.iter().enumerate().filter(|(at, _)| used[*at]) {
        let [x, y, z] = cell(point);
        for dz in -1..=1 {
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let Some(near) = grid.get(&[x + dx, y + dy, z + dz]) else {
                        continue;
                    };
                    for other in near {
                        let q = points[*other];
                        let distance = (0..3)
                            .map(|axis| (q[axis] - point[axis]).powi(2))
                            .sum::<f64>();
                        if distance.sqrt() <= tolerance {
                            report(*other, at);
                        }
                    }
                }
            }
        }
        grid.entry([x, y, z]).or_default().push(at);
    }
}
