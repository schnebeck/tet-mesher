// tet-mesher - src/formats/inp.rs
// Reader of the tetrahedra of a CalculiX/Abaqus input deck.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Only `*NODE` and `*ELEMENT` are read; every other keyword and its data
//! lines are passed over, since they do not change the mesh. Element types
//! starting with C3D4 or C3D10 (C3D4H, C3D10M, ...) are tetrahedra, of
//! which the first four nodes are the corners; other element types are
//! counted as skipped. The `ELSET` of an element block names its part.
//! A data line ending with a comma continues on the next line. `*INCLUDE`
//! is refused, since the mesh would be incomplete without the file.

use std::collections::HashMap;

use super::error::{syntax, FormatError};
use super::text::{lines, point, whole};
use super::types::TetMesh;

enum Block {
    Nodes,
    Tets { corners: usize, part: usize },
    Other,
    Skipped,
}

fn parameter(header: &str, name: &str) -> Option<String> {
    for item in header.split(',').skip(1) {
        let mut pair = item.splitn(2, '=');
        let key = pair.next().unwrap_or("").trim();
        if key.eq_ignore_ascii_case(name) {
            return pair.next().map(|value| value.trim().to_string());
        }
    }
    None
}

fn element_block(header: &str, line: usize, mesh: &mut TetMesh) -> Result<Block, FormatError> {
    let kind = parameter(header, "TYPE")
        .ok_or_else(|| syntax(line, "*ELEMENT without TYPE"))?
        .to_ascii_uppercase();
    let corners = if kind.starts_with("C3D10") {
        10
    } else if kind.starts_with("C3D4") {
        4
    } else {
        return Ok(Block::Skipped);
    };
    let name = parameter(header, "ELSET").unwrap_or_else(|| "ELEMENTS".to_string());
    let part = mesh.part(&name.to_ascii_uppercase());
    Ok(Block::Tets { corners, part })
}

/// Data lines with continuations joined, each with its first line number.
fn records(text: &str) -> Vec<(usize, String)> {
    let mut result: Vec<(usize, String)> = Vec::new();
    let mut open = false;
    for (number, line) in lines(text, "**") {
        if open {
            if let Some(last) = result.last_mut() {
                last.1.push_str(line);
            }
        } else {
            result.push((number, line.to_string()));
        }
        open = !line.starts_with('*') && line.ends_with(',');
    }
    result
}

/// The tetrahedra of an input deck.
pub fn read(text: &str) -> Result<TetMesh, FormatError> {
    let mut mesh = TetMesh::default();
    let mut index: HashMap<u64, usize> = HashMap::new();
    let mut block = Block::Other;
    for (number, line) in records(text) {
        if let Some(header) = line.strip_prefix('*') {
            let keyword = header.split(',').next().unwrap_or("").trim();
            let keyword = keyword.to_ascii_uppercase();
            block = match keyword.as_str() {
                "NODE" => Block::Nodes,
                "ELEMENT" => element_block(&line, number, &mut mesh)?,
                "INCLUDE" => {
                    let what = "*INCLUDE".to_string();
                    return Err(FormatError::Unsupported { line: number, what });
                }
                _ => Block::Other,
            };
            continue;
        }
        let tokens: Vec<&str> = line.split(',').map(str::trim).collect();
        let tokens: Vec<&str> = tokens.into_iter().filter(|t| !t.is_empty()).collect();
        match block {
            Block::Nodes => {
                let id = whole(tokens[0], number)?;
                let at = mesh.add_point(id, point(&tokens[1..], number)?);
                if index.insert(id, at).is_some() {
                    return Err(syntax(number, format!("node {id} is defined twice")));
                }
            }
            Block::Tets { corners, part } => {
                if tokens.len() < corners + 1 {
                    return Err(syntax(number, format!("an element needs {corners} nodes")));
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
            Block::Skipped => mesh.skipped += 1,
            Block::Other => {}
        }
    }
    Ok(mesh)
}
