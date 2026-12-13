// tet-mesher - src/input.rs
// The input of the mesher: points, closed shells and the point limit.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The input is checked before any work starts: it holds shells, every
//! point is finite, every triangle names three different existing points,
//! a shell that gives the kinds of its triangles gives one per triangle,
//! every shell is closed and consistently oriented and the size field has
//! positive finite bounds. The point limit is checked once the interior
//! points of a part are known.

use crate::error::Error;
use crate::field::SizeField;
use crate::quality::closed;
use crate::shell::Shell;

/// Largest number of input and interior points unless the options set another.
pub const DEFAULT_POINT_LIMIT: usize = 60_000;

/// Points and the closed shells over them, one shell per part.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Input {
    pub points: Vec<[f64; 3]>,
    pub shells: Vec<Shell>,
}

/// Settings of a meshing run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Options {
    /// Largest number of input and interior points. The recovery of the
    /// surface adds the points it needs beyond.
    pub point_limit: usize,
}

impl Default for Options {
    fn default() -> Options {
        Options {
            point_limit: DEFAULT_POINT_LIMIT,
        }
    }
}

fn bad_triangle(triangle: &[usize; 3], count: usize) -> bool {
    let [a, b, c] = *triangle;
    a >= count || b >= count || c >= count || a == b || b == c || c == a
}

/// Refuses an input the mesher cannot work on.
pub(crate) fn check(input: &Input, field: &dyn SizeField) -> Result<(), Error> {
    if input.shells.is_empty() {
        return Err(Error::NoShells);
    }
    let finite = |point: &[f64; 3]| point.iter().all(|value| value.is_finite());
    if let Some(point) = input.points.iter().position(|point| !finite(point)) {
        return Err(Error::NonFinitePoint { point });
    }
    let count = input.points.len();
    for (index, shell) in input.shells.iter().enumerate() {
        let bad = shell
            .triangles
            .iter()
            .position(|triangle| bad_triangle(triangle, count));
        if let Some(triangle) = bad {
            let shell = index;
            return Err(Error::BadTriangle { shell, triangle });
        }
        let counted = |faces: &Vec<_>| faces.len() == shell.triangles.len();
        if !shell.faces.as_ref().is_none_or(counted) {
            return Err(Error::FaceCount { shell: index });
        }
        if shell.triangles.is_empty() || !closed(shell) {
            return Err(Error::OpenShell { shell: index });
        }
    }
    let [smallest, largest] = [field.smallest(), field.largest()];
    let positive = |value: f64| value.is_finite() && value > 0.0;
    if !positive(smallest) || !positive(largest) || smallest > largest {
        return Err(Error::SizeField);
    }
    Ok(())
}
