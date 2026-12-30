//! Pengecekan program luar yang dibutuhkan Aplikasi.

use std::process::{Command, Stdio};

use serde::Serialize;

use crate::store::GRAPHIFY_VERSION;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Dependency {
    name: &'static str,
    /// `None` berarti program tidak ditemukan.
    version: Option<String>,
    /// Versi yang dikunci Aplikasi, kalau ada.
    required: Option<&'static str>,
    ok: bool,
}

pub fn check() -> Vec<Dependency> {
    [("git", None), ("graphify", Some(GRAPHIFY_VERSION))]
        .into_iter()
        .map(|(name, required)| {
            let version = version_of(name);
            let ok = match (&version, required) {
                (Some(v), Some(r)) => v == r,
                (v, _) => v.is_some(),
            };
            Dependency { name, version, required, ok }
        })
        .collect()
}

/// Mengambil angka versi dari keluaran seperti `git version 2.43.0`.
fn version_of(program: &str) -> Option<String> {
    let mut cmd = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let out = cmd.arg("--version").stdin(Stdio::null()).output().ok()?;
    if !out.status.success() {
        return None;
    }
    String::from_utf8_lossy(&out.stdout)
        .split_whitespace()
        .find(|w| w.starts_with(|c: char| c.is_ascii_digit()))
        .map(str::to_string)
}
