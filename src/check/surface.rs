// tet-mesher - src/check/surface.rs
// Checks of triangle surfaces: degenerate triangles, edges, intersections.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The edge check sorts the edges of each shell: an edge must belong to
//! exactly two triangles that run through it in opposite directions. The
//! intersection check takes candidate pairs from the grid of triangle
//! boxes and decides each pair exactly; degenerate triangles are reported
//! on their own and left out of it.

use super::exact::collinear;
use super::grid::{bounds, pairs, Bounds};
use super::pairs::{meeting, Meeting};
use super::report::{Collector, Kind};

/// Triangles to check, with the labels of their nodes and of themselves.
pub(crate) struct Faces<'a> {
    pub points: &'a [[f64; 3]],
    pub triangles: Vec<[usize; 3]>,
    pub shells: Vec<usize>,
    pub node: &'a dyn Fn(usize) -> String,
    pub face: &'a dyn Fn(usize) -> String,
}

impl Faces<'_> {
    fn corners(&self, at: usize) -> [[f64; 3]; 3] {
        self.triangles[at].map(|node| self.points[node])
    }

    /// Marks and reports the degenerate triangles.
    pub fn degenerate(&self, found: &mut Collector) -> Vec<bool> {
        let mut marks = vec![false; self.triangles.len()];
        for (at, triangle) in self.triangles.iter().enumerate() {
            let [a, b, c] = *triangle;
            if a == b || b == c || c == a || collinear(self.corners(at)) {
                marks[at] = true;
                found.add(Kind::DegenerateTriangle, || (self.face)(at));
            }
        }
        marks
    }

    /// Reports open, non-manifold and inconsistently oriented edges.
    pub fn edges(&self, found: &mut Collector) {
        let mut uses: Vec<(usize, usize, usize, bool)> =
            Vec::with_capacity(3 * self.triangles.len());
        for (triangle, shell) in self.triangles.iter().zip(&self.shells) {
            let [a, b, c] = *triangle;
            for [p, q] in [[a, b], [b, c], [c, a]] {
                uses.push((*shell, p.min(q), p.max(q), p < q));
            }
        }
        uses.sort_unstable();
        let mut start = 0;
        while start < uses.len() {
            let (shell, p, q, _) = uses[start];
            let mut end = start + 1;
            while end < uses.len() && uses[end].0 == shell && uses[end].1 == p && uses[end].2 == q {
                end += 1;
            }
            let label = || {
                format!(
                    "edge {} - {} of shell {shell}",
                    (self.node)(p),
                    (self.node)(q)
                )
            };
            let forward = uses[start..end].iter().filter(|used| used.3).count();
            match end - start {
                1 => found.add(Kind::OpenEdge, label),
                2 if forward != 1 => found.add(Kind::Orientation, label),
                2 => {}
                _ => found.add(Kind::NonManifoldEdge, label),
            }
            start = end;
        }
    }

    /// Reports intersecting triangle pairs; returns the touching pairs.
    pub fn intersections(&self, skip: &[bool], found: &mut Collector) -> usize {
        let boxes: Vec<Bounds> = (0..self.triangles.len())
            .map(|at| bounds(&self.corners(at)))
            .collect();
        let mut touching = 0;
        pairs(&boxes, |i, j| {
            if skip[i] || skip[j] {
                return;
            }
            let same = self.shells[i] == self.shells[j];
            let label = || format!("{} and {}", (self.face)(i), (self.face)(j));
            match meeting(self.points, self.triangles[i], self.triangles[j], same) {
                Meeting::Clear => {}
                Meeting::Touch => touching += 1,
                Meeting::SelfIntersection => found.add(Kind::SelfIntersection, label),
                Meeting::Penetration => found.add(Kind::Penetration, label),
            }
        });
        touching
    }
}
