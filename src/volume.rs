// tet-mesher - src/volume.rs
// Delaunay tetrahedralisation of every part from its surface and interior points.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Each part gets its own tetrahedralisation of the points of its shell and
//! of interior points spaced by the size field, inserted along a Morton
//! curve so the walks stay short. Surface edges are then split until every
//! surface triangle is a face (see `recover`), and the tetrahedra the surface
//! encloses form the part. Points keep the numbers of the input, interior
//! and recovery points follow behind.

use std::time::Instant;

use crate::balls::Balls;
use crate::classify::inside;
use crate::error::Error;
use crate::field::SizeField;
use crate::input::{check, Input, Options};
use crate::recover::recover;
use crate::seeds::seeds;
use crate::shell::Shell;
use crate::solid::Solid;
use crate::work::Work;

/// Tetrahedra of one part over the points of the mesh.
#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    /// Number of the part, taken from its shell.
    pub part: usize,
    /// Corners in the order with a positive triple product of the edges
    /// from the first corner.
    pub tets: Vec<[usize; 4]>,
}

/// The tetrahedral mesh of all parts.
#[derive(Debug, Clone, PartialEq)]
pub struct Mesh {
    /// Input points first, then interior points, then recovery points and
    /// the points the improvement puts where flat tetrahedra are split.
    pub points: Vec<[f64; 3]>,
    /// The shells with the edges the recovery split; every triangle is a
    /// face of a tetrahedron of the block with the same index.
    pub shells: Vec<Shell>,
    /// One block per shell, in the order of the shells.
    pub blocks: Vec<Block>,
    /// Points added by the recovery.
    pub recovered: usize,
    /// Rounds of the recovery.
    pub rounds: usize,
    /// Seconds the tetrahedralisation took.
    pub seconds: f64,
}

impl Mesh {
    /// Number of tetrahedra over all blocks.
    pub fn tet_count(&self) -> usize {
        self.blocks.iter().map(|block| block.tets.len()).sum()
    }
}

fn morton(point: [f64; 3], low: [f64; 3], scale: f64) -> u64 {
    let spread = |value: f64| {
        let mut bits = ((value * scale).max(0.0) as u64).min((1 << 21) - 1);
        let mut out = 0u64;
        for bit in 0..21 {
            out |= (bits & 1) << (3 * bit);
            bits >>= 1;
        }
        out
    };
    let [x, y, z] = [0, 1, 2].map(|axis| point[axis] - low[axis]);
    spread(x) | spread(y) << 1 | spread(z) << 2
}

/// The refusal of a mesh with `points` points.
#[track_caller]
fn too_many(points: usize, limit: usize) -> Error {
    let at = std::panic::Location::caller();
    crate::trace::line(|| format!("tet mesh: point limit at {}:{}", at.file(), at.line()));
    Error::TooManyPoints { points, limit }
}

fn bounds(points: &[[f64; 3]]) -> ([f64; 3], [f64; 3]) {
    let low = [0, 1, 2].map(|axis| points.iter().map(|p| p[axis]).fold(f64::MAX, f64::min));
    let high = [0, 1, 2].map(|axis| points.iter().map(|p| p[axis]).fold(f64::MIN, f64::max));
    (low, high)
}

/// The tetrahedralisation of one shell with its interior points.
fn work(
    input: &Input,
    field: &dyn SizeField,
    limit: usize,
    shell: &Shell,
    points: &mut Vec<[f64; 3]>,
) -> Result<Work, Error> {
    let mut own: Vec<usize> = shell.triangles.iter().flatten().copied().collect();
    own.sort_unstable();
    own.dedup();
    let own_points: Vec<[f64; 3]> = own.iter().map(|at| input.points[*at]).collect();
    let solid = Solid::new(&input.points, shell);
    let corners = shell.triangles.iter().map(|t| t.map(|at| input.points[at]));
    let balls = Balls::new(corners, 0.5 * field.largest());
    let started = Instant::now();
    let surface_points = own.len();
    let mut order = own;
    let inner = seeds(field, &solid, &own_points, &balls);
    // The whole count tells the caller how far the mesh is over the limit.
    if points.len() + inner.len() > limit {
        return Err(too_many(points.len() + inner.len(), limit));
    }
    for point in inner {
        order.push(points.len());
        points.push(point);
    }
    let seeded = started.elapsed().as_secs_f64();
    let (low, high) = bounds(&own_points);
    let span = (0..3)
        .map(|axis| high[axis] - low[axis])
        .fold(1e-9, f64::max);
    let scale = ((1u64 << 21) - 1) as f64 / span;
    order.sort_by_key(|at| morton(points[*at], low, scale));
    let mut work = Work::new(low, high);
    for at in order {
        work.add(at, points[at]).inspect_err(|_| {
            crate::trace::line(|| format!("tet volume: point {at} at {:?} fails", points[at]));
        })?;
    }
    crate::trace::line(|| {
        let inner = points.len() - surface_points;
        let added = started.elapsed().as_secs_f64() - seeded;
        format!("tet volume: shell {surface_points} surface points, seeds to {inner} in {seeded:.2} s, added in {added:.2} s")
    });
    Ok(work)
}

/// The tetrahedral mesh of the input with interior points spaced by the
/// field, before quality improvement.
pub fn tetrahedralize(
    input: &Input,
    field: &dyn SizeField,
    options: &Options,
) -> Result<Mesh, Error> {
    check(input, field, options)?;
    let start = Instant::now();
    let limit = options.point_limit;
    let mut points = input.points.clone();
    let mut works = Vec::with_capacity(input.shells.len());
    for shell in &input.shells {
        works.push(work(input, field, limit, shell, &mut points)?);
    }
    let mut shells = input.shells.clone();
    let before = points.len();
    let rounds = recover(&mut points, &mut shells, &mut works)?;
    if points.len() > limit {
        return Err(too_many(points.len(), limit));
    }
    crate::trace::line(|| {
        format!(
            "tet volume: recovered at {:.2} s",
            start.elapsed().as_secs_f64()
        )
    });
    let blocks = shells
        .iter()
        .zip(&works)
        .map(|(shell, work)| Block {
            part: shell.part,
            tets: inside(work, shell),
        })
        .collect();
    Ok(Mesh {
        recovered: points.len() - before,
        points,
        shells,
        blocks,
        rounds,
        seconds: start.elapsed().as_secs_f64(),
    })
}
