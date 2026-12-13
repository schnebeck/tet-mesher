// tet-mesher - src/formats/elements.rs
// Elements of a mesh ready to write: used points only, optional mid-side nodes.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Points no tetrahedron uses are dropped and the others keep their order.
//! Quadratic elements get a node at the midpoint of every edge; an edge
//! shared by several tetrahedra or parts has one mid-side node, so the
//! quadratic mesh stays conforming. Nodes follow the CalculiX/Abaqus order:
//! corners 1 to 4, then the edges 1-2, 2-3, 3-1, 1-4, 2-4, 3-4 of a
//! tetrahedron and 1-2, 2-3, 3-1 of a triangle.

use std::collections::HashMap;

use crate::Mesh;

/// Corner pairs of the edges of a tetrahedron, in the CalculiX order.
pub const TET_EDGES: [[usize; 2]; 6] = [[0, 1], [1, 2], [2, 0], [0, 3], [1, 3], [2, 3]];
const TRIANGLE_EDGES: [[usize; 2]; 3] = [[0, 1], [1, 2], [2, 0]];

/// Nodes and elements of a mesh as the writers need them, indices from 0.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Elements {
    pub points: Vec<[f64; 3]>,
    /// Nodes of every tetrahedron, 4 or 10.
    pub tets: Vec<Vec<usize>>,
    /// Part number of every tetrahedron.
    pub tet_parts: Vec<usize>,
    /// Nodes of every surface triangle, 3 or 6.
    pub triangles: Vec<Vec<usize>>,
    /// Part number of every surface triangle.
    pub triangle_parts: Vec<usize>,
    pub quadratic: bool,
}

struct Builder<'a> {
    mesh: &'a Mesh,
    map: Vec<usize>,
    points: Vec<[f64; 3]>,
    middles: HashMap<[usize; 2], usize>,
}

impl Builder<'_> {
    fn middle(&mut self, a: usize, b: usize) -> usize {
        let key = [a.min(b), a.max(b)];
        let next = self.points.len();
        let index = *self.middles.entry(key).or_insert(next);
        if index == next {
            let [p, q] = [self.points[a], self.points[b]];
            self.points
                .push([0, 1, 2].map(|axis| 0.5 * (p[axis] + q[axis])));
        }
        index
    }

    fn element(&mut self, corners: &[usize], edges: &[[usize; 2]], quadratic: bool) -> Vec<usize> {
        let mut nodes: Vec<usize> = corners.iter().map(|at| self.map[*at]).collect();
        if quadratic {
            for [first, second] in edges {
                let middle = self.middle(nodes[*first], nodes[*second]);
                nodes.push(middle);
            }
        }
        nodes
    }
}

impl Elements {
    /// The elements of the mesh, linear or quadratic.
    pub fn new(mesh: &Mesh, quadratic: bool) -> Elements {
        let mut used = vec![false; mesh.points.len()];
        for block in &mesh.blocks {
            for tet in &block.tets {
                tet.iter().for_each(|at| used[*at] = true);
            }
        }
        let mut builder = Builder {
            mesh,
            map: vec![usize::MAX; mesh.points.len()],
            points: Vec::new(),
            middles: HashMap::new(),
        };
        for (at, point) in builder.mesh.points.iter().enumerate() {
            if used[at] {
                builder.map[at] = builder.points.len();
                builder.points.push(*point);
            }
        }
        let mut result = Elements {
            quadratic,
            ..Elements::default()
        };
        for block in &mesh.blocks {
            for tet in &block.tets {
                result
                    .tets
                    .push(builder.element(tet, &TET_EDGES, quadratic));
                result.tet_parts.push(block.part);
            }
        }
        for shell in &mesh.shells {
            for triangle in &shell.triangles {
                let nodes = builder.element(triangle, &TRIANGLE_EDGES, quadratic);
                result.triangles.push(nodes);
                result.triangle_parts.push(shell.part);
            }
        }
        result.points = builder.points;
        result
    }
}
