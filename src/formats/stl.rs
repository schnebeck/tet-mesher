// tet-mesher - src/formats/stl.rs
// Reader of STL surfaces, ASCII and binary.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A file is binary when its length is 84 bytes plus 50 bytes per triangle
//! as its header counts them; binary files may start with `solid` too. An
//! ASCII file may hold several solids, each becomes a shell. The facet
//! normals of the file are not used; the orientation follows from the
//! order of the corners.

use super::error::{syntax, FormatError};
use super::text::{lines, point};
use super::types::Surface;
use super::weld::Welder;

const HEADER: usize = 84;
const RECORD: usize = 50;

fn is_binary(bytes: &[u8]) -> bool {
    if bytes.len() < HEADER {
        return false;
    }
    let count = u32::from_le_bytes([bytes[80], bytes[81], bytes[82], bytes[83]]) as usize;
    bytes.len() == HEADER + RECORD * count
}

fn read_binary(bytes: &[u8]) -> Surface {
    let mut welder = Welder::default();
    let mut surface = Surface::default();
    for record in bytes[HEADER..].chunks_exact(RECORD) {
        let value = |at: usize| {
            let start = 12 + 4 * at;
            let raw = [
                record[start],
                record[start + 1],
                record[start + 2],
                record[start + 3],
            ];
            f32::from_le_bytes(raw) as f64
        };
        let corner = |at: usize| [value(3 * at), value(3 * at + 1), value(3 * at + 2)];
        let triangle = [0, 1, 2].map(|at| welder.add(corner(at)));
        surface.triangles.push(triangle);
        surface.shells.push(0);
    }
    surface.points = welder.points;
    surface
}

fn read_ascii(text: &str) -> Result<Surface, FormatError> {
    let mut welder = Welder::default();
    let mut surface = Surface::default();
    let mut corners: Vec<usize> = Vec::new();
    let mut shell = 0;
    let mut solids = 0;
    for (number, line) in lines(text, "") {
        let tokens: Vec<&str> = line.split_whitespace().collect();
        let keyword = tokens[0].to_ascii_lowercase();
        match keyword.as_str() {
            "solid" => {
                shell = solids;
                solids += 1;
            }
            "vertex" => {
                let corner = point(&tokens[1..], number)?;
                corners.push(welder.add(corner));
            }
            "outer" => corners.clear(),
            "endloop" => {
                if corners.len() != 3 {
                    return Err(syntax(number, "a facet needs exactly three vertices"));
                }
                surface.triangles.push([corners[0], corners[1], corners[2]]);
                surface.shells.push(shell);
            }
            "facet" | "endfacet" | "endsolid" => {}
            _ => return Err(syntax(number, format!("unexpected '{}'", tokens[0]))),
        }
    }
    if solids == 0 {
        return Err(syntax(
            0,
            "the file is neither binary STL nor starts with 'solid'",
        ));
    }
    surface.points = welder.points;
    Ok(surface)
}

/// The surface of an STL file.
pub fn read(bytes: &[u8]) -> Result<Surface, FormatError> {
    if is_binary(bytes) {
        return Ok(read_binary(bytes));
    }
    let text = std::str::from_utf8(bytes).map_err(|_| syntax(0, "the file is not valid STL"))?;
    read_ascii(text)
}
