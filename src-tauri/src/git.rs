use std::{
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

use crate::error::{AppError, Result};

/// Menjalankan `git` dengan argumen terpisah, tanpa shell.
fn git(cwd: Option<&Path>, args: &[&str]) -> Result<String> {
    let mut cmd = Command::new("git");
    if let Some(dir) = cwd {
        cmd.current_dir(dir);
    }
    // Variabel ini bisa mengalihkan perintah ke repo lain, misalnya saat dibuka dari git hook.
    for var in ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE"] {
        cmd.env_remove(var);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let out = cmd
        .args(args)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .output()
        .map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => {
                AppError::new("git_missing", "Program git tidak ditemukan.")
            }
            _ => e.into(),
        })?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    } else {
        Err(AppError::new("git", String::from_utf8_lossy(&out.stderr).trim().to_string()))
    }
}

/// Folder teratas repo, jadi memilih subfolder tetap menunjuk ke repo yang sama.
pub fn toplevel(path: &Path) -> Result<PathBuf> {
    let top = git(Some(path), &["rev-parse", "--show-toplevel"]).map_err(|e| match e.code {
        "git" => AppError::new("not_git_repo", format!("Folder ini bukan repo git: {}", path.display())),
        _ => e,
    })?;
    Ok(std::fs::canonicalize(top)?)
}

/// Identitas remote repo kode: `origin`, atau remote pertama kalau `origin` tidak ada.
pub fn code_remote(repo: &Path) -> Result<Option<String>> {
    let remotes = git(Some(repo), &["remote"])?;
    let Some(name) = remotes.lines().find(|r| *r == "origin").or_else(|| remotes.lines().next())
    else {
        return Ok(None);
    };
    let url = git(Some(repo), &["remote", "get-url", "--", name])?;
    Ok(normalize_remote(&url))
}

pub fn init(dir: &Path) -> Result<()> {
    git(Some(dir), &["init", "--quiet", "--initial-branch=main"]).map(drop)
}

/// Clone, lalu simpan remote tanpa kredensial yang mungkin menempel di URL.
pub fn clone(url: &str, dest: &Path) -> Result<()> {
    let clean = strip_credentials(url);
    let dest_arg = dest
        .to_str()
        .ok_or_else(|| AppError::new("path", "Path penyimpanan bukan UTF-8 yang valid"))?;
    git(None, &["clone", "--quiet", "--", url, dest_arg]).map_err(|e| match e.code {
        "git" => AppError::new(
            "clone_failed",
            format!("Gagal meng-clone repo context: {}", e.message.replace(url, &clean)),
        ),
        _ => e,
    })?;
    if clean != url {
        git(Some(dest), &["remote", "set-url", "origin", &clean])?;
    }
    Ok(())
}

/// Menghapus `user:token@` dari URL http(s). User pada SSH bukan rahasia, jadi dibiarkan.
pub fn strip_credentials(url: &str) -> String {
    if let Some((scheme, rest)) = url.split_once("://")
        && matches!(scheme.to_ascii_lowercase().as_str(), "http" | "https")
    {
        let end = rest.find('/').unwrap_or(rest.len());
        if let Some(at) = rest[..end].rfind('@') {
            return format!("{scheme}://{}", &rest[at + 1..]);
        }
    }
    url.to_string()
}

/// Menyamakan bentuk HTTPS dan SSH menjadi `host/user/repo`.
/// Remote berupa path lokal menghasilkan `None`, karena hanya berlaku di satu perangkat.
pub fn normalize_remote(url: &str) -> Option<String> {
    let url = url.trim();
    let (host, path) = if let Some((scheme, rest)) = url.split_once("://") {
        if scheme.eq_ignore_ascii_case("file") {
            return None;
        }
        let (authority, path) = rest.split_once('/')?;
        let host = authority.rsplit('@').next()?;
        (host.split(':').next()?, path)
    } else {
        // Bentuk scp: git@host:user/repo.git
        let (left, path) = url.split_once(':')?;
        // Satu huruf sebelum titik dua adalah drive Windows.
        if left.contains(['/', '\\']) || left.len() < 2 {
            return None;
        }
        (left.rsplit('@').next()?, path)
    };
    let path = path.trim_matches('/');
    let path = path.strip_suffix(".git").unwrap_or(path);
    if host.is_empty() || path.is_empty() {
        return None;
    }
    Some(format!("{}/{path}", host.to_ascii_lowercase()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remote_forms_share_one_identity() {
        for url in [
            "https://github.com/user/repo.git",
            "https://user:token@GitHub.com/user/repo/",
            "git@github.com:user/repo.git",
            "ssh://git@github.com:22/user/repo.git",
        ] {
            assert_eq!(normalize_remote(url).as_deref(), Some("github.com/user/repo"), "{url}");
        }
        for url in ["/srv/repo.git", "../repo", "file:///srv/repo", r"C:\repo"] {
            assert_eq!(normalize_remote(url), None, "{url}");
        }
    }

    #[test]
    fn credentials_are_removed_from_http_only() {
        assert_eq!(strip_credentials("https://u:t@host/a/b"), "https://host/a/b");
        assert_eq!(strip_credentials("https://host/a@b"), "https://host/a@b");
        assert_eq!(strip_credentials("git@host:a/b"), "git@host:a/b");
    }
}
