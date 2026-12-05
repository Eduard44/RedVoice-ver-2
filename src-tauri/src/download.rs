//! Downloads a model after the owner said yes. Resumes after a break,
//! can be cancelled, and checks every file's SHA-256 before using it.
//! This is the only place in RedVoice that goes online.

use crate::log;
use crate::models::{self, Model, ModelFile};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

/// Spare room left on the disk after a download, so Windows doesn't run dry.
const SPARE_BYTES: u64 = 500 * 1024 * 1024;

#[derive(Default)]
pub struct Downloads {
    active: Mutex<Option<String>>,
    cancel: AtomicBool,
    /// Bumped for every new download, so an old stalled thread can't send updates.
    generation: AtomicU64,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub id: String,
    /// "downloading" or "verifying"
    pub stage: String,
    pub file: String,
    pub done: u64,
    pub total: u64,
    pub bytes_per_sec: u64,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Finished {
    pub id: String,
    pub ok: bool,
    /// Key into the UI strings: cancelled, network, noSpace, checksum, disk.
    pub error: Option<String>,
    pub detail: Option<String>,
}

struct Fail {
    code: &'static str,
    detail: String,
}

impl Fail {
    fn new(code: &'static str, detail: impl Into<String>) -> Self {
        Fail { code, detail: detail.into() }
    }
}

impl Downloads {
    pub fn active(&self) -> Option<String> {
        self.active.lock().ok().and_then(|a| a.clone())
    }

    /// Starts a download in the background. Returns an error key if one is already running.
    pub fn start(&'static self, app: AppHandle, model: Model, models_root: std::path::PathBuf) -> Result<(), String> {
        {
            let mut active = self.active.lock().map_err(|_| "busy".to_string())?;
            if active.is_some() {
                return Err("busy".into());
            }
            *active = Some(model.id.to_string());
        }
        self.cancel.store(false, Ordering::SeqCst);
        let gen = self.generation.fetch_add(1, Ordering::SeqCst) + 1;
        std::thread::spawn(move || {
            log::info(format!("Download started: {}", model.id));
            let emit = |p: Progress| {
                let _ = app.emit("download-progress", p);
            };
            let result = run(self, &emit, &model, &models_root, gen);
            let current = self.generation.load(Ordering::SeqCst) == gen;
            let finished = match result {
                Ok(()) => {
                    log::info(format!("Download finished: {}", model.id));
                    Finished { id: model.id.into(), ok: true, error: None, detail: None }
                }
                Err(f) => {
                    log::error(format!("Download {} failed ({}): {}", model.id, f.code, f.detail));
                    Finished { id: model.id.into(), ok: false, error: Some(f.code.into()), detail: Some(f.detail) }
                }
            };
            if current {
                if let Ok(mut a) = self.active.lock() {
                    *a = None;
                }
                let _ = app.emit("download-finished", finished);
            }
        });
        Ok(())
    }

    /// Asks the running download to stop. The UI is freed at once, even if the
    /// network is stuck; a stalled thread is ignored when it finally returns.
    pub fn cancel(&self, app: &AppHandle) {
        self.cancel.store(true, Ordering::SeqCst);
        let id = self.active.lock().ok().and_then(|mut a| a.take());
        self.generation.fetch_add(1, Ordering::SeqCst);
        if let Some(id) = id {
            log::info(format!("Download cancelled: {id}"));
            let _ = app.emit(
                "download-finished",
                Finished { id, ok: false, error: Some("cancelled".into()), detail: None },
            );
        }
    }
}

fn run(state: &Downloads, emit: &dyn Fn(Progress), model: &Model, root: &Path, gen: u64) -> Result<(), Fail> {
    let dir = model.dir(root);
    fs::create_dir_all(&dir).map_err(|e| Fail::new("disk", format!("create {}: {e}", dir.display())))?;

    // How much is still missing, counting partial files already on disk.
    let have: u64 = model
        .files
        .iter()
        .map(|f| {
            if models::file_installed(&dir, f) {
                f.size
            } else {
                fs::metadata(models::part_path(&dir, f)).map(|m| m.len().min(f.size)).unwrap_or(0)
            }
        })
        .sum();
    let total = model.total_size();
    let needed = total.saturating_sub(have);
    if let Ok(free) = fs2::available_space(&dir) {
        if free < needed + SPARE_BYTES {
            return Err(Fail::new("noSpace", format!("need {needed} bytes, free {free}")));
        }
    }

    let client = reqwest::blocking::Client::builder()
        .connect_timeout(Duration::from_secs(20))
        .timeout(None)
        .user_agent(concat!("RedVoice/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|e| Fail::new("network", e.to_string()))?;

    let mut reporter = Reporter::new(state, emit, model.id, total, gen);
    let mut before = 0u64;
    for file in &model.files {
        if models::file_installed(&dir, file) {
            before += file.size;
            continue;
        }
        fetch_file(state, &client, model, file, &dir, before, &mut reporter)?;
        verify_file(state, file, &dir, before, &mut reporter)?;
        before += file.size;
    }
    Ok(())
}

fn fetch_file(
    state: &Downloads,
    client: &reqwest::blocking::Client,
    model: &Model,
    file: &ModelFile,
    dir: &Path,
    before: u64,
    rep: &mut Reporter,
) -> Result<(), Fail> {
    let part = models::part_path(dir, file);
    let mut start = fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
    if start > file.size {
        let _ = fs::remove_file(&part);
        start = 0;
    }
    if start == file.size {
        return Ok(());
    }

    let url = model.file_url(file);
    let mut req = client.get(&url);
    if start > 0 {
        req = req.header("Range", format!("bytes={start}-"));
    }
    let mut resp = req.send().map_err(|e| Fail::new("network", e.to_string()))?;
    let status = resp.status().as_u16();
    let mut out = match status {
        206 => OpenOptions::new().append(true).open(&part),
        200 => {
            start = 0;
            File::create(&part)
        }
        _ => return Err(Fail::new("network", format!("HTTP {status} for {}", file.name))),
    }
    .map_err(|e| Fail::new("disk", e.to_string()))?;

    let mut buf = vec![0u8; 1024 * 1024];
    let mut done = start;
    loop {
        if state.cancel.load(Ordering::SeqCst) {
            return Err(Fail::new("cancelled", ""));
        }
        let n = resp.read(&mut buf).map_err(|e| Fail::new("network", e.to_string()))?;
        if n == 0 {
            break;
        }
        out.write_all(&buf[..n]).map_err(|e| Fail::new("disk", e.to_string()))?;
        done += n as u64;
        rep.report("downloading", file.name, before + done, false);
    }
    out.flush().map_err(|e| Fail::new("disk", e.to_string()))?;
    if done != file.size {
        return Err(Fail::new("network", format!("{}: got {done} of {} bytes", file.name, file.size)));
    }
    Ok(())
}

fn verify_file(state: &Downloads, file: &ModelFile, dir: &Path, before: u64, rep: &mut Reporter) -> Result<(), Fail> {
    let part = models::part_path(dir, file);
    let mut f = File::open(&part).map_err(|e| Fail::new("disk", e.to_string()))?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 4 * 1024 * 1024];
    let mut read = 0u64;
    loop {
        if state.cancel.load(Ordering::SeqCst) {
            return Err(Fail::new("cancelled", ""));
        }
        let n = f.read(&mut buf).map_err(|e| Fail::new("disk", e.to_string()))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        read += n as u64;
        rep.report("verifying", file.name, before + read, false);
    }
    drop(f);
    let got = hex::encode(hasher.finalize());
    if got != file.sha256 {
        let _ = fs::remove_file(&part);
        return Err(Fail::new("checksum", format!("{}: expected {}, got {got}", file.name, file.sha256)));
    }
    let final_path = dir.join(file.name);
    fs::rename(&part, &final_path).map_err(|e| Fail::new("disk", e.to_string()))?;
    fs::write(models::marker_path(dir, file), file.sha256).map_err(|e| Fail::new("disk", e.to_string()))?;
    rep.report("verifying", file.name, before + file.size, true);
    Ok(())
}

/// Sends progress to the window at most four times a second.
struct Reporter<'a> {
    state: &'a Downloads,
    emit: &'a dyn Fn(Progress),
    id: &'a str,
    total: u64,
    gen: u64,
    last: Instant,
    window_start: Instant,
    window_bytes: u64,
    speed: u64,
}

impl<'a> Reporter<'a> {
    fn new(state: &'a Downloads, emit: &'a dyn Fn(Progress), id: &'a str, total: u64, gen: u64) -> Self {
        let now = Instant::now();
        Reporter { state, emit, id, total, gen, last: now, window_start: now, window_bytes: 0, speed: 0 }
    }

    fn report(&mut self, stage: &str, file: &str, done: u64, force: bool) {
        let now = Instant::now();
        if !force && now.duration_since(self.last) < Duration::from_millis(250) {
            return;
        }
        self.last = now;
        if self.window_bytes == 0 {
            // First update (maybe after a resume): start measuring speed from here.
            self.window_bytes = done;
            self.window_start = now;
        }
        let elapsed = now.duration_since(self.window_start).as_secs_f64();
        if stage == "downloading" && elapsed >= 1.0 {
            self.speed = (done.saturating_sub(self.window_bytes) as f64 / elapsed) as u64;
            self.window_start = now;
            self.window_bytes = done;
        }
        if self.state.generation.load(Ordering::SeqCst) != self.gen {
            return;
        }
        (self.emit)(Progress {
                id: self.id.into(),
                stage: stage.into(),
                file: file.into(),
                done,
                total: self.total,
                bytes_per_sec: if stage == "downloading" { self.speed } else { 0 },
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Model, ModelFile};

    fn small_model() -> Model {
        let mut m = crate::models::find("omnivoice-q8").unwrap();
        m.id = "test-small";
        m.files = vec![ModelFile {
            name: "README.md",
            size: 3377,
            sha256: "",
        }];
        m
    }

    /// Real network test: downloads the tokenizer (289 MB), stops half-way,
    /// resumes, and checks the SHA-256. Run with `cargo test -- --ignored`.
    #[test]
    #[ignore]
    fn download_cancel_resume_verify() {
        let full = crate::models::find("omnivoice-q8").unwrap();
        let mut m = full.clone();
        m.id = "test-tokenizer";
        m.files = vec![full.files[1].clone()];
        let root = std::env::temp_dir().join("redvoice-dl-test");
        let _ = fs::remove_dir_all(&root);
        let state: &'static Downloads = Box::leak(Box::default());

        // First run: cancel once 50 MB have arrived.
        let emit = |p: Progress| {
            if p.done > 50_000_000 {
                state.cancel.store(true, Ordering::SeqCst);
            }
        };
        let r = run(state, &emit, &m, &root, 0);
        assert_eq!(r.err().map(|f| f.code), Some("cancelled"));
        let part = models::part_path(&m.dir(&root), &m.files[0]);
        let partial = fs::metadata(&part).unwrap().len();
        assert!(partial > 50_000_000 && partial < m.files[0].size);

        // Second run resumes from the partial file and verifies the checksum.
        state.cancel.store(false, Ordering::SeqCst);
        let first = std::cell::Cell::new(None);
        let emit = |p: Progress| {
            if first.get().is_none() {
                first.set(Some(p.done));
            }
        };
        run(state, &emit, &m, &root, 0).unwrap_or_else(|f| panic!("{}: {}", f.code, f.detail));
        assert!(first.get().unwrap() >= partial, "did not resume");
        assert!(models::file_installed(&m.dir(&root), &m.files[0]));
        let _ = fs::remove_dir_all(&root);
    }

    /// A wrong checksum must delete the file and report "checksum".
    #[test]
    #[ignore]
    fn bad_checksum_is_rejected() {
        let mut m = small_model();
        m.files[0].sha256 = "0000000000000000000000000000000000000000000000000000000000000000";
        let root = std::env::temp_dir().join("redvoice-dl-test-bad");
        let _ = fs::remove_dir_all(&root);
        let state: &'static Downloads = Box::leak(Box::default());
        let r = run(state, &|_| {}, &m, &root, 0);
        assert_eq!(r.err().map(|f| f.code), Some("checksum"));
        assert!(!models::part_path(&m.dir(&root), &m.files[0]).exists());
        let _ = fs::remove_dir_all(&root);
    }
}
