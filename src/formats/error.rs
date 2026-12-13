// tet-mesher - src/formats/error.rs
// Reasons why a file cannot be read.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::fmt;

/// Reason why a surface or mesh file is not read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormatError {
    /// The file cannot be opened or read.
    Io { path: String, message: String },
    /// The file extension names no known format.
    Extension(String),
    /// The text breaks the format; `line` counts from 1, 0 means the whole file.
    Syntax { line: usize, message: String },
    /// The file uses a part of the format the reader does not handle.
    Unsupported { line: usize, what: String },
}

impl fmt::Display for FormatError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FormatError::Io { path, message } => write!(out, "cannot read {path}: {message}"),
            FormatError::Extension(ext) => {
                write!(out, "unknown file extension '{ext}'")
            }
            FormatError::Syntax { line: 0, message } => write!(out, "{message}"),
            FormatError::Syntax { line, message } => write!(out, "line {line}: {message}"),
            FormatError::Unsupported { line, what } => {
                write!(out, "line {line}: {what} is not supported")
            }
        }
    }
}

impl std::error::Error for FormatError {}

/// A syntax error at the line.
pub(crate) fn syntax(line: usize, message: impl Into<String>) -> FormatError {
    FormatError::Syntax {
        line,
        message: message.into(),
    }
}
