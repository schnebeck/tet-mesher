// tet-mesher - src/bin/tet-mesh/check.rs
// The check command: validates a surface file or a tetrahedral mesh file.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::Path;

use tet_mesher::check::{validate, validate_surface, Checks};
use tet_mesher::formats::{read_surface, read_tets, Surface};

use crate::args::{Failure, Words};

const VALUED: [&str; 5] = [
    "--surface",
    "--skip",
    "--min-angle",
    "--tolerance",
    "--listed",
];
const SWITCHES: [&str; 1] = ["--quick"];

fn selected(words: &Words) -> Result<Checks, Failure> {
    let mut checks = if words.has("--quick") {
        Checks::quick()
    } else {
        Checks::default()
    };
    for name in words.all("--skip") {
        let flag = match name.as_str() {
            "edges" => &mut checks.edges,
            "intersections" => &mut checks.intersections,
            "elements" => &mut checks.elements,
            "duplicates" => &mut checks.duplicates,
            "faces" => &mut checks.faces,
            "angles" => &mut checks.edge_angles,
            "reference" => &mut checks.reference,
            other => return Err(Failure::Usage(format!("--skip: unknown check '{other}'"))),
        };
        *flag = false;
    }
    if let Some(angle) = words.number::<f64>("--min-angle")? {
        checks.min_angle = angle;
    }
    if let Some(tolerance) = words.number::<f64>("--tolerance")? {
        checks.tolerance = tolerance;
    }
    if let Some(listed) = words.number::<usize>("--listed")? {
        checks.listed = listed;
    }
    Ok(checks)
}

fn surface_file(path: &str) -> Result<Surface, Failure> {
    read_surface(Path::new(path)).map_err(|error| Failure::Input(format!("{path}: {error}")))
}

fn is_surface(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    lower.ends_with(".stl") || lower.ends_with(".off")
}

/// Runs `tet-mesh check`.
pub fn run(rest: &[String]) -> Result<(), Failure> {
    let words = Words::parse(rest, &VALUED, &SWITCHES)?;
    let [file] = words.files.as_slice() else {
        return Err(Failure::Usage("check needs exactly one file".into()));
    };
    let checks = selected(&words)?;
    let report = if is_surface(file) {
        validate_surface(&surface_file(file)?, &checks)
    } else {
        let mesh = read_tets(Path::new(file))
            .map_err(|error| Failure::Input(format!("{file}: {error}")))?;
        let references = words.all("--surface").iter().map(|path| surface_file(path));
        let references = references.collect::<Result<Vec<_>, _>>()?;
        let reference = (!references.is_empty()).then(|| Surface::merge(&references));
        validate(&mesh, reference.as_ref(), &checks)
    };
    println!("{file}:\n{report}");
    if report.passed() {
        Ok(())
    } else {
        Err(Failure::Failed(format!("{file} failed the checks")))
    }
}
