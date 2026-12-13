// tet-mesher - src/formats/mod.rs
// Readers and writers of common surface and mesh file formats.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Surfaces come from STL (ASCII and binary) and OFF files; tetrahedral
//! meshes are written to and read from CalculiX/Abaqus input decks
//! (`.inp`) and Gmsh files (`.msh`, format 2.2 ASCII for writing, 2.2 and
//! 4.1 ASCII for reading). The format follows from the file extension.
//!
//! The readers keep the corner nodes of quadratic elements only, so every
//! mesh read is a mesh of linear tetrahedra for the checks.

mod elements;
mod error;
mod inp;
mod msh;
mod msh4;
mod off;
mod stl;
mod text;
mod types;
mod weld;
mod write;

use std::path::Path;

pub use elements::Elements;
pub use error::FormatError;
pub use types::{Surface, TetMesh};
pub use write::{write_inp, write_msh};

fn extension(path: &Path) -> String {
    let ext = path.extension().and_then(|ext| ext.to_str());
    ext.unwrap_or("").to_ascii_lowercase()
}

fn read_bytes(path: &Path) -> Result<Vec<u8>, FormatError> {
    std::fs::read(path).map_err(|error| FormatError::Io {
        path: path.display().to_string(),
        message: error.to_string(),
    })
}

fn read_text(path: &Path) -> Result<String, FormatError> {
    let bytes = read_bytes(path)?;
    String::from_utf8(bytes).map_err(|_| FormatError::Syntax {
        line: 0,
        message: "the file is not text".to_string(),
    })
}

/// Reads a surface from an STL or OFF file. Points of an STL file with
/// equal coordinates are merged; every `solid` of an ASCII STL file
/// becomes a shell of its own.
pub fn read_surface(path: &Path) -> Result<Surface, FormatError> {
    match extension(path).as_str() {
        "stl" => stl::read(&read_bytes(path)?),
        "off" => off::read(&read_text(path)?),
        other => Err(FormatError::Extension(other.to_string())),
    }
}

/// Reads an STL file from its bytes.
pub fn parse_stl(bytes: &[u8]) -> Result<Surface, FormatError> {
    stl::read(bytes)
}

/// Reads an OFF file from its text.
pub fn parse_off(text: &str) -> Result<Surface, FormatError> {
    off::read(text)
}

/// Reads the tetrahedra of a CalculiX/Abaqus input deck or a Gmsh file.
pub fn read_tets(path: &Path) -> Result<TetMesh, FormatError> {
    match extension(path).as_str() {
        "inp" => inp::read(&read_text(path)?),
        "msh" => parse_msh(&read_text(path)?),
        other => Err(FormatError::Extension(other.to_string())),
    }
}

/// Reads the tetrahedra of a CalculiX/Abaqus input deck from its text.
pub fn parse_inp(text: &str) -> Result<TetMesh, FormatError> {
    inp::read(text)
}

/// Reads the tetrahedra of a Gmsh file (format 2.2 or 4.1, ASCII) from its text.
pub fn parse_msh(text: &str) -> Result<TetMesh, FormatError> {
    if msh4::is_version_four(text) {
        msh4::read(text)
    } else {
        msh::read(text)
    }
}
