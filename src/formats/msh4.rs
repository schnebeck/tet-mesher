// tet-mesher - src/formats/msh4.rs
// Reader of the tetrahedra of a Gmsh file, format 4.1 ASCII.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Nodes and elements come in blocks per geometric entity. Each block of
//! tetrahedra (type 4 or 11) belongs to the part of its volume entity;
//! other element blocks are counted as skipped.

use std::collections::HashMap;

use super::error::{syntax, FormatError};
use super::msh::{check_format, corner_count, section};
use super::text::{point, whole};
use super::types::TetMesh;

/// Whether the file declares format 4.
pub fn is_version_four(text: &str) -> bool {
    let rows = section(text, "MeshFormat").unwrap_or_default();
    rows.first().is_some_and(|(_, line)| line.starts_with('4'))
}

fn fields<'a>(rows: &[(usize, &'a str)], at: usize) -> Result<(usize, Vec<&'a str>), FormatError> {
    let (number, line) = rows
        .get(at)
        .copied()
        .ok_or_else(|| syntax(0, "the section ends early"))?;
    Ok((number, line.split_whitespace().collect()))
}

fn block_header(rows: &[(usize, &str)], at: usize) -> Result<[u64; 4], FormatError> {
    let (number, tokens) = fields(rows, at)?;
    if tokens.len() < 4 {
        return Err(syntax(number, "a block header needs four numbers"));
    }
    let mut header = [0u64; 4];
    for (slot, token) in header.iter_mut().zip(&tokens) {
        *slot = whole(token, number)?;
    }
    Ok(header)
}

fn read_nodes(text: &str, mesh: &mut TetMesh) -> Result<HashMap<u64, usize>, FormatError> {
    let rows = section(text, "Nodes").ok_or_else(|| syntax(0, "$Nodes is missing"))?;
    let (number, first) = fields(&rows, 0)?;
    let blocks = whole(first.first().unwrap_or(&""), number)?;
    let mut index = HashMap::new();
    let mut at = 1;
    for _ in 0..blocks {
        let [_, _, parametric, count] = block_header(&rows, at)?;
        if parametric != 0 {
            let what = "parametric node coordinates".to_string();
            return Err(FormatError::Unsupported {
                line: rows[at].0,
                what,
            });
        }
        let count = count as usize;
        for node in 0..count {
            let (number, tags) = fields(&rows, at + 1 + node)?;
            let id = whole(tags.first().unwrap_or(&""), number)?;
            let (number, values) = fields(&rows, at + 1 + count + node)?;
            index.insert(id, mesh.add_point(id, point(&values, number)?));
        }
        at += 1 + 2 * count;
    }
    Ok(index)
}

/// The tetrahedra of a Gmsh file of format 4.1.
pub fn read(text: &str) -> Result<TetMesh, FormatError> {
    check_format(text, "4")?;
    let mut mesh = TetMesh::default();
    let index = read_nodes(text, &mut mesh)?;
    let rows = section(text, "Elements").ok_or_else(|| syntax(0, "$Elements is missing"))?;
    let (number, first) = fields(&rows, 0)?;
    let blocks = whole(first.first().unwrap_or(&""), number)?;
    let mut at = 1;
    for _ in 0..blocks {
        let [_, entity, kind, count] = block_header(&rows, at)?;
        let count = count as usize;
        let Some(corners) = corner_count(kind) else {
            mesh.skipped += count;
            at += 1 + count;
            continue;
        };
        let part = mesh.part(&format!("volume {entity}"));
        for element in 0..count {
            let (number, tokens) = fields(&rows, at + 1 + element)?;
            if tokens.len() < corners + 1 {
                return Err(syntax(
                    number,
                    format!("a tetrahedron needs {corners} nodes"),
                ));
            }
            let mut tet = [0usize; 4];
            for (slot, token) in tet.iter_mut().zip(&tokens[1..5]) {
                let id = whole(token, number)?;
                let missing = || syntax(number, format!("node {id} is not defined"));
                *slot = *index.get(&id).ok_or_else(missing)?;
            }
            mesh.tets.push(tet);
            mesh.tet_ids.push(whole(tokens[0], number)?);
            mesh.parts.push(part);
        }
        at += 1 + count;
    }
    Ok(mesh)
}
