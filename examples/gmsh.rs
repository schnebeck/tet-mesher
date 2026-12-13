// tet-mesher - examples/gmsh.rs
// Meshes two touching boxes and writes a Gmsh mesh file, format 2.2 ASCII.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Run with `cargo run --example gmsh -- boxes.msh` and open the file in
//! Gmsh. A small box touches the side of a larger one; each box is one part; its tetrahedra and surface triangles carry
//! the part number plus one as physical and elementary tag.

use std::collections::HashMap;
use std::fmt::Write as _;

use tet_mesher::{mesh, Input, Mesh, Options, Shell, UniformSize};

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

/// The mesh as text of the Gmsh format 2.2.
fn gmsh(result: &Mesh) -> String {
    let mut text = String::from("$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$Nodes\n");
    let _ = writeln!(text, "{}", result.points.len());
    for (index, [x, y, z]) in result.points.iter().enumerate() {
        let _ = writeln!(text, "{} {x} {y} {z}", index + 1);
    }
    text.push_str("$EndNodes\n$Elements\n");
    let triangles: usize = result.shells.iter().map(|s| s.triangles.len()).sum();
    let _ = writeln!(text, "{}", triangles + result.tet_count());
    let mut number = 0;
    for shell in &result.shells {
        let tag = shell.part + 1;
        for triangle in &shell.triangles {
            number += 1;
            let [a, b, c] = triangle.map(|at| at + 1);
            let _ = writeln!(text, "{number} 2 2 {tag} {tag} {a} {b} {c}");
        }
    }
    for block in &result.blocks {
        let tag = block.part + 1;
        for tet in &block.tets {
            number += 1;
            let [a, b, c, d] = tet.map(|at| at + 1);
            let _ = writeln!(text, "{number} 4 2 {tag} {tag} {a} {b} {c} {d}");
        }
    }
    text.push_str("$EndElements\n");
    text
}

fn main() {
    let Some(path) = std::env::args().nth(1) else {
        eprintln!("usage: gmsh <file.msh>");
        std::process::exit(2);
    };
    let mut grid = Grid {
        step: 0.1,
        points: Vec::new(),
        keys: HashMap::new(),
    };
    let left = grid.cuboid(0, [0, 0, 0], [10, 10, 10]);
    let right = grid.cuboid(1, [10, 0, 0], [16, 6, 6]);
    let input = Input {
        points: grid.points,
        shells: vec![left, right],
    };
    let (result, report) = match mesh(&input, &UniformSize::new(0.1), &Options::default()) {
        Ok(done) => done,
        Err(error) => {
            eprintln!("gmsh: {error}");
            std::process::exit(1);
        }
    };
    if let Err(error) = std::fs::write(&path, gmsh(&result)) {
        eprintln!("gmsh: cannot write {path}: {error}");
        std::process::exit(1);
    }
    println!("{report}");
    println!("wrote {path}");
}
