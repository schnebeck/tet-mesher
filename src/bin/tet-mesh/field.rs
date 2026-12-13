// tet-mesher - src/bin/tet-mesh/field.rs
// Size field with a uniform edge length and finer spots that grow out to it.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! At a distance d from a spot with the length s the field asks for
//! s + growth * d, and nowhere more than the uniform length.

use tet_mesher::SizeField;

use crate::args::Failure;

/// Uniform edge length, refined around spots.
pub struct Refined {
    pub size: f64,
    pub growth: f64,
    pub spots: Vec<([f64; 3], f64)>,
}

impl Refined {
    /// Reads a spot written as `x,y,z,length`.
    pub fn spot(text: &str) -> Result<([f64; 3], f64), Failure> {
        let values: Vec<f64> = text
            .split(',')
            .map(|part| part.trim().parse::<f64>())
            .collect::<Result<_, _>>()
            .map_err(|_| Failure::Usage(format!("--refine: '{text}' is not x,y,z,length")))?;
        let finite = values.iter().all(|value| value.is_finite());
        if values.len() != 4 || !finite || values[3] <= 0.0 {
            return Err(Failure::Usage(format!(
                "--refine: '{text}' is not x,y,z,length"
            )));
        }
        Ok(([values[0], values[1], values[2]], values[3]))
    }
}

impl SizeField for Refined {
    fn size_at(&self, point: [f64; 3]) -> f64 {
        let near = |(spot, size): &([f64; 3], f64)| {
            let distance = (0..3)
                .map(|axis| (point[axis] - spot[axis]).powi(2))
                .sum::<f64>();
            size + self.growth * distance.sqrt()
        };
        self.spots.iter().map(near).fold(self.size, f64::min)
    }

    fn smallest(&self) -> f64 {
        self.spots
            .iter()
            .map(|spot| spot.1)
            .fold(self.size, f64::min)
    }

    fn largest(&self) -> f64 {
        self.size
    }
}
