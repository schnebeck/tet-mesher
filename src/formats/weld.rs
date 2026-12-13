// tet-mesher - src/formats/weld.rs
// Merges points with equal coordinates.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! STL files repeat the corners of every triangle. Two corners are the
//! same point when their coordinates are bitwise equal; -0.0 counts as 0.0.
//! No tolerance is applied, so nearly equal points stay apart and the
//! checks report them as duplicate nodes.

use std::collections::HashMap;

/// Points with distinct coordinates, looked up by their bits.
#[derive(Debug, Default)]
pub struct Welder {
    pub points: Vec<[f64; 3]>,
    keys: HashMap<[u64; 3], usize>,
}

impl Welder {
    /// The index of the point, added when its coordinates are new.
    pub fn add(&mut self, point: [f64; 3]) -> usize {
        let key = point.map(|value| (value + 0.0).to_bits());
        let next = self.points.len();
        let index = *self.keys.entry(key).or_insert(next);
        if index == next {
            self.points.push(point.map(|value| value + 0.0));
        }
        index
    }
}
