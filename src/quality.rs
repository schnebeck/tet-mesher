// tet-mesher - src/quality.rs
// Measures of the input shells: closure, orientation and enclosed volume.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::HashMap;

use crate::shell::Shell;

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

/// Whether every edge of the shell is used once in each direction: the
/// shell is closed and consistently oriented.
pub fn closed(shell: &Shell) -> bool {
    let mut uses: HashMap<[usize; 2], usize> = HashMap::new();
    for [a, b, c] in &shell.triangles {
        for edge in [[*a, *b], [*b, *c], [*c, *a]] {
            *uses.entry(edge).or_default() += 1;
        }
    }
    let paired = |(edge, count): (&[usize; 2], &usize)| {
        *count == 1 && uses.get(&[edge[1], edge[0]]) == Some(&1)
    };
    uses.iter().all(paired)
}

/// Enclosed volume; positive for outward normals.
pub fn enclosed_volume(points: &[[f64; 3]], shell: &Shell) -> f64 {
    let part = |triangle: &[usize; 3]| {
        let [a, b, c] = triangle.map(|at| points[at]);
        dot(a, cross(b, c)) / 6.0
    };
    shell.triangles.iter().map(part).sum()
}

/// Directed edges of the shell without their reverse partner.
pub fn open_edges(shell: &Shell) -> Vec<[usize; 2]> {
    let mut uses: HashMap<[usize; 2], usize> = HashMap::new();
    for [a, b, c] in &shell.triangles {
        for edge in [[*a, *b], [*b, *c], [*c, *a]] {
            *uses.entry(edge).or_default() += 1;
        }
    }
    let lonely = |edge: &&[usize; 2]| uses[*edge] != 1 || !uses.contains_key(&[edge[1], edge[0]]);
    uses.keys().filter(lonely).copied().collect()
}
