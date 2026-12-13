// tet-mesher - src/stuck.rs
// Trace of the surface triangles the recovery could not bring into the volume.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! For every part the missing triangles are counted by face kind, together
//! with the smallest angle among them and the ratio of their circumradius
//! to the height of the part. A ratio above one means the circle of the
//! triangle reaches past the opposite face of a thin part; a small angle
//! points at a sharp corner of the surface.

use std::collections::BTreeMap;

use crate::balls::circumball;
use crate::shell::Shell;
use crate::work::{sorted, Work};

fn angle(points: &[[f64; 3]], triangle: [usize; 3]) -> f64 {
    let mut least = 180.0f64;
    for at in 0..3 {
        let o = points[triangle[at]];
        let a = points[triangle[(at + 1) % 3]];
        let b = points[triangle[(at + 2) % 3]];
        let u = [0, 1, 2].map(|axis| a[axis] - o[axis]);
        let v = [0, 1, 2].map(|axis| b[axis] - o[axis]);
        let dot: f64 = (0..3).map(|axis| u[axis] * v[axis]).sum();
        let lu: f64 = u.iter().map(|value| value * value).sum::<f64>().sqrt();
        let lv: f64 = v.iter().map(|value| value * value).sum::<f64>().sqrt();
        let cosine = (dot / (lu * lv).max(1e-300)).clamp(-1.0, 1.0);
        least = least.min(cosine.acos().to_degrees());
    }
    least
}

fn height(points: &[[f64; 3]], shell: &Shell) -> f64 {
    let heights = shell.triangles.iter().flatten().map(|at| points[*at][1]);
    let low = heights.clone().fold(f64::MAX, f64::min);
    let high = heights.fold(f64::MIN, f64::max);
    high - low
}

/// Traces the missing triangles of every part.
pub fn report(points: &[[f64; 3]], shells: &[Shell], works: &[Work]) {
    if !crate::trace::on() {
        return;
    }
    for (shell, work) in shells.iter().zip(works) {
        let faces = work.faces();
        let tall = height(points, shell).max(1e-12);
        let mut kinds: BTreeMap<String, (usize, f64, f64)> = BTreeMap::new();
        for (at, triangle) in shell.triangles.iter().enumerate() {
            if faces.contains(&sorted(*triangle)) {
                continue;
            }
            let corners = triangle.map(|at| points[at]);
            let radius = circumball(corners).map_or(f64::MAX, |(_, radius)| radius);
            let kind = format!("{:?}", shell.face(points, at));
            let entry = kinds.entry(kind).or_insert((0, 180.0, 0.0));
            entry.0 += 1;
            entry.1 = entry.1.min(angle(points, *triangle));
            entry.2 = entry.2.max(radius / tall);
        }
        for (kind, (count, least, reach)) in kinds {
            crate::trace::line(|| {
                format!(
                    "tet stuck: {:?} {kind}: {count} triangles, least angle {least:.2}, radius/height {reach:.2}, height {tall:.3}",
                    shell.part
                )
            });
        }
    }
}
