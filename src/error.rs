// tet-mesher - src/error.rs
// Reasons why the mesher refuses an input.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::fmt;

/// Reason why an input is not meshed. Every refusal carries one of these;
/// the mesher does not panic on bad input and gives no partial result.
#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    /// The input holds no shell.
    NoShells,
    /// A point has a coordinate that is not a finite number.
    NonFinitePoint { point: usize },
    /// A triangle refers to a point that does not exist or names one point twice.
    BadTriangle { shell: usize, triangle: usize },
    /// The shell gives the kinds of its triangles, but not one per triangle.
    FaceCount { shell: usize },
    /// The shell is not closed or not consistently oriented: some edge is
    /// not used exactly once in each direction.
    OpenShell { shell: usize },
    /// The size field reports a smallest or largest size that is not a
    /// positive finite number, or a smallest size above the largest.
    SizeField,
    /// The input and interior points exceed the limit.
    TooManyPoints { points: usize, limit: usize },
    /// The Delaunay insertion failed or the recovery could not bring every
    /// surface triangle into the mesh within its bounds.
    Triangulation,
}

impl fmt::Display for Error {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::NoShells => write!(out, "the input holds no shell"),
            Error::NonFinitePoint { point } => {
                write!(out, "point {point} has a coordinate that is not finite")
            }
            Error::BadTriangle { shell, triangle } => write!(
                out,
                "triangle {triangle} of shell {shell} refers to a missing or repeated point"
            ),
            Error::FaceCount { shell } => write!(
                out,
                "shell {shell} gives a kind for a different number of triangles"
            ),
            Error::OpenShell { shell } => write!(
                out,
                "shell {shell} is not closed or not consistently oriented"
            ),
            Error::SizeField => write!(out, "the size field has no positive finite bounds"),
            Error::TooManyPoints { points, limit } => {
                write!(out, "the mesh needs {points} points, the limit is {limit}")
            }
            Error::Triangulation => write!(out, "the tetrahedralisation failed"),
        }
    }
}

impl std::error::Error for Error {}
