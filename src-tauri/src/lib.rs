mod deps;
mod error;
mod fsutil;
mod git;
mod store;

use std::{path::PathBuf, sync::Mutex};

use tauri::{Manager, State};

use error::Result;
use store::{NewProject, Project, Store, StoreInfo};

/// Mutex memastikan hanya satu perintah yang mengubah penyimpanan pada satu waktu.
type AppStore = Mutex<Store>;

fn with<T>(state: &AppStore, f: impl FnOnce(&Store) -> Result<T>) -> Result<T> {
    f(&state.lock().unwrap_or_else(|e| e.into_inner()))
}

// `async` memindahkan perintah dari thread utama, supaya antarmuka tetap responsif.

#[tauri::command(async)]
fn init_store(store: State<AppStore>) -> Result<StoreInfo> {
    with(&store, Store::init)
}

#[tauri::command(async)]
fn relocate_store(store: State<AppStore>, parent: PathBuf) -> Result<StoreInfo> {
    with(&store, |s| s.relocate(&parent))
}

#[tauri::command(async)]
fn list_projects(store: State<AppStore>) -> Result<Vec<Project>> {
    with(&store, Store::list)
}

#[tauri::command(async)]
fn add_project(store: State<AppStore>, input: NewProject) -> Result<Project> {
    with(&store, |s| s.add(input))
}

#[tauri::command(async)]
fn check_dependencies() -> Vec<deps::Dependency> {
    deps::check()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            app.manage(Mutex::new(Store::new(data_dir)));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            init_store,
            relocate_store,
            list_projects,
            add_project,
            check_dependencies
        ])
        .run(tauri::generate_context!())
        .expect("gagal menjalankan aplikasi");
}
