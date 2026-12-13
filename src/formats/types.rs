// tet-mesher - src/formats/types.rs
// Triangle surfaces and tetrahedral meshes as the readers return them.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::{Input, Mesh, Shell};

use super::weld::Welder;

/// Triangles over a point list, each with the number of its shell.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Surface {
    pub points: Vec<[f64; 3]>,
    pub triangles: Vec<[usize; 3]>,
    /// Shell of every triangle, counted from 0.
    pub shells: Vec<usize>,
}

impl Surface {
    /// Number of shells.
    pub fn shell_count(&self) -> usize {
        self.shells.iter().max().map_or(0, |last| last + 1)
    }

    /// The input of the mesher: shell `n` bounds part `n`.
    pub fn to_input(&self) -> Input {
        let mut shells: Vec<Shell> = (0..self.shell_count())
            .map(|part| Shell::new(part, Vec::new()))
            .collect();
        for (triangle, shell) in self.triangles.iter().zip(&self.shells) {
            shells[*shell].triangles.push(*triangle);
        }
        Input {
            points: self.points.clone(),
            shells,
        }
    }

    /// The surfaces as one, with points of equal coordinates merged and
    /// the shells numbered on.
    pub fn merge(surfaces: &[Surface]) -> Surface {
        let mut welder = Welder::default();
        let mut merged = Surface::default();
        for surface in surfaces {
            let base = merged.shell_count();
            let map: Vec<usize> = surface.points.iter().map(|p| welder.add(*p)).collect();
            for (triangle, shell) in surface.triangles.iter().zip(&surface.shells) {
                merged.triangles.push(triangle.map(|at| map[at]));
                merged.shells.push(base + shell);
            }
        }
        merged.points = welder.points;
        merged
    }

    /// The shells of the mesh, the surface the tetrahedra must fill.
    pub fn from_shells(mesh: &Mesh) -> Surface {
        let mut surface = Surface {
            points: mesh.points.clone(),
            ..Surface::default()
        };
        for (index, shell) in mesh.shells.iter().enumerate() {
            surface.triangles.extend(&shell.triangles);
            surface.shells.extend(shell.triangles.iter().map(|_| index));
        }
        surface
    }
}

/// Linear tetrahedra over a point list, each with its part. Node and
/// element numbers of the file are kept for the messages of the checks.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TetMesh {
    pub points: Vec<[f64; 3]>,
    /// Number of every point in the file.
    pub node_ids: Vec<u64>,
    /// Corner points of every tetrahedron.
    pub tets: Vec<[usize; 4]>,
    /// Number of every tetrahedron in the file.
    pub tet_ids: Vec<u64>,
    /// Part of every tetrahedron, an index into `names`.
    pub parts: Vec<usize>,
    /// Name of every part.
    pub names: Vec<String>,
    /// Elements of the file that are no tetrahedra and were left out.
    pub skipped: usize,
}

impl TetMesh {
    /// The tetrahedra of a mesh of the mesher, numbered from 1.
    pub fn from_mesh(mesh: &Mesh) -> TetMesh {
        let mut result = TetMesh {
            points: mesh.points.clone(),
            node_ids: (1..=mesh.points.len() as u64).collect(),
            ..TetMesh::default()
        };
        for (index, block) in mesh.blocks.iter().enumerate() {
            result.names.push(format!("PART{}", block.part + 1));
            result.tets.extend(&block.tets);
            result.parts.extend(block.tets.iter().map(|_| index));
        }
        result.tet_ids = (1..=result.tets.len() as u64).collect();
        result
    }

    /// Adds a point with its file number and returns its index.
    pub(crate) fn add_point(&mut self, id: u64, point: [f64; 3]) -> usize {
        self.points.push(point);
        self.node_ids.push(id);
        self.points.len() - 1
    }

    /// The index of the part with the name, added when it is new.
    pub(crate) fn part(&mut self, name: &str) -> usize {
        if let Some(at) = self.names.iter().position(|known| known == name) {
            return at;
        }
        self.names.push(name.to_string());
        self.names.len() - 1
    }
}
