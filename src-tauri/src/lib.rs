mod download;
mod gpu;
mod log;
mod models;

use serde::Serialize;
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex};
use tauri::{AppHandle, Manager};

static DOWNLOADS: LazyLock<download::Downloads> = LazyLock::new(download::Downloads::default);
static GPU_REPORT: Mutex<Option<gpu::GpuReport>> = Mutex::new(None);

/// Where RedVoice keeps its things: `%LOCALAPPDATA%\RedVoice` on Windows.
fn data_dir(app: &AppHandle) -> PathBuf {
    app.path()
        .local_data_dir()
        .map(|d| d.join("RedVoice"))
        .unwrap_or_else(|_| PathBuf::from("RedVoice"))
}

fn models_dir(app: &AppHandle) -> PathBuf {
    data_dir(app).join("models")
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AppInfo {
    version: String,
    data_dir: String,
    models_dir: String,
    log_file: String,
}

#[tauri::command]
fn app_info(app: AppHandle) -> AppInfo {
    AppInfo {
        version: env!("CARGO_PKG_VERSION").to_string(),
        data_dir: data_dir(&app).display().to_string(),
        models_dir: models_dir(&app).display().to_string(),
        log_file: log::path().map(|p| p.display().to_string()).unwrap_or_default(),
    }
}

/// Runs the graphics card check once, then returns the saved answer.
/// `again` forces a new check (the "Check again" button).
#[tauri::command]
async fn gpu_check(again: bool) -> gpu::GpuReport {
    if !again {
        if let Some(r) = GPU_REPORT.lock().ok().and_then(|g| g.clone()) {
            return r;
        }
    }
    let report = tauri::async_runtime::spawn_blocking(gpu::check)
        .await
        .unwrap_or_else(|_| gpu::GpuReport {
            mode: "cpu".into(),
            chosen: None,
            devices: vec![],
            reason: Some("noVulkan".into()),
            detail: Some("check thread failed".into()),
            cpu_name: "Processor".into(),
        });
    log::info(format!(
        "GPU check: mode={} chosen={:?} devices={:?} detail={:?}",
        report.mode,
        report.chosen.as_ref().map(|c| &c.name),
        report.devices.iter().map(|d| format!("{} ({}, {} MB)", d.name, d.kind, d.vram_mb)).collect::<Vec<_>>(),
        report.detail
    ));
    if let Ok(mut g) = GPU_REPORT.lock() {
        *g = Some(report.clone());
    }
    report
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ModelStatus {
    #[serde(flatten)]
    model: models::Model,
    total_size: u64,
    installed: bool,
    /// Bytes already on disk (finished files plus partial downloads).
    on_disk: u64,
    downloading: bool,
}

#[tauri::command]
fn model_list(app: AppHandle) -> Vec<ModelStatus> {
    let root = models_dir(&app);
    let active = DOWNLOADS.active();
    models::catalog()
        .into_iter()
        .map(|m| {
            let dir = m.dir(&root);
            let installed = m.files.iter().all(|f| models::file_installed(&dir, f));
            let on_disk = m
                .files
                .iter()
                .map(|f| {
                    if models::file_installed(&dir, f) {
                        f.size
                    } else {
                        std::fs::metadata(models::part_path(&dir, f)).map(|x| x.len()).unwrap_or(0)
                    }
                })
                .sum();
            ModelStatus {
                total_size: m.total_size(),
                installed,
                on_disk,
                downloading: active.as_deref() == Some(m.id),
                model: m,
            }
        })
        .collect()
}

/// Called only after the owner clicked "Download" on the consent screen.
#[tauri::command]
fn model_download(app: AppHandle, id: String) -> Result<(), String> {
    let model = models::find(&id).ok_or("unknownModel")?;
    let root = models_dir(&app);
    DOWNLOADS.start(app, model, root)
}

#[tauri::command]
fn model_cancel(app: AppHandle) {
    DOWNLOADS.cancel(&app);
}

#[tauri::command]
fn model_delete(app: AppHandle, id: String) -> Result<(), String> {
    if DOWNLOADS.active().as_deref() == Some(id.as_str()) {
        return Err("busy".into());
    }
    let model = models::find(&id).ok_or("unknownModel")?;
    let dir = model.dir(&models_dir(&app));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).map_err(|e| {
            log::error(format!("Delete {} failed: {e}", dir.display()));
            "disk".to_string()
        })?;
    }
    log::info(format!("Model deleted: {id}"));
    Ok(())
}

/// Opens a folder in Explorer. Only RedVoice's own folders can be opened.
#[tauri::command]
fn open_folder(app: AppHandle, which: String) -> Result<(), String> {
    let path = match which.as_str() {
        "data" => data_dir(&app),
        "models" => models_dir(&app),
        "logs" => data_dir(&app).join("logs"),
        _ => return Err("unknownFolder".into()),
    };
    let _ = std::fs::create_dir_all(&path);
    open_with_system(path.as_os_str())
}

/// Opens a web page in the normal browser. Only the links RedVoice itself shows.
#[tauri::command]
fn open_link(url: String) -> Result<(), String> {
    let allowed = models::catalog()
        .iter()
        .any(|m| m.source_url == url || m.licence_url == url);
    if !allowed {
        return Err("linkNotAllowed".into());
    }
    open_with_system(std::ffi::OsStr::new(&url))
}

fn open_with_system(target: &std::ffi::OsStr) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    let result = std::process::Command::new("explorer").arg(target).spawn();
    #[cfg(target_os = "macos")]
    let result = std::process::Command::new("open").arg(target).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let result = std::process::Command::new("xdg-open").arg(target).spawn();
    result.map(|_| ()).map_err(|e| {
        log::error(format!("Open {:?} failed: {e}", target));
        "openFailed".to_string()
    })
}

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let handle = app.handle();
            log::init(&data_dir(handle).join("logs"));
            log::info(format!("RedVoice {} started", env!("CARGO_PKG_VERSION")));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            app_info,
            gpu_check,
            model_list,
            model_download,
            model_cancel,
            model_delete,
            open_folder,
            open_link
        ])
        .run(tauri::generate_context!())
        .expect("error while running RedVoice");
}
