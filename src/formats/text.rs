// tet-mesher - src/formats/text.rs
// Number parsing with line numbers and number formatting for the writers.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use super::error::{syntax, FormatError};

/// A real number of the line; Fortran exponents with `d` are accepted.
pub fn real(token: &str, line: usize) -> Result<f64, FormatError> {
    let cleaned = token.trim().replace(['d', 'D'], "e");
    match cleaned.parse::<f64>() {
        Ok(value) if value.is_finite() => Ok(value),
        _ => Err(syntax(line, format!("'{token}' is not a finite number"))),
    }
}

/// A whole number of the line.
pub fn whole(token: &str, line: usize) -> Result<u64, FormatError> {
    token
        .trim()
        .parse::<u64>()
        .map_err(|_| syntax(line, format!("'{token}' is not a whole number")))
}

/// Three coordinates from the tokens.
pub fn point(tokens: &[&str], line: usize) -> Result<[f64; 3], FormatError> {
    if tokens.len() < 3 {
        return Err(syntax(line, "a point needs three coordinates"));
    }
    Ok([
        real(tokens[0], line)?,
        real(tokens[1], line)?,
        real(tokens[2], line)?,
    ])
}

/// The number as short text that reads back to the same value and fits
/// fixed line lengths: plain for moderate sizes, with exponent otherwise.
pub fn number(value: f64) -> String {
    let size = value.abs();
    if value == 0.0 || (1e-4..1e12).contains(&size) {
        format!("{value:?}")
    } else {
        format!("{value:e}")
    }
}

/// Lines with their numbers counted from 1, comments and blanks dropped.
pub fn lines<'a>(text: &'a str, comment: &'a str) -> impl Iterator<Item = (usize, &'a str)> + 'a {
    let keep = move |(index, raw): (usize, &'a str)| {
        let line = raw.trim();
        let skip = line.is_empty() || (!comment.is_empty() && line.starts_with(comment));
        (!skip).then_some((index + 1, line))
    };
    text.lines().enumerate().filter_map(keep)
}
