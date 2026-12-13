// tet-mesher - src/bin/tet-mesh/args.rs
// Command line words split into files, flags and flag values.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::HashMap;

/// Why a command ends without success.
pub enum Failure {
    /// The command line is wrong.
    Usage(String),
    /// A file cannot be read or written.
    Input(String),
    /// Meshing failed or a check found errors.
    Failed(String),
}

/// Positional words and the values of flags, in command line order.
pub struct Words {
    pub files: Vec<String>,
    values: HashMap<String, Vec<String>>,
}

impl Words {
    /// Splits the words; `valued` names the flags that take a value,
    /// `switches` those that stand alone.
    pub fn parse(words: &[String], valued: &[&str], switches: &[&str]) -> Result<Words, Failure> {
        let mut result = Words {
            files: Vec::new(),
            values: HashMap::new(),
        };
        let mut at = 0;
        while at < words.len() {
            let word = &words[at];
            let name = if word == "-o" {
                "--output"
            } else {
                word.as_str()
            };
            if valued.contains(&name) {
                let value = words
                    .get(at + 1)
                    .ok_or_else(|| Failure::Usage(format!("{word} needs a value")))?;
                result
                    .values
                    .entry(name.to_string())
                    .or_default()
                    .push(value.clone());
                at += 2;
                continue;
            }
            if switches.contains(&name) {
                result.values.entry(name.to_string()).or_default();
            } else if name.starts_with('-') {
                return Err(Failure::Usage(format!("unknown option '{word}'")));
            } else {
                result.files.push(word.clone());
            }
            at += 1;
        }
        Ok(result)
    }

    /// Whether the switch was given.
    pub fn has(&self, name: &str) -> bool {
        self.values.contains_key(name)
    }

    /// All values of the flag.
    pub fn all(&self, name: &str) -> &[String] {
        self.values
            .get(name)
            .map_or(&[], |values| values.as_slice())
    }

    /// The last value of the flag parsed as a number, if given.
    pub fn number<T: std::str::FromStr>(&self, name: &str) -> Result<Option<T>, Failure> {
        let Some(text) = self.all(name).last() else {
            return Ok(None);
        };
        let value = text
            .parse::<T>()
            .map_err(|_| Failure::Usage(format!("{name}: '{text}' is not a valid number")))?;
        Ok(Some(value))
    }
}
