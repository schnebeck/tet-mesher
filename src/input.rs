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
//! every shell is closed and consistently oriented, the size field has
//! positive finite bounds and the points stay within the limit.

use crate::error::Error;
use crate::field::SizeField;
use crate::quality::closed;
use crate::shell::Shell;

/// Largest number of points of a mesh unless the options set another.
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
    /// Largest number of points of the mesh, input points included.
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
pub(crate) fn check(input: &Input, field: &dyn SizeField, options: &Options) -> Result<(), Error> {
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
        if shell.triangles.is_empty() || !closed(shell) {
            return Err(Error::OpenShell { shell: index });
        }
    }
    let [smallest, largest] = [field.smallest(), field.largest()];
    let positive = |value: f64| value.is_finite() && value > 0.0;
    if !positive(smallest) || !positive(largest) || smallest > largest {
        return Err(Error::SizeField);
    }
    if count > options.point_limit {
        let limit = options.point_limit;
        return Err(Error::TooManyPoints {
            points: count,
            limit,
        });
    }
    Ok(())
}
