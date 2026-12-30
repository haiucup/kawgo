//! Penyimpanan context (F1) dan daftar project (F2).

use std::{
    fs,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

use crate::{
    error::{AppError, Result},
    fsutil, git,
};

pub const GRAPHIFY_VERSION: &str = "0.9.66";
const CONTEXT_FILE: &str = "context.json";

/// Data lokal perangkat ini. Tidak ikut tersinkron.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LocalData {
    version: u32,
    /// `None` berarti lokasi bawaan.
    store_dir: Option<PathBuf>,
    projects: Vec<LocalProject>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LocalProject {
    id: String,
    code_path: PathBuf,
}

/// Isi `context.json` di setiap repo context.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContextMeta {
    pub version: u32,
    pub id: String,
    pub name: String,
    pub code_remote: Option<String>,
    pub graphify_version: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StoreInfo {
    pub path: PathBuf,
    pub is_default: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub id: String,
    pub name: String,
    pub code_remote: Option<String>,
    pub code_path: PathBuf,
    pub context_path: PathBuf,
    /// Masalah yang membuat project belum bisa dipakai, misalnya folder dipindahkan.
    pub problem: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewProject {
    pub code_path: PathBuf,
    pub name: Option<String>,
    /// Kalau diisi, repo context di-clone dari sini.
    pub context_url: Option<String>,
}

pub struct Store {
    data_dir: PathBuf,
}

impl Store {
    pub fn new(data_dir: PathBuf) -> Self {
        Self { data_dir }
    }

    pub fn init(&self) -> Result<StoreInfo> {
        let data = self.load()?;
        let path = self.dir(&data);
        // Lokasi pilihan pengguna bisa berupa drive yang sedang tidak terpasang.
        if data.store_dir.is_some() && !path.is_dir() {
            return Err(AppError::new(
                "store_missing",
                format!("Folder penyimpanan tidak ditemukan: {}", path.display()),
            ));
        }
        fs::create_dir_all(&path)?;
        Ok(StoreInfo { path, is_default: data.store_dir.is_none() })
    }

    /// Memindahkan penyimpanan ke `<parent>/contexts`. Isi lama disalin dan tidak dihapus.
    pub fn relocate(&self, parent: &Path) -> Result<StoreInfo> {
        let mut data = self.load()?;
        let old = fs::canonicalize(self.init()?.path)?;
        let parent = fs::canonicalize(parent)?;
        let new = if parent.file_name().is_some_and(|n| n == "contexts") {
            parent
        } else {
            parent.join("contexts")
        };
        if new == old {
            return self.init();
        }
        if new.starts_with(&old) || old.starts_with(&new) {
            return Err(AppError::new(
                "store_nested",
                "Lokasi baru tidak boleh berada di dalam penyimpanan lama, atau sebaliknya.",
            ));
        }
        for p in &data.projects {
            check_separate(&p.code_path, &new)?;
        }

        // Semua benturan diperiksa dulu, supaya tidak ada salinan setengah jalan.
        let entries = fs::read_dir(&old)?.collect::<std::io::Result<Vec<_>>>()?;
        for e in &entries {
            if fs::symlink_metadata(new.join(e.file_name())).is_ok() {
                return Err(AppError::new(
                    "store_conflict",
                    format!(
                        "Lokasi baru sudah berisi \"{}\". Pilih folder lain.",
                        e.file_name().to_string_lossy()
                    ),
                ));
            }
        }
        fs::create_dir_all(&new)?;
        let staging = tempfile::Builder::new().prefix(".tmp-").tempdir_in(&new)?;
        fsutil::copy_dir(&old, staging.path())?;
        for e in &entries {
            fs::rename(staging.path().join(e.file_name()), new.join(e.file_name()))?;
        }

        data.store_dir = Some(new);
        self.save(&data)?;
        self.init()
    }

    pub fn list(&self) -> Result<Vec<Project>> {
        let data = self.load()?;
        let dir = self.dir(&data);
        Ok(data.projects.iter().map(|p| describe(&dir, p)).collect())
    }

    pub fn add(&self, input: NewProject) -> Result<Project> {
        let mut data = self.load()?;
        let dir = fs::canonicalize(self.init()?.path)?;
        let code_path = git::toplevel(&input.code_path)?;
        let code_remote = git::code_remote(&code_path)?;
        check_separate(&code_path, &dir)?;
        check_not_registered(&data, &dir, &code_path, code_remote.as_deref())?;

        let url = input.context_url.as_deref().map(str::trim).filter(|u| !u.is_empty());
        let id = match url {
            Some(url) => clone_context(&data, &dir, url, code_remote.as_deref())?,
            // Context milik repo ini bisa sudah ada di penyimpanan, tapi belum terdaftar.
            None => match find_unregistered(&data, &dir, code_remote.as_deref())? {
                Some(id) => id,
                None => create_context(&dir, &code_path, input.name.as_deref(), code_remote)?,
            },
        };

        let project = LocalProject { id, code_path };
        data.projects.push(project.clone());
        self.save(&data)?;
        Ok(describe(&dir, &project))
    }

    fn dir(&self, data: &LocalData) -> PathBuf {
        data.store_dir.clone().unwrap_or_else(|| self.data_dir.join("contexts"))
    }

    fn local_file(&self) -> PathBuf {
        self.data_dir.join("local.json")
    }

    fn load(&self) -> Result<LocalData> {
        match fs::read(self.local_file()) {
            Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                Ok(LocalData { version: 1, ..Default::default() })
            }
            Err(e) => Err(e.into()),
        }
    }

    fn save(&self, data: &LocalData) -> Result<()> {
        fsutil::write_json(&self.local_file(), data)
    }
}

fn describe(dir: &Path, p: &LocalProject) -> Project {
    let context_path = dir.join(&p.id);
    let meta = read_meta(&context_path);
    let problem = if let Err(e) = &meta {
        Some(e.message.clone())
    } else if !p.code_path.is_dir() {
        Some(format!("Repo kode tidak ditemukan: {}", p.code_path.display()))
    } else {
        None
    };
    let meta = meta.ok();
    Project {
        id: p.id.clone(),
        name: meta.as_ref().map_or_else(|| p.id.clone(), |m| m.name.clone()),
        code_remote: meta.and_then(|m| m.code_remote),
        code_path: p.code_path.clone(),
        context_path,
        problem,
    }
}

fn read_meta(context: &Path) -> Result<ContextMeta> {
    let bytes = fs::read(context.join(CONTEXT_FILE)).map_err(|_| {
        AppError::new("context_missing", format!("{CONTEXT_FILE} tidak ditemukan di {}", context.display()))
    })?;
    let meta: ContextMeta = serde_json::from_slice(&bytes)?;
    if meta.version != 1 {
        return Err(AppError::new(
            "context_version",
            format!("{CONTEXT_FILE} versi {} belum didukung Aplikasi ini.", meta.version),
        ));
    }
    Ok(meta)
}

fn same_remote(a: Option<&str>, b: Option<&str>) -> bool {
    matches!((a, b), (Some(a), Some(b)) if a.eq_ignore_ascii_case(b))
}

fn check_separate(code: &Path, store: &Path) -> Result<()> {
    if code.starts_with(store) || store.starts_with(code) {
        return Err(AppError::new(
            "store_overlap",
            format!("Repo kode dan penyimpanan context harus terpisah: {}", code.display()),
        ));
    }
    Ok(())
}

fn check_not_registered(
    data: &LocalData,
    dir: &Path,
    code_path: &Path,
    remote: Option<&str>,
) -> Result<()> {
    for p in &data.projects {
        let existing = describe(dir, p);
        if p.code_path == code_path || same_remote(existing.code_remote.as_deref(), remote) {
            return Err(AppError::new(
                "already_registered",
                format!("Repo ini sudah terdaftar sebagai \"{}\".", existing.name),
            ));
        }
    }
    Ok(())
}

fn find_unregistered(data: &LocalData, dir: &Path, remote: Option<&str>) -> Result<Option<String>> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let Ok(folder) = entry.file_name().into_string() else { continue };
        if data.projects.iter().any(|p| p.id == folder) {
            continue;
        }
        if let Ok(meta) = read_meta(&entry.path())
            && meta.id == folder
            && same_remote(meta.code_remote.as_deref(), remote)
        {
            return Ok(Some(folder));
        }
    }
    Ok(None)
}

fn create_context(
    dir: &Path,
    code_path: &Path,
    name: Option<&str>,
    code_remote: Option<String>,
) -> Result<String> {
    let folder = code_path.file_name().map(|n| n.to_string_lossy().into_owned());
    let name = name
        .map(str::trim)
        .filter(|n| !n.is_empty())
        .map(str::to_string)
        .or(folder)
        .unwrap_or_else(|| "project".into());
    let base = slug(&name);
    let id = (1..)
        .map(|n| if n == 1 { base.clone() } else { format!("{base}-{n}") })
        .find(|id| !dir.join(id).exists())
        .expect("urutan angka tidak terbatas");

    // Disiapkan di folder sementara, jadi kegagalan tidak meninggalkan context rusak.
    let staging = tempfile::Builder::new().prefix(".tmp-").tempdir_in(dir)?;
    let repo = staging.path().join(&id);
    fs::create_dir(&repo)?;
    git::init(&repo)?;
    let meta = ContextMeta {
        version: 1,
        id: id.clone(),
        name,
        code_remote,
        graphify_version: GRAPHIFY_VERSION.into(),
    };
    fsutil::write_json(&repo.join(CONTEXT_FILE), &meta)?;
    fs::rename(&repo, dir.join(&id))?;
    Ok(id)
}

fn clone_context(
    data: &LocalData,
    dir: &Path,
    url: &str,
    code_remote: Option<&str>,
) -> Result<String> {
    let staging = tempfile::Builder::new().prefix(".tmp-").tempdir_in(dir)?;
    let repo = staging.path().join("repo");
    git::clone(url, &repo)?;
    let meta = read_meta(&repo)?;
    // `id` menjadi nama folder dan berasal dari luar, jadi tidak boleh memuat path.
    if meta.id != slug(&meta.id) {
        return Err(AppError::new("context_invalid", format!("ID context tidak valid: {:?}", meta.id)));
    }
    if let (Some(expected), Some(actual)) = (meta.code_remote.as_deref(), code_remote)
        && !same_remote(Some(expected), Some(actual))
    {
        return Err(AppError::new(
            "remote_mismatch",
            format!("Context ini milik {expected}, sedangkan repo kode memakai {actual}."),
        ));
    }
    let target = dir.join(&meta.id);
    if target.exists() || data.projects.iter().any(|p| p.id == meta.id) {
        return Err(AppError::new(
            "context_exists",
            format!("Penyimpanan sudah berisi context \"{}\".", meta.id),
        ));
    }
    fs::rename(&repo, target)?;
    Ok(meta.id)
}

/// Huruf kecil ASCII, angka, dan tanda hubung. Aman sebagai nama folder di semua OS.
fn slug(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    let out = out.trim_end_matches('-');
    // Nama yang dipesan Windows.
    let reserved = matches!(out, "con" | "prn" | "aux" | "nul")
        || (out.len() == 4
            && (out.starts_with("com") || out.starts_with("lpt"))
            && out.ends_with(|c: char| c.is_ascii_digit()));
    if out.is_empty() || reserved { format!("project{out}") } else { out.to_string() }
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use super::*;

    struct Env {
        root: tempfile::TempDir,
        store: Store,
    }

    fn env() -> Env {
        let root = tempfile::tempdir().unwrap();
        let store = Store::new(root.path().join("data"));
        Env { root, store }
    }

    fn sh(dir: &Path, args: &[&str]) {
        let ok = Command::new("git")
            .current_dir(dir)
            .args(["-c", "user.name=t", "-c", "user.email=t@example.com", "-c", "commit.gpgsign=false"])
            .args(args)
            .status()
            .unwrap()
            .success();
        assert!(ok, "git {args:?}");
    }

    impl Env {
        fn repo(&self, name: &str, remote: Option<&str>) -> PathBuf {
            let dir = self.root.path().join(name);
            fs::create_dir_all(dir.join("src")).unwrap();
            sh(&dir, &["init", "-q"]);
            if let Some(url) = remote {
                sh(&dir, &["remote", "add", "origin", url]);
            }
            dir
        }

        fn add(&self, code: &Path, url: Option<&Path>) -> Result<Project> {
            self.store.add(NewProject {
                code_path: code.into(),
                name: None,
                context_url: url.map(|u| u.to_str().unwrap().into()),
            })
        }

        /// Repo context yang siap di-clone.
        fn remote_context(&self, id: &str, code_remote: &str) -> PathBuf {
            let dir = self.repo("remote-context", None);
            let meta = ContextMeta {
                version: 1,
                id: id.into(),
                name: "Dari Remote".into(),
                code_remote: Some(code_remote.into()),
                graphify_version: GRAPHIFY_VERSION.into(),
            };
            fsutil::write_json(&dir.join(CONTEXT_FILE), &meta).unwrap();
            sh(&dir, &["add", "."]);
            sh(&dir, &["commit", "-qm", "init"]);
            dir
        }

        fn store_entries(&self) -> usize {
            fs::read_dir(self.store.init().unwrap().path).unwrap().count()
        }
    }

    #[test]
    fn new_project_creates_context_repo_and_leaves_code_repo_clean() {
        let e = env();
        let code = e.repo("My App", Some("git@github.com:me/my-app.git"));
        // Memilih subfolder tetap mendaftarkan repo induknya.
        let p = e.add(&code.join("src"), None).unwrap();
        assert_eq!(p.id, "my-app");
        assert_eq!(p.code_path, fs::canonicalize(&code).unwrap());
        assert_eq!(p.code_remote.as_deref(), Some("github.com/me/my-app"));
        assert!(p.context_path.join(".git").is_dir());
        assert!(p.problem.is_none());
        assert_eq!(e.store.list().unwrap().len(), 1);
        assert_eq!(e.store_entries(), 1);
        let status = Command::new("git").current_dir(&code).args(["status", "--porcelain"]).output().unwrap();
        assert!(status.stdout.is_empty());
    }

    #[test]
    fn same_code_repo_is_rejected_by_path_and_by_remote() {
        let e = env();
        let a = e.repo("a", Some("https://github.com/me/app"));
        let b = e.repo("b", Some("git@github.com:me/App.git"));
        e.add(&a, None).unwrap();
        assert_eq!(e.add(&a, None).unwrap_err().code, "already_registered");
        assert_eq!(e.add(&b, None).unwrap_err().code, "already_registered");
    }

    #[test]
    fn repos_without_remote_and_same_name_get_separate_contexts() {
        let e = env();
        let a = e.repo("x/app", None);
        let b = e.repo("y/app", None);
        assert_eq!(e.add(&a, None).unwrap().id, "app");
        assert_eq!(e.add(&b, None).unwrap().id, "app-2");
    }

    #[test]
    fn existing_context_is_cloned_and_paired() {
        let e = env();
        let code = e.repo("app", Some("https://github.com/me/app"));
        let ctx = e.remote_context("team-app", "github.com/me/app");
        let p = e.add(&code, Some(&ctx)).unwrap();
        assert_eq!((p.id.as_str(), p.name.as_str()), ("team-app", "Dari Remote"));
        assert!(p.context_path.join(".git").is_dir());
    }

    #[test]
    fn bad_clones_leave_nothing_behind() {
        let e = env();
        let code = e.repo("app", Some("https://github.com/me/app"));
        let other = e.remote_context("app", "github.com/me/other");
        assert_eq!(e.add(&code, Some(&other)).unwrap_err().code, "remote_mismatch");
        let not_context = e.repo("plain", None);
        assert_eq!(e.add(&code, Some(&not_context)).unwrap_err().code, "context_missing");
        assert_eq!(e.add(&code, Some(Path::new("/tidak/ada"))).unwrap_err().code, "clone_failed");
        assert_eq!(e.store_entries(), 0);
        assert!(e.store.list().unwrap().is_empty());
    }

    #[test]
    fn cloned_id_cannot_escape_the_store() {
        let e = env();
        let code = e.repo("app", Some("https://github.com/me/app"));
        let evil = e.remote_context("../evil", "github.com/me/app");
        assert_eq!(e.add(&code, Some(&evil)).unwrap_err().code, "context_invalid");
        assert!(!e.root.path().join("data/evil").exists());
    }

    #[test]
    fn unregistered_context_in_store_is_paired_again() {
        let e = env();
        let code = e.repo("app", Some("https://github.com/me/app"));
        e.add(&code, None).unwrap();
        fs::remove_file(e.store.local_file()).unwrap();
        assert_eq!(e.add(&code, None).unwrap().id, "app");
        assert_eq!(e.store_entries(), 1);
    }

    #[test]
    fn relocation_copies_contexts_and_keeps_the_old_ones() {
        let e = env();
        let code = e.repo("app", None);
        let old = e.add(&code, None).unwrap().context_path;
        let target = e.root.path().join("baru");
        fs::create_dir(&target).unwrap();
        let info = e.store.relocate(&target).unwrap();
        assert!(!info.is_default);
        assert_eq!(info.path, fs::canonicalize(&target).unwrap().join("contexts"));
        let p = &e.store.list().unwrap()[0];
        assert!(p.context_path.starts_with(&info.path) && p.problem.is_none());
        assert!(p.context_path.join(".git/HEAD").is_file());
        assert!(old.join(CONTEXT_FILE).is_file());
        assert_eq!(e.store_entries(), 1);
    }

    #[test]
    fn relocation_refuses_conflicts_and_code_repos() {
        let e = env();
        let code = e.repo("app", None);
        e.add(&code, None).unwrap();
        assert_eq!(e.store.relocate(&code).unwrap_err().code, "store_overlap");
        let target = e.root.path().join("baru");
        fs::create_dir_all(target.join("contexts/app")).unwrap();
        assert_eq!(e.store.relocate(&target).unwrap_err().code, "store_conflict");
        assert!(e.store.init().unwrap().is_default);
    }

    #[test]
    fn non_git_folder_is_rejected() {
        let e = env();
        let dir = e.root.path().join("biasa");
        fs::create_dir(&dir).unwrap();
        assert_eq!(e.add(&dir, None).unwrap_err().code, "not_git_repo");
    }

    #[test]
    fn slugs_are_safe_folder_names() {
        for (input, want) in
            [("My App!", "my-app"), ("../evil", "evil"), ("日本", "project"), ("CON", "projectcon")]
        {
            assert_eq!(slug(input), want);
            assert_eq!(slug(want), want);
        }
    }
}
