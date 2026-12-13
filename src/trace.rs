// tet-mesher - src/trace.rs
// Diagnostic lines on standard error, switched on by an environment variable.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! With `TET_MESHER_TRACE` set, the mesher writes one line per stage and
//! per recovery round to standard error. Without it nothing is written and
//! the text of a line is never built.

use std::sync::OnceLock;

/// Whether the diagnostic lines are switched on.
pub fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("TET_MESHER_TRACE").is_some())
}

/// Writes the line if tracing is on.
pub fn line(text: impl FnOnce() -> String) {
    if on() {
        eprintln!("tet-mesher: {}", text());
    }
}
