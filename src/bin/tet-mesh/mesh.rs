// tet-mesher - src/bin/tet-mesh/mesh.rs
// The mesh command: surface files in, tetrahedral mesh files out.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every shell of every input file becomes one part; points with equal
//! coordinates are merged across files, so parts that share a face with
//! the same triangles get matching nodes there.

use std::path::Path;
use std::time::Instant;

use tet_mesher::check::{validate_mesh, Checks};
use tet_mesher::formats::{read_surface, write_inp, write_msh, Surface};
use tet_mesher::{mesh, Options};

use crate::args::{Failure, Words};
use crate::field::Refined;

const VALUED: [&str; 5] = [
    "--output",
    "--size",
    "--refine",
    "--growth",
    "--point-limit",
];
const SWITCHES: [&str; 2] = ["--quadratic", "--check"];

fn diagonal(surface: &Surface) -> f64 {
    let mut low = [f64::INFINITY; 3];
    let mut high = [f64::NEG_INFINITY; 3];
    for point in &surface.points {
        for axis in 0..3 {
            low[axis] = low[axis].min(point[axis]);
            high[axis] = high[axis].max(point[axis]);
        }
    }
    (0..3)
        .map(|axis| (high[axis] - low[axis]).powi(2))
        .sum::<f64>()
        .sqrt()
}

fn field(words: &Words, surface: &Surface) -> Result<Refined, Failure> {
    let size = match words.number::<f64>("--size")? {
        Some(size) => size,
        None => {
            let size = diagonal(surface) / 20.0;
            println!("edge length {size:.6} (box diagonal / 20)");
            size
        }
    };
    let growth = words.number::<f64>("--growth")?.unwrap_or(0.3);
    let valid = size.is_finite() && size > 0.0 && growth.is_finite() && growth >= 0.0;
    if !valid {
        return Err(Failure::Usage(
            "--size must be positive, --growth not negative".into(),
        ));
    }
    let spots = words.all("--refine").iter().map(|text| Refined::spot(text));
    let spots = spots.collect::<Result<Vec<_>, _>>()?;
    Ok(Refined {
        size,
        growth,
        spots,
    })
}

fn write(path: &str, text: String) -> Result<(), Failure> {
    std::fs::write(path, text)
        .map_err(|error| Failure::Input(format!("cannot write {path}: {error}")))?;
    println!("wrote {path}");
    Ok(())
}

/// Runs `tet-mesh mesh`.
pub fn run(rest: &[String]) -> Result<(), Failure> {
    let words = Words::parse(rest, &VALUED, &SWITCHES)?;
    if words.files.is_empty() || words.all("--output").is_empty() {
        return Err(Failure::Usage(
            "mesh needs surface files and -o <file>".into(),
        ));
    }
    for output in words.all("--output") {
        let ext = Path::new(output).extension().and_then(|ext| ext.to_str());
        if !matches!(
            ext.map(str::to_ascii_lowercase).as_deref(),
            Some("inp" | "msh")
        ) {
            return Err(Failure::Usage(format!(
                "{output}: the output must end in .inp or .msh"
            )));
        }
    }
    let mut surfaces = Vec::new();
    for file in &words.files {
        let surface = read_surface(Path::new(file))
            .map_err(|error| Failure::Input(format!("{file}: {error}")))?;
        surfaces.push(surface);
    }
    let surface = Surface::merge(&surfaces);
    let field = field(&words, &surface)?;
    let mut options = Options::default();
    if let Some(limit) = words.number::<usize>("--point-limit")? {
        options.point_limit = limit;
    }
    let started = Instant::now();
    let (result, report) = mesh(&surface.to_input(), &field, &options).map_err(|error| {
        Failure::Failed(format!(
            "meshing failed: {error}; 'tet-mesh check' on the surface may tell why"
        ))
    })?;
    println!("{report}");
    println!("meshed in {:.2} s", started.elapsed().as_secs_f64());
    let quadratic = words.has("--quadratic");
    for output in words.all("--output") {
        let text = if output.to_ascii_lowercase().ends_with(".inp") {
            write_inp(&result, quadratic)
        } else {
            write_msh(&result, quadratic)
        };
        write(output, text)?;
    }
    if words.has("--check") {
        let checked = validate_mesh(&result, &Checks::default());
        println!("check:\n{checked}");
        if !checked.passed() {
            return Err(Failure::Failed("the mesh failed the checks".into()));
        }
    }
    Ok(())
}
