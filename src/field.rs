// tet-mesher - src/field.rs
// The size field that sets the wished edge length at every point.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The mesher asks the field for the edge length at the centres of the
//! cells of an octree and spaces the interior points by it. The smallest
//! size sets the cell of the hash grids that look for near points, the
//! largest size the cell of the grid of diametral balls.

/// Wished edge length of the tetrahedra at every point.
pub trait SizeField {
    /// Edge length at the point; positive and finite.
    fn size_at(&self, point: [f64; 3]) -> f64;
    /// Smallest edge length anywhere; positive and finite.
    fn smallest(&self) -> f64;
    /// Largest edge length anywhere; not below the smallest.
    fn largest(&self) -> f64;
}

/// The same edge length everywhere.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UniformSize {
    pub size: f64,
}

impl UniformSize {
    /// A field with the edge length `size` everywhere.
    pub fn new(size: f64) -> UniformSize {
        UniformSize { size }
    }
}

impl SizeField for UniformSize {
    fn size_at(&self, _point: [f64; 3]) -> f64 {
        self.size
    }

    fn smallest(&self) -> f64 {
        self.size
    }

    fn largest(&self) -> f64 {
        self.size
    }
}
