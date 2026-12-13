// tet-mesher - examples/cube.rs
// Meshes a unit cube and prints the counts and dihedral angles.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Run with `cargo run --example cube`, or with an edge length:
//! `cargo run --example cube -- 0.1`. The surface of the cube is a grid
//! whose spacing matches the edge length, so the tetrahedra at the surface
//! and inside have about the same size. The mesh is validated afterwards
//! with all checks and with the quick ones, and the times of meshing and
//! validation are printed; `cargo run --release --example cube -- 0.02`
//! gives about a million tetrahedra.

use std::collections::HashMap;

use std::time::Instant;

use tet_mesher::check::{validate_mesh, Checks};
use tet_mesher::{mesh, Input, Options, Shell, UniformSize};

/// Points of box surfaces on a common grid with the spacing `step`; a
/// point is looked up by its grid coordinates, so boxes that touch share
/// the points and triangles of their common face.
struct Grid {
    step: f64,
    points: Vec<[f64; 3]>,
    keys: HashMap<[i64; 3], usize>,
}

impl Grid {
    fn point(&mut self, key: [i64; 3]) -> usize {
        let next = self.points.len();
        let index = *self.keys.entry(key).or_insert(next);
        if index == next {
            self.points.push(key.map(|value| value as f64 * self.step));
        }
        index
    }

    /// The outward shell of the box between the grid corners `low` and
    /// `high`: every side a grid of squares, each split into two triangles.
    fn cuboid(&mut self, part: usize, low: [i64; 3], high: [i64; 3]) -> Shell {
        let mut triangles = Vec::new();
        for axis in 0..3 {
            let [u, v] = [(axis + 1) % 3, (axis + 2) % 3];
            for (side, outward) in [(low[axis], false), (high[axis], true)] {
                for i in low[u]..high[u] {
                    for j in low[v]..high[v] {
                        let mut corner = |di: i64, dj: i64| {
                            let mut key = [side; 3];
                            key[u] = i + di;
                            key[v] = j + dj;
                            self.point(key)
                        };
                        let [a, b, c, d] = [corner(0, 0), corner(1, 0), corner(1, 1), corner(0, 1)];
                        // a, b, c, d turn counterclockwise around +axis.
                        if outward {
                            triangles.extend([[a, b, c], [a, c, d]]);
                        } else {
                            triangles.extend([[a, c, b], [a, d, c]]);
                        }
                    }
                }
            }
        }
        Shell::new(part, triangles)
    }
}

fn main() {
    let size = std::env::args()
        .nth(1)
        .and_then(|text| text.parse::<f64>().ok())
        .filter(|size| *size >= 0.01 && *size <= 1.0)
        .unwrap_or(0.2);
    let cells = (1.0 / size).ceil() as i64;
    let mut grid = Grid {
        step: 1.0 / cells as f64,
        points: Vec::new(),
        keys: HashMap::new(),
    };
    let shell = grid.cuboid(0, [0, 0, 0], [cells, cells, cells]);
    let input = Input {
        points: grid.points,
        shells: vec![shell],
    };
    let field = UniformSize::new(size);
    let options = Options {
        point_limit: 10_000_000,
    };
    let started = Instant::now();
    match mesh(&input, &field, &options) {
        Ok((result, report)) => {
            let meshing = started.elapsed().as_secs_f64();
            let improvement = report.improvement;
            let before = improvement.before.smallest;
            let after = improvement.after.smallest;
            println!("edge length        {size}");
            println!("surface triangles  {}", input.shells[0].triangles.len());
            println!("points             {}", report.points);
            println!("tetrahedra         {}", report.tets);
            println!("recovered points   {}", report.recovered);
            println!("smallest dihedral  {before:.2} deg before improvement");
            println!("smallest dihedral  {after:.2} deg after improvement");
            println!("below 10 deg after {}", improvement.after.below_ten);
            println!("flips {}, moves {}", improvement.flips, improvement.moves);
            println!("blocks             {}", result.blocks.len());
            println!("meshing            {meshing:.2} s");
            for (name, checks) in [("all", Checks::default()), ("quick", Checks::quick())] {
                let checked = validate_mesh(&result, &checks);
                let share = 100.0 * checked.seconds / meshing;
                let verdict = if checked.passed() { "passed" } else { "FAILED" };
                println!(
                    "{name:5} checks       {:.2} s ({share:.1} %), {verdict}",
                    checked.seconds
                );
            }
        }
        Err(error) => {
            eprintln!("cube: {error}");
            std::process::exit(1);
        }
    }
}
