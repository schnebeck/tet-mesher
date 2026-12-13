// tet-mesher - tests/cli.rs
// The command line program on the sample surfaces and on broken files.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;
use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_tet-mesh"))
        .args(args)
        .output()
        .expect("tet-mesh starts")
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("tet-mesh-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("scratch directory");
    dir.join(name)
}

fn text(output: &Output) -> String {
    let mut all = String::from_utf8_lossy(&output.stdout).to_string();
    all.push_str(&String::from_utf8_lossy(&output.stderr));
    all
}

#[test]
fn meshes_the_cube_and_checks_the_files() {
    let inp = scratch("cube.inp");
    let msh = scratch("cube.msh");
    let [inp, msh] = [&inp, &msh].map(|path| path.to_str().expect("path").to_string());
    let made = run(&[
        "mesh",
        "data/cube.stl",
        "-o",
        &inp,
        "-o",
        &msh,
        "--size",
        "2",
        "--check",
    ]);
    assert!(made.status.success(), "{}", text(&made));
    assert!(text(&made).contains("passed"));
    for file in [&inp, &msh] {
        let checked = run(&["check", file, "--surface", "data/cube.stl"]);
        assert!(checked.status.success(), "{}", text(&checked));
    }
}

#[test]
fn meshes_the_tube_quadratic_with_a_refined_spot() {
    let inp = scratch("tube.inp");
    let inp = inp.to_str().expect("path");
    let args = [
        "mesh",
        "data/tube.off",
        "-o",
        inp,
        "--size",
        "2",
        "--quadratic",
    ];
    let made = run(&[&args[..], &["--refine", "10,0,20,0.8", "--check"]].concat());
    assert!(made.status.success(), "{}", text(&made));
    let deck = std::fs::read_to_string(inp).expect("deck written");
    assert!(deck.contains("TYPE=C3D10"));
    let checked = run(&["check", inp, "--surface", "data/tube.off", "--quick"]);
    assert!(checked.status.success(), "{}", text(&checked));
}

#[test]
fn broken_surface_fails_the_check() {
    let path = scratch("open.off");
    let open = "OFF\n4 3 0\n0 0 0\n1 0 0\n0 1 0\n0 0 1\n3 0 2 1\n3 0 1 3\n3 1 2 3\n";
    std::fs::write(&path, open).expect("write");
    let checked = run(&["check", path.to_str().expect("path")]);
    assert_eq!(checked.status.code(), Some(1), "{}", text(&checked));
    assert!(text(&checked).contains("open edge"));
}

#[test]
fn wrong_command_lines_exit_with_two() {
    assert_eq!(run(&[]).status.code(), Some(2));
    assert_eq!(run(&["mesh", "data/cube.stl"]).status.code(), Some(2));
    assert_eq!(
        run(&["check", "data/cube.stl", "--bogus"]).status.code(),
        Some(2)
    );
    assert_eq!(run(&["check", "missing.inp"]).status.code(), Some(2));
    let out = run(&["mesh", "data/cube.stl", "-o", "cube.vtk"]);
    assert_eq!(out.status.code(), Some(2));
}
