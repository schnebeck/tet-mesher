// tet-mesher - src/formats/write.rs
// Writers of CalculiX/Abaqus input decks and Gmsh files.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Nodes and elements are numbered from 1 in the order of `Elements`.
//! The input deck holds `*NODE` with the set NALL and one `*ELEMENT` block
//! of type C3D4 or C3D10 per part, its element set named PART1, PART2, ...
//! by the part number plus one. The Gmsh file (format 2.2 ASCII) holds the
//! surface triangles and the tetrahedra, both with the part number plus
//! one as physical and elementary tag; its 10-node tetrahedra list the
//! last two mid-side nodes in the Gmsh order (edges 3-4, then 2-4).

use std::fmt::Write as _;

use super::elements::Elements;
use super::text::number;
use crate::Mesh;

fn nodes_line(nodes: &[usize]) -> String {
    let numbers: Vec<String> = nodes.iter().map(|at| (at + 1).to_string()).collect();
    numbers.join(", ")
}

/// The mesh as a CalculiX/Abaqus input deck with C3D4 or, quadratic, C3D10.
pub fn write_inp(mesh: &Mesh, quadratic: bool) -> String {
    let elements = Elements::new(mesh, quadratic);
    let kind = if quadratic { "C3D10" } else { "C3D4" };
    let mut text = String::new();
    let _ = writeln!(
        text,
        "** tet-mesher: {} nodes, {} {kind} elements",
        elements.points.len(),
        elements.tets.len()
    );
    text.push_str("*NODE, NSET=NALL\n");
    for (at, [x, y, z]) in elements.points.iter().enumerate() {
        let _ = writeln!(
            text,
            "{}, {}, {}, {}",
            at + 1,
            number(*x),
            number(*y),
            number(*z)
        );
    }
    let mut parts: Vec<usize> = elements.tet_parts.clone();
    parts.sort_unstable();
    parts.dedup();
    for part in parts {
        let _ = writeln!(text, "*ELEMENT, TYPE={kind}, ELSET=PART{}", part + 1);
        for (at, nodes) in elements.tets.iter().enumerate() {
            if elements.tet_parts[at] == part {
                let _ = writeln!(text, "{}, {}", at + 1, nodes_line(nodes));
            }
        }
    }
    text
}

fn msh_nodes(nodes: &[usize], tet: bool) -> String {
    let mut ordered = nodes.to_vec();
    if tet && ordered.len() == 10 {
        ordered.swap(8, 9);
    }
    let numbers: Vec<String> = ordered.iter().map(|at| (at + 1).to_string()).collect();
    numbers.join(" ")
}

/// The mesh as a Gmsh file, format 2.2 ASCII, with surface triangles.
pub fn write_msh(mesh: &Mesh, quadratic: bool) -> String {
    let elements = Elements::new(mesh, quadratic);
    let [triangle_type, tet_type] = if quadratic { [9, 11] } else { [2, 4] };
    let mut text = String::from("$MeshFormat\n2.2 0 8\n$EndMeshFormat\n");
    let mut parts: Vec<usize> = elements.tet_parts.clone();
    parts.sort_unstable();
    parts.dedup();
    let _ = writeln!(text, "$PhysicalNames\n{}", 2 * parts.len());
    for part in &parts {
        let tag = part + 1;
        let _ = writeln!(text, "2 {tag} \"surface{tag}\"\n3 {tag} \"part{tag}\"");
    }
    text.push_str("$EndPhysicalNames\n$Nodes\n");
    let _ = writeln!(text, "{}", elements.points.len());
    for (at, [x, y, z]) in elements.points.iter().enumerate() {
        let _ = writeln!(
            text,
            "{} {} {} {}",
            at + 1,
            number(*x),
            number(*y),
            number(*z)
        );
    }
    text.push_str("$EndNodes\n$Elements\n");
    let _ = writeln!(text, "{}", elements.triangles.len() + elements.tets.len());
    let mut id = 0;
    for (nodes, part) in elements.triangles.iter().zip(&elements.triangle_parts) {
        id += 1;
        let tag = part + 1;
        let list = msh_nodes(nodes, false);
        let _ = writeln!(text, "{id} {triangle_type} 2 {tag} {tag} {list}");
    }
    for (nodes, part) in elements.tets.iter().zip(&elements.tet_parts) {
        id += 1;
        let tag = part + 1;
        let list = msh_nodes(nodes, true);
        let _ = writeln!(text, "{id} {tet_type} 2 {tag} {tag} {list}");
    }
    text.push_str("$EndElements\n");
    text
}
