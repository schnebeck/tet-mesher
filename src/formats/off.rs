// tet-mesher - src/formats/off.rs
// Reader of OFF surfaces.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The file starts with `OFF`, then the counts of vertices, faces and
//! edges, one vertex per line and one face per line as the corner count
//! followed by the corner indices from 0. Values after the coordinates or
//! the corners (colours) are ignored. A face with more than three corners
//! is split into a fan from its first corner, which is right for convex
//! faces only. Vertices are taken as they are, without merging.

use super::error::{syntax, FormatError};
use super::text::{lines, point, whole};
use super::types::Surface;

fn strip(line: &str) -> &str {
    line.split('#').next().unwrap_or("").trim()
}

/// The surface of an OFF file, one shell.
pub fn read(text: &str) -> Result<Surface, FormatError> {
    let mut rows = lines(text, "#")
        .map(|(number, line)| (number, strip(line)))
        .filter(|(_, line)| !line.is_empty());
    let (first, header) = rows.next().ok_or_else(|| syntax(0, "the file is empty"))?;
    let mut tokens: Vec<&str> = header.split_whitespace().collect();
    if !tokens[0].eq_ignore_ascii_case("off") {
        return Err(syntax(first, "the file does not start with OFF"));
    }
    tokens.remove(0);
    let mut counts_line = first;
    if tokens.is_empty() {
        let (number, line) = rows
            .next()
            .ok_or_else(|| syntax(first, "the counts are missing"))?;
        tokens = line.split_whitespace().collect();
        counts_line = number;
    }
    if tokens.len() < 2 {
        return Err(syntax(counts_line, "expected the vertex and face counts"));
    }
    let vertices = whole(tokens[0], counts_line)? as usize;
    let faces = whole(tokens[1], counts_line)? as usize;
    let mut surface = Surface::default();
    for _ in 0..vertices {
        let (number, line) = rows
            .next()
            .ok_or_else(|| syntax(0, "vertices are missing"))?;
        let values: Vec<&str> = line.split_whitespace().collect();
        surface.points.push(point(&values, number)?);
    }
    for _ in 0..faces {
        let (number, line) = rows.next().ok_or_else(|| syntax(0, "faces are missing"))?;
        let values: Vec<&str> = line.split_whitespace().collect();
        let count = whole(values[0], number)? as usize;
        if count < 3 || values.len() < count + 1 {
            return Err(syntax(number, "a face needs at least three corners"));
        }
        let mut corners = Vec::with_capacity(count);
        for token in &values[1..=count] {
            let corner = whole(token, number)? as usize;
            if corner >= vertices {
                return Err(syntax(number, format!("vertex {corner} does not exist")));
            }
            corners.push(corner);
        }
        for at in 1..count - 1 {
            surface
                .triangles
                .push([corners[0], corners[at], corners[at + 1]]);
            surface.shells.push(0);
        }
    }
    Ok(surface)
}
