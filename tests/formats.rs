// tet-mesher - tests/formats.rs
// Readers and writers of STL, OFF, CalculiX/Abaqus and Gmsh files.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::Path;

use tet_mesher::formats::{
    parse_inp, parse_msh, parse_off, parse_stl, read_surface, write_inp, write_msh, FormatError,
    Surface,
};
use tet_mesher::{closed, enclosed_volume, mesh, Options, UniformSize};

fn cube() -> Surface {
    read_surface(Path::new("data/cube.stl")).expect("sample cube reads")
}

/// The surface as binary STL bytes.
fn binary(surface: &Surface) -> Vec<u8> {
    let mut bytes = vec![b' '; 80];
    bytes.extend((surface.triangles.len() as u32).to_le_bytes());
    for triangle in &surface.triangles {
        bytes.extend([0u8; 12]);
        for corner in triangle {
            for value in surface.points[*corner] {
                bytes.extend((value as f32).to_le_bytes());
            }
        }
        bytes.extend([0u8; 2]);
    }
    bytes
}

#[test]
fn ascii_stl_merges_the_corners() {
    let surface = cube();
    assert_eq!(surface.triangles.len(), 300);
    assert_eq!(surface.points.len(), 152);
    assert_eq!(surface.shell_count(), 1);
    let input = surface.to_input();
    assert!(closed(&input.shells[0]));
    let volume = enclosed_volume(&input.points, &input.shells[0]);
    assert!((volume - 1000.0).abs() < 1e-9);
}

#[test]
fn binary_stl_reads_like_ascii() {
    let surface = cube();
    let again = parse_stl(&binary(&surface)).expect("binary reads");
    assert_eq!(again, surface);
}

#[test]
fn every_ascii_solid_is_a_shell() {
    let facet = |z: f64| {
        format!("facet normal 0 0 1\nouter loop\nvertex 0 0 {z}\nvertex 1 0 {z}\nvertex 0 1 {z}\nendloop\nendfacet\n")
    };
    let text = format!(
        "solid a\n{}endsolid a\nsolid b\n{}endsolid b\n",
        facet(0.0),
        facet(1.0)
    );
    let surface = parse_stl(text.as_bytes()).expect("two solids read");
    assert_eq!(surface.shells, vec![0, 1]);
    assert_eq!(surface.points.len(), 6);
}

#[test]
fn broken_stl_names_the_line() {
    let text = "solid a\nfacet normal 0 0 1\nouter loop\nvertex 0 0 x\n";
    let error = parse_stl(text.as_bytes()).expect_err("bad number");
    assert!(
        matches!(error, FormatError::Syntax { line: 4, .. }),
        "{error}"
    );
    let two = "solid a\nfacet normal 0 0 1\nouter loop\nvertex 0 0 0\nvertex 1 0 0\nendloop\n";
    let error = parse_stl(two.as_bytes()).expect_err("two vertices");
    assert!(
        matches!(error, FormatError::Syntax { line: 6, .. }),
        "{error}"
    );
}

#[test]
fn off_splits_polygons_into_fans() {
    let text = "OFF\n# a square and a triangle\n4 2 0\n0 0 0\n1 0 0\n1 1 0\n0 1 0\n4 0 1 2 3\n3 0 2 1 255 0 0\n";
    let surface = parse_off(text).expect("off reads");
    assert_eq!(surface.triangles, vec![[0, 1, 2], [0, 2, 3], [0, 2, 1]]);
    let tube = read_surface(Path::new("data/tube.off")).expect("sample tube reads");
    assert_eq!(tube.triangles.len(), 3072);
    assert!(closed(&tube.to_input().shells[0]));
}

#[test]
fn off_refuses_missing_vertices() {
    let error = parse_off("OFF\n3 1 0\n0 0 0\n1 0 0\n0 1 0\n3 0 1 5\n").expect_err("index");
    assert!(
        matches!(error, FormatError::Syntax { line: 6, .. }),
        "{error}"
    );
}

#[test]
fn input_deck_round_trip_linear_and_quadratic() {
    let input = cube().to_input();
    let (result, report) = mesh(&input, &UniformSize::new(3.0), &Options::default()).expect("mesh");
    let linear = parse_inp(&write_inp(&result, false)).expect("linear deck reads");
    assert_eq!(linear.tets.len(), report.tets);
    assert_eq!(linear.names, vec!["PART1".to_string()]);
    let quadratic_text = write_inp(&result, true);
    assert!(quadratic_text.contains("TYPE=C3D10"));
    let quadratic = parse_inp(&quadratic_text).expect("quadratic deck reads");
    assert_eq!(quadratic.tets, linear.tets);
    assert!(quadratic.points.len() > linear.points.len());
    let line = quadratic_text
        .lines()
        .find(|line| line.starts_with("1, "))
        .unwrap_or("");
    assert_eq!(line.split(',').count(), 4);
}

#[test]
fn gmsh_round_trip_keeps_the_tetrahedra() {
    let input = cube().to_input();
    let (result, _) = mesh(&input, &UniformSize::new(3.0), &Options::default()).expect("mesh");
    let read = parse_msh(&write_msh(&result, false)).expect("gmsh reads");
    let triangles: usize = result
        .shells
        .iter()
        .map(|shell| shell.triangles.len())
        .sum();
    assert_eq!(read.tets.len(), result.tet_count());
    assert_eq!(read.skipped, triangles);
    let quadratic = parse_msh(&write_msh(&result, true)).expect("quadratic gmsh reads");
    assert_eq!(quadratic.tets, read.tets);
}

#[test]
fn input_deck_reader_skips_other_elements_and_joins_lines() {
    let text = "*HEADING\nother tool\n*NODE\n10, 0, 0, 0\n11, 1, 0, 0\n12, 0, 1, 0\n13, 0, 0, 1\n\
        *ELEMENT, TYPE=S3, ELSET=SKIN\n1, 10, 11, 12\n*ELEMENT, TYPE=C3D4, ELSET=Body\n7, 10, 11,\n12, 13\n\
        *STEP\n*STATIC\n*END STEP\n";
    let mesh = parse_inp(text).expect("deck reads");
    assert_eq!(mesh.tets, vec![[0, 1, 2, 3]]);
    assert_eq!(mesh.tet_ids, vec![7]);
    assert_eq!(mesh.names, vec!["BODY".to_string()]);
    assert_eq!(mesh.skipped, 1);
    let error = parse_inp("*NODE\n1, 0, 0, 0\n*INCLUDE, INPUT=more.inp\n").expect_err("include");
    assert!(
        matches!(error, FormatError::Unsupported { line: 3, .. }),
        "{error}"
    );
    let error =
        parse_inp("*NODE\n1, 0, 0, 0\n*ELEMENT, TYPE=C3D4\n1, 1, 2, 3, 4\n").expect_err("node");
    assert!(
        matches!(error, FormatError::Syntax { line: 4, .. }),
        "{error}"
    );
}

#[test]
fn gmsh_four_reads_entity_blocks() {
    let text = "$MeshFormat\n4.1 0 8\n$EndMeshFormat\n$Nodes\n1 4 1 4\n3 1 0 4\n1\n2\n3\n4\n\
        0 0 0\n1 0 0\n0 1 0\n0 0 1\n$EndNodes\n$Elements\n2 2 1 2\n2 1 2 1\n1 1 2 3\n3 1 4 1\n2 1 2 3 4\n\
        $EndElements\n";
    let mesh = parse_msh(text).expect("format 4.1 reads");
    assert_eq!(mesh.tets, vec![[0, 1, 2, 3]]);
    assert_eq!(mesh.names, vec!["volume 1".to_string()]);
    assert_eq!(mesh.skipped, 1);
    let binary = text.replace("4.1 0 8", "4.1 1 8");
    assert!(matches!(
        parse_msh(&binary),
        Err(FormatError::Unsupported { .. })
    ));
}
