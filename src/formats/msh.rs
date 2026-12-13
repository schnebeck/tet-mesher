// tet-mesher - src/formats/msh.rs
// Reader of the tetrahedra of a Gmsh file, format 2.2 ASCII.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Element type 4 (4-node tetrahedron) and 11 (10-node tetrahedron, of
//! which the first four nodes are the corners) are read; other elements
//! (points, lines, triangles) are counted as skipped. The first tag of an
//! element, its physical group, names its part. Binary files are refused.

use std::collections::HashMap;

use super::error::{syntax, FormatError};
use super::text::{lines, point, whole};
use super::types::TetMesh;

/// Lines of the section `name` with their numbers.
pub fn section<'a>(text: &'a str, name: &str) -> Option<Vec<(usize, &'a str)>> {
    let start = format!("${name}");
    let end = format!("$End{name}");
    let mut inside = false;
    let mut found = false;
    let mut result = Vec::new();
    for (number, line) in lines(text, "") {
        if line == start {
            inside = true;
            found = true;
        } else if line == end {
            inside = false;
        } else if inside {
            result.push((number, line));
        }
    }
    found.then_some(result)
}

/// Refuses binary files and versions the readers do not know.
pub fn check_format(text: &str, version: &str) -> Result<(), FormatError> {
    let rows = section(text, "MeshFormat").ok_or_else(|| syntax(0, "$MeshFormat is missing"))?;
    let (number, line) = rows.first().copied().unwrap_or((0, ""));
    let fields: Vec<&str> = line.split_whitespace().collect();
    if fields.len() < 2 || !fields[0].starts_with(version) {
        let what = format!("Gmsh format version '{}'", fields.first().unwrap_or(&""));
        return Err(FormatError::Unsupported { line: number, what });
    }
    if fields[1] != "0" {
        let what = "binary Gmsh file".to_string();
        return Err(FormatError::Unsupported { line: number, what });
    }
    Ok(())
}

/// The corners of a tetrahedron element of the given type, if it is one.
pub fn corner_count(kind: u64) -> Option<usize> {
    match kind {
        4 => Some(4),
        11 => Some(10),
        _ => None,
    }
}

/// The tetrahedra of a Gmsh file of format 2.2.
pub fn read(text: &str) -> Result<TetMesh, FormatError> {
    check_format(text, "2")?;
    let mut mesh = TetMesh::default();
    let mut index: HashMap<u64, usize> = HashMap::new();
    let nodes = section(text, "Nodes").ok_or_else(|| syntax(0, "$Nodes is missing"))?;
    for (number, line) in nodes.into_iter().skip(1) {
        let tokens: Vec<&str> = line.split_whitespace().collect();
        let id = whole(tokens[0], number)?;
        index.insert(id, mesh.add_point(id, point(&tokens[1..], number)?));
    }
    let elements = section(text, "Elements").ok_or_else(|| syntax(0, "$Elements is missing"))?;
    for (number, line) in elements.into_iter().skip(1) {
        let tokens: Vec<&str> = line.split_whitespace().collect();
        if tokens.len() < 3 {
            return Err(syntax(number, "an element needs its number, type and tags"));
        }
        let kind = whole(tokens[1], number)?;
        let Some(corners) = corner_count(kind) else {
            mesh.skipped += 1;
            continue;
        };
        let tags = whole(tokens[2], number)? as usize;
        let nodes = &tokens[3 + tags.min(tokens.len() - 3)..];
        if nodes.len() < corners {
            return Err(syntax(
                number,
                format!("a tetrahedron needs {corners} nodes"),
            ));
        }
        let mut tet = [0usize; 4];
        for (slot, token) in tet.iter_mut().zip(nodes) {
            let id = whole(token, number)?;
            let missing = || syntax(number, format!("node {id} is not defined"));
            *slot = *index.get(&id).ok_or_else(missing)?;
        }
        let group = if tags > 0 { tokens[3] } else { "0" };
        let part = mesh.part(&format!("physical {group}"));
        mesh.tets.push(tet);
        mesh.tet_ids.push(whole(tokens[0], number)?);
        mesh.parts.push(part);
    }
    Ok(mesh)
}
