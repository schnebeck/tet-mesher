// tet-mesher - src/bin/tet-mesh/main.rs
// Command line program: meshes surface files and checks surfaces and meshes.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! `tet-mesh mesh` reads closed surfaces from STL or OFF files and writes
//! the tetrahedral mesh as CalculiX/Abaqus input deck or Gmsh file;
//! `tet-mesh check` validates a surface or a mesh file. Exit codes: 0 for
//! success, 1 when meshing fails or a check finds errors, 2 for a wrong
//! command line or an unreadable file.

mod args;
mod check;
mod field;
mod mesh;

use std::process::ExitCode;

const USAGE: &str = "\
usage:
  tet-mesh mesh <surface.stl|.off>... -o <mesh.inp|.msh> [options]
  tet-mesh check <file.inp|.msh|.stl|.off> [options]

mesh options:
  -o, --output <file>       output file, .inp (CalculiX/Abaqus) or .msh (Gmsh 2.2); repeatable
  --size <length>           edge length of the tetrahedra (default: box diagonal / 20)
  --refine <x,y,z,length>   finer edge length at a point, growing to --size; repeatable
  --growth <rate>           growth of the edge length per unit of distance (default 0.3)
  --quadratic               10-node tetrahedra (C3D10) with straight edges
  --point-limit <count>     input and interior points per part (default 60000)
  --check                   validate the mesh after meshing

check options:
  --surface <file.stl|.off> reference surface the mesh was made from; repeatable
  --quick                   cheap checks only: elements, faces, edges, duplicate nodes
  --skip <check>            leave out edges, intersections, elements, duplicates,
                            faces, angles or reference; repeatable
  --min-angle <degrees>     dihedral angle below which a tetrahedron is degenerate (default 0.1)
  --tolerance <relative>    distance tolerance relative to the box diagonal (default 1e-9)
  --listed <count>          examples shown per kind of error (default 10)
";

fn main() -> ExitCode {
    let all: Vec<String> = std::env::args().skip(1).collect();
    let Some(command) = all.first() else {
        eprint!("{USAGE}");
        return ExitCode::from(2);
    };
    let rest = &all[1..];
    let outcome = match command.as_str() {
        "mesh" => mesh::run(rest),
        "check" => check::run(rest),
        "help" | "-h" | "--help" => {
            print!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        "--version" | "-V" => {
            println!("tet-mesh {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        other => Err(args::Failure::Usage(format!("unknown command '{other}'"))),
    };
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(args::Failure::Usage(message)) => {
            eprintln!("tet-mesh: {message}");
            eprint!("{USAGE}");
            ExitCode::from(2)
        }
        Err(args::Failure::Input(message)) => {
            eprintln!("tet-mesh: {message}");
            ExitCode::from(2)
        }
        Err(args::Failure::Failed(message)) => {
            eprintln!("tet-mesh: {message}");
            ExitCode::from(1)
        }
    }
}
