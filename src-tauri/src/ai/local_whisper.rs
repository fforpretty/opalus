//! Optional on-device Whisper (whisper.cpp) via downloaded sidecar + GGML model.
//!
//! Binary and model are fetched on demand into AppData; they are not shipped in the installer.

use std::fs::{self, File};
use std::io::{copy, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use serde::Serialize;
use zip::ZipArchive;

use crate::error::AppError;

use super::transcription::{TranscribeAudioInput, TranscribeAudioResult};

const WHISPER_RELEASE_TAG: &str = "v1.8.2";
const WHISPER_BIN_ZIP_URL: &str = "https://github.com/ggml-org/whisper.cpp/releases/download/v1.8.2/whisper-bin-x64.zip";
const MODEL_ID: &str = "base";
const MODEL_FILE_NAME: &str = "ggml-base.bin";
/// Prefer Hugging Face; fall back to community mirrors when HF is unreachable.
const MODEL_URLS: &[&str] = &[
    "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-base.bin",
    "https://hf-mirror.com/ggerganov/whisper.cpp/resolve/main/ggml-base.bin",
];
/// Multilingual base GGML is ~148 MiB; leave headroom for network variance.
const MODEL_MAX_BYTES: u64 = 220 * 1024 * 1024;
const BIN_ZIP_MAX_BYTES: u64 = 20 * 1024 * 1024;
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(600);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(20);
const MAX_AUDIO_BYTES: usize = 5 * 1024 * 1024;

const REQUIRED_BIN_FILES: &[&str] = &[
    "whisper-cli.exe",
    "whisper-server.exe",
    "whisper.dll",
    "ggml.dll",
    "ggml-base.dll",
    "ggml-cpu.dll",
];

const SERVER_HOST: &str = "127.0.0.1";
const SERVER_PORT: u16 = 18_789;
const SERVER_BOOT_TIMEOUT: Duration = Duration::from_secs(90);
const SERVER_REQUEST_TIMEOUT: Duration = Duration::from_secs(120);

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LocalWhisperStatus {
    pub ready: bool,
    pub binary_ready: bool,
    pub model_ready: bool,
    pub model_id: String,
    pub release_tag: String,
    pub bin_dir: String,
    pub model_path: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LocalWhisperProgress {
    /// `idle` | `binary` | `extract` | `model` | `error`
    pub phase: String,
    pub done_bytes: u64,
    pub total_bytes: u64,
    pub active: bool,
    pub error: Option<String>,
}

impl Default for LocalWhisperProgress {
    fn default() -> Self {
        Self {
            phase: "idle".into(),
            done_bytes: 0,
            total_bytes: 0,
            active: false,
            error: None,
        }
    }
}

/// Shared install/progress gate managed by Tauri.
#[derive(Clone, Default)]
pub struct LocalWhisperInstallState {
    inner: Arc<ProgressInner>,
}

struct ProgressInner {
    phase: Mutex<String>,
    error: Mutex<Option<String>>,
    done: AtomicU64,
    total: AtomicU64,
    active: AtomicBool,
    installing: AtomicBool,
}

impl Default for ProgressInner {
    fn default() -> Self {
        Self {
            phase: Mutex::new("idle".into()),
            error: Mutex::new(None),
            done: AtomicU64::new(0),
            total: AtomicU64::new(0),
            active: AtomicBool::new(false),
            installing: AtomicBool::new(false),
        }
    }
}

impl LocalWhisperInstallState {
    pub fn progress_snapshot(&self) -> LocalWhisperProgress {
        LocalWhisperProgress {
            phase: self
                .inner
                .phase
                .lock()
                .map(|p| p.clone())
                .unwrap_or_else(|_| "idle".into()),
            done_bytes: self.inner.done.load(Ordering::Relaxed),
            total_bytes: self.inner.total.load(Ordering::Relaxed),
            active: self.inner.active.load(Ordering::Relaxed),
            error: self
                .inner
                .error
                .lock()
                .map(|e| e.clone())
                .unwrap_or(None),
        }
    }

    fn try_begin_install(&self) -> Result<(), AppError> {
        if self
            .inner
            .installing
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            return Err(AppError::Validation(
                "local whisper download is already in progress".to_string(),
            ));
        }
        if let Ok(mut error) = self.inner.error.lock() {
            *error = None;
        }
        self.begin_phase("binary", 3_830_000);
        Ok(())
    }

    fn finish_ok(&self) {
        self.inner.active.store(false, Ordering::Relaxed);
        if let Ok(mut phase) = self.inner.phase.lock() {
            *phase = "idle".into();
        }
        if let Ok(mut error) = self.inner.error.lock() {
            *error = None;
        }
        self.inner.installing.store(false, Ordering::SeqCst);
    }

    fn finish_err(&self, message: String) {
        self.inner.active.store(false, Ordering::Relaxed);
        if let Ok(mut phase) = self.inner.phase.lock() {
            *phase = "error".into();
        }
        if let Ok(mut error) = self.inner.error.lock() {
            *error = Some(message);
        }
        self.inner.installing.store(false, Ordering::SeqCst);
    }

    fn begin_phase(&self, phase: &str, total_hint: u64) {
        if let Ok(mut p) = self.inner.phase.lock() {
            *p = phase.to_string();
        }
        self.inner.done.store(0, Ordering::Relaxed);
        self.inner.total.store(total_hint, Ordering::Relaxed);
        self.inner.active.store(true, Ordering::Relaxed);
    }

    fn set_total(&self, total: u64) {
        self.inner.total.store(total, Ordering::Relaxed);
    }

    fn set_done(&self, done: u64) {
        self.inner.done.store(done, Ordering::Relaxed);
    }
}

/// Long-lived whisper-server process so live dictation does not cold-load the model each phrase.
#[derive(Default)]
pub struct LocalWhisperServerState {
    inner: Mutex<ServerInner>,
}

struct ServerInner {
    child: Option<Child>,
    port: u16,
}

impl Default for ServerInner {
    fn default() -> Self {
        Self {
            child: None,
            port: SERVER_PORT,
        }
    }
}

impl LocalWhisperServerState {
    /// Stop a warm server before force reinstall replaces binaries.
    pub fn stop(&self) {
        let Ok(mut guard) = self.inner.lock() else {
            return;
        };
        if let Some(mut child) = guard.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }

    fn ensure_running(&self, root: &Path) -> Result<u16, AppError> {
        let mut should_spawn = false;
        {
            let mut guard = self.inner.lock().map_err(|_| {
                AppError::Internal("local whisper server lock poisoned".to_string())
            })?;
            if let Some(child) = guard.child.as_mut() {
                match child.try_wait() {
                    Ok(None) => {
                        // Process is still ours — wait for listen; never spawn a second server.
                        if tcp_open(SERVER_HOST, guard.port) {
                            return Ok(guard.port);
                        }
                    }
                    Ok(Some(_)) | Err(_) => {
                        guard.child = None;
                        should_spawn = true;
                    }
                }
            } else {
                should_spawn = true;
            }

            if should_spawn {
                let server = bin_dir(root).join("whisper-server.exe");
                if !server.is_file() {
                    return Err(AppError::LocalWhisperNotReady);
                }
                let model = model_path(root);
                let mut command = Command::new(&server);
                command
                    .current_dir(bin_dir(root))
                    .arg("-m")
                    .arg(&model)
                    .arg("--host")
                    .arg(SERVER_HOST)
                    .arg("--port")
                    .arg(SERVER_PORT.to_string())
                    .arg("-l")
                    .arg("auto")
                    .arg("-ng")
                    .arg("-nfa")
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null());
                let child = command.spawn().map_err(|error| {
                    AppError::Io(format!("failed to start whisper-server: {error}"))
                })?;
                guard.child = Some(child);
                guard.port = SERVER_PORT;
            }
        }

        // Wait for listen without holding the mutex (live phrases may queue).
        let started = Instant::now();
        while started.elapsed() < SERVER_BOOT_TIMEOUT {
            if tcp_open(SERVER_HOST, SERVER_PORT) {
                return Ok(SERVER_PORT);
            }
            {
                let mut guard = self.inner.lock().map_err(|_| {
                    AppError::Internal("local whisper server lock poisoned".to_string())
                })?;
                if let Some(child) = guard.child.as_mut() {
                    if let Ok(Some(status)) = child.try_wait() {
                        guard.child = None;
                        return Err(AppError::Internal(format!(
                            "whisper-server exited during startup ({status})"
                        )));
                    }
                } else {
                    return Err(AppError::Internal(
                        "whisper-server process missing during startup".to_string(),
                    ));
                }
            }
            thread::sleep(Duration::from_millis(200));
        }
        Err(AppError::AiTimeout)
    }
}

fn tcp_open(host: &str, port: u16) -> bool {
    use std::net::ToSocketAddrs;
    let Ok(mut addrs) = (host, port).to_socket_addrs() else {
        return false;
    };
    let Some(addr) = addrs.next() else {
        return false;
    };
    TcpStream::connect_timeout(&addr, Duration::from_millis(200)).is_ok()
}

pub fn whisper_root(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join("whisper")
}

fn bin_dir(root: &Path) -> PathBuf {
    root.join("bin")
}

fn model_dir(root: &Path) -> PathBuf {
    root.join("models")
}

fn model_path(root: &Path) -> PathBuf {
    model_dir(root).join(MODEL_FILE_NAME)
}

fn cli_path(root: &Path) -> PathBuf {
    bin_dir(root).join("whisper-cli.exe")
}

fn server_path(root: &Path) -> PathBuf {
    bin_dir(root).join("whisper-server.exe")
}

fn binary_ready(root: &Path) -> bool {
    let bin = bin_dir(root);
    REQUIRED_BIN_FILES
        .iter()
        .all(|name| bin.join(name).is_file())
}

fn model_ready(root: &Path) -> bool {
    let path = model_path(root);
    match fs::metadata(&path) {
        Ok(meta) => meta.is_file() && meta.len() > 1_000_000,
        Err(_) => false,
    }
}

pub fn get_status(app_data_dir: &Path) -> LocalWhisperStatus {
    let root = whisper_root(app_data_dir);
    let binary = binary_ready(&root);
    let model = model_ready(&root);
    LocalWhisperStatus {
        ready: binary && model,
        binary_ready: binary,
        model_ready: model,
        model_id: MODEL_ID.to_string(),
        release_tag: WHISPER_RELEASE_TAG.to_string(),
        bin_dir: bin_dir(&root).to_string_lossy().to_string(),
        model_path: model_path(&root).to_string_lossy().to_string(),
    }
}

/// Start install on a dedicated background thread and return immediately.
///
/// A long-lived sync IPC call was freezing the desktop shell ("未响应") while
/// GitHub/HF downloads stalled; the UI should only poll [`LocalWhisperProgress`].
pub fn start_runtime_install(
    app_data_dir: PathBuf,
    state: LocalWhisperInstallState,
    force: bool,
) -> Result<(), AppError> {
    state.try_begin_install()?;
    let worker = state.clone();
    std::thread::Builder::new()
        .name("virelai-whisper-install".into())
        .spawn(move || {
            let result = install_runtime(&app_data_dir, &worker, force);
            match result {
                Ok(()) => worker.finish_ok(),
                Err(error) => worker.finish_err(error.to_string()),
            }
        })
        .map_err(|error| {
            state.finish_err(error.to_string());
            AppError::Io(format!("failed to start whisper install thread: {error}"))
        })?;
    Ok(())
}

fn install_runtime(
    app_data_dir: &Path,
    state: &LocalWhisperInstallState,
    force: bool,
) -> Result<(), AppError> {
    let root = whisper_root(app_data_dir);
    fs::create_dir_all(bin_dir(&root)).map_err(|error| {
        AppError::Io(format!("failed to create whisper bin dir: {error}"))
    })?;
    fs::create_dir_all(model_dir(&root)).map_err(|error| {
        AppError::Io(format!("failed to create whisper model dir: {error}"))
    })?;

    if force {
        // Repair / upgrade path: replace binaries and model even if they look ready.
        let _ = fs::remove_dir_all(bin_dir(&root));
        let _ = fs::remove_file(model_path(&root));
        let _ = fs::remove_file(model_path(&root).with_extension("bin.partial"));
        fs::create_dir_all(bin_dir(&root)).map_err(|error| {
            AppError::Io(format!("failed to recreate whisper bin dir: {error}"))
        })?;
    }

    if force || !binary_ready(&root) {
        download_and_extract_binaries(&root, state)?;
    }
    if force || !model_ready(&root) {
        download_model(&root, state)?;
    }

    let status = get_status(app_data_dir);
    if !status.ready {
        return Err(AppError::LocalWhisperNotReady);
    }
    Ok(())
}

pub fn transcribe(
    app_data_dir: &Path,
    server: &LocalWhisperServerState,
    input: TranscribeAudioInput,
) -> Result<TranscribeAudioResult, AppError> {
    let root = whisper_root(app_data_dir);
    if !binary_ready(&root) || !model_ready(&root) {
        return Err(AppError::LocalWhisperNotReady);
    }

    let audio_bytes = decode_audio_base64(&input.audio_base64)?;
    let mime = normalize_local_mime(&input.mime_type)?;
    let language = normalize_language(input.language.as_deref())?;

    // Prefer warm whisper-server for live phrase-by-phrase dictation.
    if server_path(&root).is_file() {
        match server.ensure_running(&root) {
            Ok(port) => match transcribe_via_server(port, &audio_bytes, mime, language.as_deref())
            {
                Ok(text) => return Ok(TranscribeAudioResult { text }),
                Err(error) => {
                    log::warn!("whisper-server inference failed, falling back to cli: {error}");
                }
            },
            Err(error) => {
                log::warn!("whisper-server start failed, falling back to cli: {error}");
            }
        }
    }

    let work_dir = root.join("tmp");
    fs::create_dir_all(&work_dir).map_err(|error| {
        AppError::Io(format!("failed to create whisper temp dir: {error}"))
    })?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let audio_path = work_dir.join(format!("dictation-{stamp}.{ext}", ext = extension_for_mime(mime)));
    let out_stem = work_dir.join(format!("dictation-out-{stamp}"));
    let out_txt = PathBuf::from(format!("{}.txt", out_stem.display()));

    fs::write(&audio_path, &audio_bytes).map_err(|error| {
        AppError::Io(format!("failed to write dictation audio: {error}"))
    })?;

    let result = run_whisper_cli(&root, &audio_path, &out_stem, language.as_deref());
    let _ = fs::remove_file(&audio_path);
    let text = match result {
        Ok(()) => read_transcript(&out_txt),
        Err(error) => {
            let _ = fs::remove_file(&out_txt);
            return Err(error);
        }
    };
    let _ = fs::remove_file(&out_txt);
    text.map(|text| TranscribeAudioResult { text })
}

fn transcribe_via_server(
    port: u16,
    audio_bytes: &[u8],
    mime: &str,
    language: Option<&str>,
) -> Result<String, AppError> {
    let filename = format!("dictation.{}", extension_for_mime(mime));
    let part = reqwest::blocking::multipart::Part::bytes(audio_bytes.to_vec())
        .file_name(filename)
        .mime_str(mime)
        .map_err(|_| AppError::Internal("invalid audio mime for whisper-server".to_string()))?;
    let mut form = reqwest::blocking::multipart::Form::new()
        .text("response_format", "json")
        .text("temperature", "0.0")
        .part("file", part);
    if let Some(lang) = language {
        form = form.text("language", lang.to_string());
    }

    let client = reqwest::blocking::Client::builder()
        .timeout(SERVER_REQUEST_TIMEOUT)
        .no_proxy()
        .build()
        .map_err(|_| AppError::Internal("failed to build whisper-server client".to_string()))?;
    let url = format!("http://{SERVER_HOST}:{port}/inference");
    let response = client
        .post(&url)
        .multipart(form)
        .send()
        .map_err(map_download_error)?;
    if !response.status().is_success() {
        return Err(AppError::AiHttp);
    }
    let bytes = response.bytes().map_err(|_| AppError::AiHttp)?;
    parse_server_transcript(&bytes)
}

fn parse_server_transcript(bytes: &[u8]) -> Result<String, AppError> {
    #[derive(serde::Deserialize)]
    struct Body {
        text: Option<String>,
    }
    if let Ok(parsed) = serde_json::from_slice::<Body>(bytes) {
        if let Some(text) = parsed.text.map(|s| s.trim().to_string()).filter(|s| !s.is_empty()) {
            return Ok(text);
        }
    }
    if let Ok(as_str) = std::str::from_utf8(bytes) {
        let trimmed = as_str.trim();
        if !trimmed.is_empty() && !trimmed.starts_with('{') {
            return Ok(trimmed.to_string());
        }
    }
    Err(AppError::AiProtocol)
}

fn run_whisper_cli(
    root: &Path,
    audio_path: &Path,
    out_stem: &Path,
    language: Option<&str>,
) -> Result<(), AppError> {
    let cli = cli_path(root);
    let model = model_path(root);
    let mut command = Command::new(&cli);
    command
        .current_dir(bin_dir(root))
        .arg("-m")
        .arg(&model)
        .arg("-f")
        .arg(audio_path)
        .arg("-of")
        .arg(out_stem)
        .arg("-otxt")
        .arg("-nt")
        .arg("-np")
        .arg("-ng")
        .arg("-nfa");
    if let Some(lang) = language {
        command.arg("-l").arg(lang);
    } else {
        command.arg("-l").arg("auto");
    }

    let output = command.output().map_err(|error| {
        AppError::Io(format!("failed to start local whisper: {error}"))
    })?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        let detail = format!("{stderr}\n{stdout}").trim().to_string();
        return Err(AppError::Internal(if detail.is_empty() {
            "local whisper failed".to_string()
        } else {
            format!("local whisper failed: {detail}")
        }));
    }
    Ok(())
}

fn read_transcript(path: &Path) -> Result<String, AppError> {
    let raw = fs::read_to_string(path).map_err(|_| {
        AppError::Internal("local whisper produced no transcript".to_string())
    })?;
    let text = raw
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string();
    if text.is_empty() {
        return Err(AppError::Internal(
            "local whisper returned empty transcript".to_string(),
        ));
    }
    Ok(text)
}

fn download_and_extract_binaries(
    root: &Path,
    state: &LocalWhisperInstallState,
) -> Result<(), AppError> {
    // Known zip size for v1.8.2 x64 when Content-Length is missing.
    state.begin_phase("binary", 3_830_000);
    let zip_bytes = download_bytes(WHISPER_BIN_ZIP_URL, BIN_ZIP_MAX_BYTES, state)?;

    state.begin_phase("extract", REQUIRED_BIN_FILES.len() as u64);
    let cursor = std::io::Cursor::new(zip_bytes);
    let mut archive = ZipArchive::new(cursor).map_err(|_| {
        AppError::Internal("whisper binary package is invalid".to_string())
    })?;

    let dest = bin_dir(root);
    let staging = root.join("bin.staging");
    if staging.exists() {
        let _ = fs::remove_dir_all(&staging);
    }
    fs::create_dir_all(&staging).map_err(|error| {
        AppError::Io(format!("failed to create whisper staging dir: {error}"))
    })?;

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|_| {
            AppError::Internal("failed to read whisper binary package".to_string())
        })?;
        if entry.is_dir() {
            continue;
        }
        let name = entry
            .enclosed_name()
            .map(|path| path.to_string_lossy().replace('\\', "/"))
            .unwrap_or_default();
        let file_name = name.rsplit('/').next().unwrap_or("");
        if !REQUIRED_BIN_FILES.contains(&file_name) {
            continue;
        }
        let out_path = staging.join(file_name);
        let mut out = File::create(&out_path).map_err(|error| {
            AppError::Io(format!("failed to write {}: {error}", out_path.display()))
        })?;
        copy(&mut entry, &mut out).map_err(|error| {
            AppError::Io(format!("failed to extract {}: {error}", file_name))
        })?;
        state.set_done(state.progress_snapshot().done_bytes.saturating_add(1));
    }

    for name in REQUIRED_BIN_FILES {
        if !staging.join(name).is_file() {
            let _ = fs::remove_dir_all(&staging);
            return Err(AppError::Internal(format!(
                "whisper package missing required file: {name}"
            )));
        }
    }

    if dest.exists() {
        let _ = fs::remove_dir_all(&dest);
    }
    fs::rename(&staging, &dest).map_err(|error| {
        AppError::Io(format!("failed to install whisper binaries: {error}"))
    })?;
    Ok(())
}

fn download_model(root: &Path, state: &LocalWhisperInstallState) -> Result<(), AppError> {
    let dest = model_path(root);
    let partial = dest.with_extension("bin.partial");
    // Typical ggml-base.bin size when Content-Length is missing.
    state.begin_phase("model", 148_000_000);

    let mut last_error = AppError::AiHttp;
    let mut ok = false;
    for url in MODEL_URLS {
        if partial.exists() {
            let _ = fs::remove_file(&partial);
        }
        match download_to_file(url, &partial, MODEL_MAX_BYTES, state) {
            Ok(written) if written > 1_000_000 => {
                ok = true;
                break;
            }
            Ok(_) => {
                let _ = fs::remove_file(&partial);
                last_error = AppError::Internal(
                    "whisper model download returned an unexpectedly small file".to_string(),
                );
            }
            Err(error) => {
                let _ = fs::remove_file(&partial);
                last_error = error;
            }
        }
    }
    if !ok {
        return Err(last_error);
    }

    if dest.exists() {
        let _ = fs::remove_file(&dest);
    }
    fs::rename(&partial, &dest).map_err(|error| {
        AppError::Io(format!("failed to install whisper model: {error}"))
    })?;
    Ok(())
}

fn download_bytes(
    url: &str,
    max_bytes: u64,
    state: &LocalWhisperInstallState,
) -> Result<Vec<u8>, AppError> {
    use std::io::Read;

    let mut response = open_download(url)?;
    if let Some(len) = response.content_length() {
        if len > max_bytes {
            return Err(AppError::Validation(format!(
                "download too large ({len} bytes)"
            )));
        }
        state.set_total(len);
    }

    let mut buf: Vec<u8> = Vec::new();
    let mut chunk = [0u8; 64 * 1024];
    loop {
        let n = response.read(&mut chunk).map_err(|_| AppError::AiHttp)?;
        if n == 0 {
            break;
        }
        if (buf.len() as u64) + (n as u64) > max_bytes {
            return Err(AppError::Validation(
                "download exceeded size limit".to_string(),
            ));
        }
        buf.extend_from_slice(&chunk[..n]);
        state.set_done(buf.len() as u64);
    }
    if buf.is_empty() {
        return Err(AppError::AiHttp);
    }
    Ok(buf)
}

fn download_to_file(
    url: &str,
    path: &Path,
    max_bytes: u64,
    state: &LocalWhisperInstallState,
) -> Result<u64, AppError> {
    use std::io::Read;

    let mut response = open_download(url)?;
    if let Some(len) = response.content_length() {
        if len > max_bytes {
            return Err(AppError::Validation(format!(
                "download too large ({len} bytes)"
            )));
        }
        state.set_total(len);
    }
    state.set_done(0);

    let mut file = File::create(path).map_err(|error| {
        AppError::Io(format!("failed to create download file: {error}"))
    })?;
    let mut written: u64 = 0;
    let mut chunk = [0u8; 64 * 1024];
    loop {
        let n = response.read(&mut chunk).map_err(|_| AppError::AiHttp)?;
        if n == 0 {
            break;
        }
        if written + n as u64 > max_bytes {
            return Err(AppError::Validation(
                "download exceeded size limit".to_string(),
            ));
        }
        file.write_all(&chunk[..n]).map_err(|error| {
            AppError::Io(format!("failed to write download file: {error}"))
        })?;
        written += n as u64;
        state.set_done(written);
    }
    file.sync_all().map_err(|error| {
        AppError::Io(format!("failed to flush download file: {error}"))
    })?;
    if written == 0 {
        return Err(AppError::AiHttp);
    }
    Ok(written)
}

fn open_download(url: &str) -> Result<reqwest::blocking::Response, AppError> {
    let client = reqwest::blocking::Client::builder()
        .connect_timeout(CONNECT_TIMEOUT)
        .timeout(DOWNLOAD_TIMEOUT)
        .redirect(reqwest::redirect::Policy::limited(8))
        .build()
        .map_err(|_| AppError::Internal("failed to build download client".to_string()))?;

    let response = client
        .get(url)
        .header(
            reqwest::header::USER_AGENT,
            format!("Virelai-local-whisper/{}", WHISPER_RELEASE_TAG),
        )
        .send()
        .map_err(map_download_error)?;

    if !response.status().is_success() {
        return Err(AppError::AiHttp);
    }
    Ok(response)
}

fn map_download_error(error: reqwest::Error) -> AppError {
    if error.is_timeout() {
        AppError::AiTimeout
    } else {
        AppError::AiHttp
    }
}

fn decode_audio_base64(raw: &str) -> Result<Vec<u8>, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation("audio is required".to_string()));
    }
    let payload = trimmed
        .split_once(',')
        .map(|(_, data)| data)
        .unwrap_or(trimmed);
    let bytes = BASE64
        .decode(payload.trim())
        .map_err(|_| AppError::Validation("audio must be valid base64".to_string()))?;
    if bytes.is_empty() {
        return Err(AppError::Validation("audio is empty".to_string()));
    }
    if bytes.len() > MAX_AUDIO_BYTES {
        return Err(AppError::Validation(format!(
            "audio must be at most {} bytes",
            MAX_AUDIO_BYTES
        )));
    }
    Ok(bytes)
}

fn normalize_local_mime(raw: &str) -> Result<&'static str, AppError> {
    let base = raw
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    match base.as_str() {
        "audio/wav" | "audio/wave" | "audio/x-wav" => Ok("audio/wav"),
        "audio/mpeg" | "audio/mp3" => Ok("audio/mpeg"),
        "audio/ogg" => Ok("audio/ogg"),
        "audio/flac" => Ok("audio/flac"),
        _ => Err(AppError::Validation(
            "local whisper requires wav, mp3, ogg, or flac audio".to_string(),
        )),
    }
}

fn normalize_language(raw: Option<&str>) -> Result<Option<String>, AppError> {
    let Some(value) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    if value.len() > 16 {
        return Err(AppError::Validation(
            "language must be at most 16 characters".to_string(),
        ));
    }
    Ok(Some(value.to_ascii_lowercase()))
}

fn extension_for_mime(mime: &str) -> &'static str {
    match mime {
        "audio/mpeg" => "mp3",
        "audio/ogg" => "ogg",
        "audio/flac" => "flac",
        _ => "wav",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_paths_under_app_data() {
        let root = PathBuf::from(r"C:\Users\x\AppData\Local\com.virelai.app");
        let status = get_status(&root);
        assert!(!status.ready);
        assert!(status.model_path.contains("ggml-base.bin"));
        assert!(status.bin_dir.contains("whisper"));
        assert_eq!(status.model_id, "base");
    }
}
