// tet-mesher - src/check/report.rs
// Findings of the checks and the report that lists them.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;
use std::fmt;

/// What a finding is about. Every finding is an error of the mesh.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    /// A surface triangle with corners on one line or a repeated corner.
    DegenerateTriangle,
    /// A surface edge used by one triangle only.
    OpenEdge,
    /// A surface edge used by more than two triangles.
    NonManifoldEdge,
    /// A surface edge used twice in the same direction.
    Orientation,
    /// Two triangles of one shell intersect beyond their common corners.
    SelfIntersection,
    /// Triangles of two shells cross each other.
    Penetration,
    /// A tetrahedron with negative volume.
    InvertedTet,
    /// A tetrahedron with zero volume or a dihedral angle below the limit.
    DegenerateTet,
    /// Two nodes at the same place within the tolerance.
    DuplicateNode,
    /// A face shared by more than two tetrahedra.
    OverfullFace,
    /// Two tetrahedra on the same side of their common face.
    FoldedFace,
    /// The dihedral angles around an interior edge do not add up to 360 degrees.
    EdgeAngle,
    /// A boundary face of the mesh off the reference surface.
    OffSurface,
    /// A part of the reference surface no boundary face covers.
    Uncovered,
    /// Volume or boundary area of the mesh differ from the reference.
    Mismatch,
}

impl Kind {
    /// Short name of the check.
    pub fn name(self) -> &'static str {
        match self {
            Kind::DegenerateTriangle => "degenerate triangle",
            Kind::OpenEdge => "open edge",
            Kind::NonManifoldEdge => "non-manifold edge",
            Kind::Orientation => "inconsistent orientation",
            Kind::SelfIntersection => "self-intersection",
            Kind::Penetration => "penetration between shells",
            Kind::InvertedTet => "inverted tetrahedron",
            Kind::DegenerateTet => "degenerate tetrahedron",
            Kind::DuplicateNode => "duplicate node",
            Kind::OverfullFace => "face of more than two tetrahedra",
            Kind::FoldedFace => "folded face (overlapping tetrahedra)",
            Kind::EdgeAngle => "angle sum around interior edge (overlap)",
            Kind::OffSurface => "boundary face off the reference surface",
            Kind::Uncovered => "reference surface not covered",
            Kind::Mismatch => "volume or area differs from the reference",
        }
    }
}

/// All findings of one kind: how many and the first few described.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub kind: Kind,
    pub count: usize,
    pub examples: Vec<String>,
}

/// Result of a validation: findings by kind and lines of figures.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Report {
    pub findings: Vec<Finding>,
    /// Figures of the mesh: counts, angles, volumes, contacts.
    pub notes: Vec<String>,
    /// Seconds the checks took.
    pub seconds: f64,
}

impl Report {
    /// Number of errors over all kinds.
    pub fn errors(&self) -> usize {
        self.findings.iter().map(|finding| finding.count).sum()
    }

    /// Whether no check found an error.
    pub fn passed(&self) -> bool {
        self.errors() == 0
    }

    /// The count of findings of the kind.
    pub fn count(&self, kind: Kind) -> usize {
        let found = self.findings.iter().find(|finding| finding.kind == kind);
        found.map_or(0, |finding| finding.count)
    }
}

impl fmt::Display for Report {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        for note in &self.notes {
            writeln!(out, "  {note}")?;
        }
        for finding in &self.findings {
            writeln!(out, "ERROR {}: {}", finding.kind.name(), finding.count)?;
            for example in &finding.examples {
                writeln!(out, "    {example}")?;
            }
            if finding.count > finding.examples.len() {
                writeln!(out, "    ...")?;
            }
        }
        let kinds = self.findings.len();
        match self.errors() {
            0 => write!(out, "passed ({:.3} s)", self.seconds),
            errors => write!(out, "failed: {errors} errors in {kinds} checks"),
        }
    }
}

/// Gathers findings, keeping a bounded number of examples per kind.
pub(crate) struct Collector {
    listed: usize,
    found: BTreeMap<Kind, Finding>,
    pub notes: Vec<String>,
}

impl Collector {
    pub fn new(listed: usize) -> Collector {
        Collector {
            listed,
            found: BTreeMap::new(),
            notes: Vec::new(),
        }
    }

    /// Counts a finding; the text is built only while examples are wanted.
    pub fn add(&mut self, kind: Kind, text: impl FnOnce() -> String) {
        let finding = self.found.entry(kind).or_insert(Finding {
            kind,
            count: 0,
            examples: Vec::new(),
        });
        finding.count += 1;
        if finding.examples.len() < self.listed {
            finding.examples.push(text());
        }
    }

    pub fn note(&mut self, text: String) {
        self.notes.push(text);
    }

    pub fn finish(self, seconds: f64) -> Report {
        Report {
            findings: self.found.into_values().collect(),
            notes: self.notes,
            seconds,
        }
    }
}
