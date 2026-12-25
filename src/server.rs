use crate::engine::{AddTorrentOutcome, EngineCommand, LogLevel, SelectedTorrentDetails, TorrentEngine};
use crate::settings::{Settings, ThemePreset};
use crate::system::{
    get_disk_space, read_clipboard_magnet, read_clipboard_paste_candidate,
    register_windows_associations, set_windows_autostart, unregister_windows_associations,
};
use crate::torrent_creator::{
    CreateTorrentConfig, CreateTorrentProgress, ParsedTorrentMeta, create_torrent_file,
    parse_torrent_bytes, validate_piece_size, validate_torrent_output_path,
};
use axum::body::Body;
use axum::extract::{Path as AxumPath, Query, Request, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{Html, IntoResponse, Json, Response};
use axum::routing::{get, post};
use axum::Router;
use librqbit::api::TorrentIdOrHash;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet, VecDeque};
use std::io::SeekFrom;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU16, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use tao::event_loop::EventLoopProxy;
use tokio::io::{AsyncReadExt, AsyncSeekExt};
use tokio::net::TcpListener;
use tokio_util::io::ReaderStream;

const INDEX_HTML: &str = include_str!("../web/index.html");
const APP_CSS: &str = include_str!("../web/app.css");
const APP_JS: &str = include_str!("../web/app.js");
const FONT_GOOGLE_SANS_CYRILLIC_EXT: &[u8] =
    include_bytes!("../web/fonts/google-sans-cyrillic-ext.woff2");
const FONT_GOOGLE_SANS_CYRILLIC: &[u8] =
    include_bytes!("../web/fonts/google-sans-cyrillic.woff2");
const FONT_GOOGLE_SANS_LATIN_EXT: &[u8] =
    include_bytes!("../web/fonts/google-sans-latin-ext.woff2");
const FONT_GOOGLE_SANS_LATIN: &[u8] =
    include_bytes!("../web/fonts/google-sans-latin.woff2");

#[derive(Debug, Clone)]
pub enum WindowSignal {
    Focus,
    SetTheme(ThemePreset),
    TaskbarProgress(crate::system::TaskbarProgressState),
    DndOverlay(bool),
    PollNow,
    WebViewProcessFailed {
        reason_ru: &'static str,
        reason_en: &'static str,
    },
    RebuildWebView {
        reason_ru: &'static str,
        reason_en: &'static str,
        attempt: u8,
    },
    Quit,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PendingUiEvent {
    OpenTorrentPreview {
        token: String,
        meta: ParsedTorrentMeta,
    },
    OpenMagnet {
        uri: String,
    },
    Toast {
        message: String,
        level: String,
    },
}

struct CachedTorrentFile {
    bytes: Vec<u8>,
    meta: ParsedTorrentMeta,
}

#[derive(Default)]
struct CreateJobState {
    running: bool,
    progress: Option<CreateTorrentProgress>,
    done: bool,
    error: Option<String>,
    info_hash: Option<String>,
    output_path: Option<String>,
    source_path: Option<String>,
    seed_after: bool,
}

const MAX_STAGED_TORRENTS: usize = 64;

#[derive(Default)]
struct StagedTorrents {
    map: HashMap<String, CachedTorrentFile>,
    order: VecDeque<String>,
}

impl StagedTorrents {
    fn insert(&mut self, token: String, file: CachedTorrentFile) {
        while self.map.len() >= MAX_STAGED_TORRENTS {
            if let Some(oldest) = self.order.pop_front() {
                self.map.remove(&oldest);
            } else {
                break;
            }
        }
        self.order.push_back(token.clone());
        self.map.insert(token, file);
    }

    fn get_clone(&self, token: &str) -> Option<(Vec<u8>, ParsedTorrentMeta)> {
        self.map
            .get(token)
            .map(|c| (c.bytes.clone(), c.meta.clone()))
    }

    fn remove(&mut self, token: &str) -> Option<CachedTorrentFile> {
        let removed = self.map.remove(token);
        if removed.is_some() {
            self.order.retain(|t| t != token);
        }
        removed
    }
}

pub struct AppState {
    pub engine: TorrentEngine,
    pub settings: Arc<RwLock<Settings>>,
    pending_events: Mutex<VecDeque<PendingUiEvent>>,
    staged_torrents: Mutex<StagedTorrents>,
    next_token: AtomicU64,
    create_job: Arc<Mutex<CreateJobState>>,
    window_proxy: EventLoopProxy<WindowSignal>,
    api_token: String,
    http_port: AtomicU16,
    window_hwnd: AtomicIsize,
    dialog_open: AtomicBool,
}

impl AppState {
    pub fn new(
        engine: TorrentEngine,
        settings: Arc<RwLock<Settings>>,
        window_proxy: EventLoopProxy<WindowSignal>,
    ) -> Arc<Self> {
        Arc::new(Self {
            engine,
            settings,
            pending_events: Mutex::new(VecDeque::new()),
            staged_torrents: Mutex::new(StagedTorrents::default()),
            next_token: AtomicU64::new(1),
            create_job: Arc::new(Mutex::new(CreateJobState::default())),
            window_proxy,
            api_token: crate::system::generate_session_token(),
            http_port: AtomicU16::new(0),
            window_hwnd: AtomicIsize::new(0),
            dialog_open: AtomicBool::new(false),
        })
    }

    pub fn set_window_hwnd(&self, hwnd: isize) {
        self.window_hwnd.store(hwnd, Ordering::Relaxed);
    }

    fn try_acquire_dialog(self: &Arc<Self>) -> Option<DialogOpenGuard> {
        self.dialog_open
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .ok()
            .map(|_| DialogOpenGuard(Arc::clone(self)))
    }

    pub fn is_english(&self) -> bool {
        self.settings
            .read()
            .map(|s| s.language == crate::settings::Language::En)
            .unwrap_or(false)
    }

    pub fn stage_torrent_path(&self, path: PathBuf) -> anyhow::Result<(String, ParsedTorrentMeta)> {
        use std::io::Read;
        const MAX_TORRENT_FILE_BYTES: u64 = 64 * 1024 * 1024;
        let is_en = self.is_english();
        let meta_fs = std::fs::metadata(&path)?;
        if meta_fs.len() > MAX_TORRENT_FILE_BYTES {
            anyhow::bail!(if is_en {
                "Torrent file is too large (> 64 MB)"
            } else {
                "Файл .torrent слишком большой (> 64 МБ)"
            });
        }
        let mut f = std::fs::File::open(&path)?;
        let mut bytes = Vec::with_capacity(meta_fs.len().min(1024 * 1024) as usize);
        (&mut f)
            .take(MAX_TORRENT_FILE_BYTES + 1)
            .read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_TORRENT_FILE_BYTES {
            anyhow::bail!(if is_en {
                "Torrent file is too large (> 64 MB)"
            } else {
                "Файл .torrent слишком большой (> 64 МБ)"
            });
        }
        let meta = parse_torrent_bytes(&bytes)?;
        let token = format!("tok_{}", self.next_token.fetch_add(1, Ordering::Relaxed));
        if let Ok(mut staged) = self.staged_torrents.lock() {
            staged.insert(
                token.clone(),
                CachedTorrentFile {
                    bytes,
                    meta: meta.clone(),
                },
            );
        }
        Ok((token, meta))
    }

    pub fn discard_staged(&self, token: &str) {
        if let Ok(mut staged) = self.staged_torrents.lock() {
            staged.remove(token);
        }
    }

    pub fn push_toast(&self, message: impl Into<String>, level: &str) {
        if let Ok(mut q) = self.pending_events.lock() {
            q.push_back(PendingUiEvent::Toast {
                message: message.into(),
                level: level.to_string(),
            });
        }
    }

    pub fn focus_window(&self) {
        let _ = self.window_proxy.send_event(WindowSignal::Focus);
        let _ = self.window_proxy.send_event(WindowSignal::PollNow);
    }

    pub fn push_incoming_arg(&self, arg: &str) {
        let trimmed = arg.trim();
        if trimmed.is_empty() {
            return;
        }
        if trimmed == crate::system::IPC_FOCUS_SENTINEL {
            self.focus_window();
            return;
        }
        let lower = trimmed.to_ascii_lowercase();
        if lower.starts_with("magnet:")
            || lower.starts_with("http://")
            || lower.starts_with("https://")
        {
            if let Ok(mut q) = self.pending_events.lock() {
                q.push_back(PendingUiEvent::OpenMagnet {
                    uri: trimmed.to_string(),
                });
            }
            self.focus_window();
        } else {
            let p = PathBuf::from(trimmed);
            if p.exists() {
                match self.stage_torrent_path(p) {
                    Ok((token, meta)) => {
                        if let Ok(mut q) = self.pending_events.lock() {
                            q.push_back(PendingUiEvent::OpenTorrentPreview { token, meta });
                        }
                        self.focus_window();
                    }
                    Err(e) => {
                        let msg_ru = format!("Ошибка чтения .torrent: {e:#}");
                        let msg_en = format!("Failed to read .torrent: {e:#}");
                        self.engine
                            .push_log_bi(LogLevel::Error, msg_ru.clone(), msg_en.clone());
                        self.push_toast(
                            if self.is_english() { msg_en } else { msg_ru },
                            "err",
                        );
                    }
                }
            }
        }
    }
}

pub async fn start_http_server(state: Arc<AppState>) -> anyhow::Result<u16> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let port = listener.local_addr()?.port();
    state.http_port.store(port, Ordering::Relaxed);

    let app = Router::new()
        .route("/", get(serve_index))
        .route("/app.css", get(serve_css))
        .route("/app.js", get(serve_js))
        .route("/fonts/google-sans-cyrillic-ext.woff2", get(serve_font_cyr_ext))
        .route("/fonts/google-sans-cyrillic.woff2", get(serve_font_cyr))
        .route("/fonts/google-sans-latin-ext.woff2", get(serve_font_lat_ext))
        .route("/fonts/google-sans-latin.woff2", get(serve_font_lat))
        .route("/api/state", get(api_get_state))
        .route("/api/clipboard-magnet", get(api_clipboard_magnet))
        .route("/api/clipboard-paste", get(api_clipboard_paste))
        .route("/api/disk-space", get(api_disk_space))
        .route("/api/dialog/pick-torrent", post(api_pick_torrent))
        .route("/api/dialog/pick-folder", post(api_pick_folder))
        .route("/api/dialog/pick-file", post(api_pick_file))
        .route("/api/dialog/save-torrent", post(api_save_torrent))
        .route("/api/torrents/add-file", post(api_add_torrent_file))
        .route("/api/torrents/discard-staged", post(api_discard_staged))
        .route("/api/torrents/add-magnet", post(api_add_magnet))
        .route("/api/torrents/action", post(api_torrent_action))
        .route("/api/categories", post(api_categories))
        .route("/api/settings", post(api_save_settings))
        .route("/api/ui-prefs", post(api_save_ui_prefs))
        .route("/api/window/preview-theme", post(api_preview_theme))
        .route("/api/app/quit", post(api_app_quit))
        .route("/api/speed-limit", post(api_quick_speed_limit))
        .route("/api/create-torrent/start", post(api_create_torrent_start))
        .route("/api/create-torrent/status", get(api_create_torrent_status))
        .route("/api/create-torrent/cancel", post(api_create_torrent_cancel))
        .route("/api/system/associate", post(api_system_associate))
        .route("/api/system/unassociate", post(api_system_unassociate))
        .route("/api/system/open-data-dir", post(api_system_open_data))
        .route("/api/logs/clear", post(api_clear_logs))
        .route("/stream/{tid}/{fidx}/{*fname}", get(api_stream_file))
        .with_state(state.clone())
        .layer(middleware::from_fn_with_state(
            state,
            http_security_middleware,
        ));

    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });

    Ok(port)
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn is_allowed_host(host: &str, port: u16) -> bool {
    if port == 0 {
        return false;
    }
    let h = host.trim();
    h.eq_ignore_ascii_case(&format!("127.0.0.1:{port}"))
        || h.eq_ignore_ascii_case(&format!("localhost:{port}"))
}

fn is_allowed_origin(origin: &str, port: u16) -> bool {
    if port == 0 {
        return false;
    }
    let o = origin.trim();
    o.eq_ignore_ascii_case(&format!("http://127.0.0.1:{port}"))
        || o.eq_ignore_ascii_case(&format!("http://localhost:{port}"))
}

fn is_allowed_external_url(url: &str, port: u16) -> bool {
    let trimmed = url.trim();
    if port == 0 || trimmed.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return false;
    }
    let p_ip = format!("http://127.0.0.1:{port}/stream/");
    let p_host = format!("http://localhost:{port}/stream/");
    trimmed.starts_with(&p_ip) || trimmed.starts_with(&p_host)
}

async fn http_security_middleware(
    State(state): State<Arc<AppState>>,
    req: Request,
    next: Next,
) -> Response {
    let port = state.http_port.load(Ordering::Relaxed);
    let headers = req.headers();
    let path = req.uri().path();

    // Prevent DNS rebinding: require loopback Host matching our bound port.
    let host_ok = headers
        .get(header::HOST)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|h| is_allowed_host(h, port));
    if !host_ok {
        return (StatusCode::FORBIDDEN, "Forbidden host").into_response();
    }

    // Reject cross-origin browser requests.
    if let Some(origin) = headers.get(header::ORIGIN) {
        let origin_ok = origin
            .to_str()
            .ok()
            .is_some_and(|o| is_allowed_origin(o, port));
        if !origin_ok {
            return (StatusCode::FORBIDDEN, "Forbidden origin").into_response();
        }
    }

    if let Some(sfs) = headers.get("sec-fetch-site").and_then(|v| v.to_str().ok())
        && sfs.eq_ignore_ascii_case("cross-site")
    {
        return (StatusCode::FORBIDDEN, "Cross-site request blocked").into_response();
    }

    // Protect all /api/* routes with a per-launch secret token injected into index.html.
    if path.starts_with("/api/") {
        let token_ok = headers
            .get("x-mqtorrent-token")
            .and_then(|v| v.to_str().ok())
            .is_some_and(|t| constant_time_eq(t.as_bytes(), state.api_token.as_bytes()));
        if !token_ok {
            return (StatusCode::FORBIDDEN, "Missing or invalid token").into_response();
        }
    }

    next.run(req).await
}

async fn serve_index(State(state): State<Arc<AppState>>) -> Response {
    let (theme_str, scale_factor, lang_str) = state
        .settings
        .read()
        .map(|s| {
            let t = match s.theme {
                ThemePreset::Midnight => "midnight",
                ThemePreset::Carbon => "carbon",
                ThemePreset::Nord => "nord",
                ThemePreset::Light => "light",
            };
            let l = match s.language {
                crate::settings::Language::En => "en",
                crate::settings::Language::Ru => "ru",
            };
            (t, Settings::clamp_ui_scale(s.ui_scale) as f64 / 100.0, l)
        })
        .unwrap_or(("midnight", 1.0, "ru"));
    let html = INDEX_HTML
        .replace("__MQTORRENT_TOKEN__", &state.api_token)
        .replace("__MQTORRENT_THEME__", theme_str)
        .replace("__MQTORRENT_SCALE__", &format!("{scale_factor:.2}"))
        .replace("__MQTORRENT_LANG__", lang_str);
    (
        [
            (header::CACHE_CONTROL, HeaderValue::from_static("no-store")),
            (
                header::X_FRAME_OPTIONS,
                HeaderValue::from_static("DENY"),
            ),
        ],
        Html(html),
    )
        .into_response()
}

fn serve_woff2(bytes: &'static [u8]) -> Response {
    (
        [
            (header::CONTENT_TYPE, HeaderValue::from_static("font/woff2")),
            (
                header::CACHE_CONTROL,
                HeaderValue::from_static("public, max-age=31536000, immutable"),
            ),
        ],
        bytes,
    )
        .into_response()
}

async fn serve_font_cyr_ext() -> Response {
    serve_woff2(FONT_GOOGLE_SANS_CYRILLIC_EXT)
}

async fn serve_font_cyr() -> Response {
    serve_woff2(FONT_GOOGLE_SANS_CYRILLIC)
}

async fn serve_font_lat_ext() -> Response {
    serve_woff2(FONT_GOOGLE_SANS_LATIN_EXT)
}

async fn serve_font_lat() -> Response {
    serve_woff2(FONT_GOOGLE_SANS_LATIN)
}

async fn serve_css() -> Response {
    (
        [(
            header::CONTENT_TYPE,
            HeaderValue::from_static("text/css; charset=utf-8"),
        )],
        APP_CSS,
    )
        .into_response()
}

async fn serve_js() -> Response {
    (
        [(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/javascript; charset=utf-8"),
        )],
        APP_JS,
    )
        .into_response()
}

#[derive(Deserialize)]
struct StateQuery {
    selected: Option<i64>,
    peers: Option<u8>,
    pieces: Option<u8>,
    graph: Option<u8>,
    log_seq: Option<u64>,
}

async fn api_get_state(
    State(state): State<Arc<AppState>>,
    Query(q): Query<StateQuery>,
) -> Json<serde_json::Value> {
    let want_peers = q.peers.unwrap_or(0) != 0;
    let want_pieces = q.pieces.unwrap_or(0) != 0;
    let want_graph = q.graph.unwrap_or(0) != 0;

    let selected_details = match q.selected {
        Some(sel) if sel >= 0 && (want_peers || want_pieces) => {
            state
                .engine
                .fetch_selected_details(sel as usize, want_peers, want_pieces)
        }
        _ => SelectedTorrentDetails::default(),
    };

    let snap_json = {
        let guard = state.engine.snapshot.read();
        if let Ok(s) = guard {
            let send_logs = q.log_seq.is_none_or(|c| c != s.log_seq);
            let logs_val = if send_logs {
                serde_json::to_value(&s.logs).unwrap_or(serde_json::Value::Null)
            } else {
                serde_json::Value::Null
            };
            let graph_val = if want_graph {
                serde_json::to_value(&s.speed_history).unwrap_or(serde_json::Value::Null)
            } else {
                serde_json::Value::Null
            };
            serde_json::json!({
                "ready": s.ready,
                "startup_error": s.startup_error,
                "torrents": s.torrents,
                "selected_details": selected_details,
                "total_download_bps": s.total_download_bps,
                "total_upload_bps": s.total_upload_bps,
                "session_downloaded": s.session_downloaded,
                "session_uploaded": s.session_uploaded,
                "dht_enabled": s.dht_enabled,
                "dht_nodes": s.dht_nodes,
                "listen_port": s.listen_port,
                "port_forwarded": s.port_forwarded,
                "port_behind_cgnat": s.port_behind_cgnat,
                "external_ip": s.external_ip,
                "port_forward_status": s.port_forward_status,
                "port_forward_status_en": s.port_forward_status_en,
                "uptime_secs": s.uptime_secs,
                "total_live_peers": s.total_live_peers,
                "disk_free_bytes": s.disk_free_bytes,
                "disk_total_bytes": s.disk_total_bytes,
                "disk_label": s.disk_label,
                "speed_history": graph_val,
                "logs": logs_val,
                "log_seq": s.log_seq,
                "logs_count": s.logs.len(),
                "app_version": env!("CARGO_PKG_VERSION"),
            })
        } else {
            serde_json::json!({})
        }
    };

    let settings = state
        .settings
        .read()
        .map(|s| s.clone())
        .unwrap_or_default();

    let mut events = Vec::new();
    if let Ok(mut queue) = state.pending_events.lock() {
        while let Some(ev) = queue.pop_front() {
            events.push(ev);
        }
    }
    for (message, level) in state.engine.drain_toasts() {
        events.push(PendingUiEvent::Toast { message, level });
    }

    Json(serde_json::json!({
        "snapshot": snap_json,
        "settings": settings,
        "events": events,
    }))
}

async fn api_clipboard_magnet(State(state): State<Arc<AppState>>) -> Json<serde_json::Value> {
    let enabled = state
        .settings
        .read()
        .map(|s| s.clipboard_magnet_watch)
        .unwrap_or(true);
    let magnet = if enabled {
        tokio::task::spawn_blocking(read_clipboard_magnet)
            .await
            .ok()
            .flatten()
    } else {
        None
    };
    Json(serde_json::json!({ "magnet": magnet }))
}

async fn api_clipboard_paste() -> Json<serde_json::Value> {
    let text = tokio::task::spawn_blocking(read_clipboard_paste_candidate)
        .await
        .ok()
        .flatten();
    Json(serde_json::json!({ "text": text }))
}

#[derive(Deserialize)]
struct DiskQuery {
    path: String,
}

async fn api_disk_space(Query(q): Query<DiskQuery>) -> Json<serde_json::Value> {
    let path = q.path;
    let info = tokio::task::spawn_blocking(move || get_disk_space(std::path::Path::new(&path)))
        .await
        .ok()
        .flatten();
    Json(serde_json::json!({
        "free_bytes": info.map(|d| d.free_bytes).unwrap_or(0),
        "total_bytes": info.map(|d| d.total_bytes).unwrap_or(0),
    }))
}

struct DialogOpenGuard(Arc<AppState>);

impl Drop for DialogOpenGuard {
    fn drop(&mut self) {
        self.0.dialog_open.store(false, Ordering::Release);
    }
}

#[cfg(windows)]
struct HwndParent(std::num::NonZeroIsize);

#[cfg(windows)]
impl raw_window_handle::HasWindowHandle for HwndParent {
    fn window_handle(
        &self,
    ) -> Result<raw_window_handle::WindowHandle<'_>, raw_window_handle::HandleError> {
        let handle = raw_window_handle::Win32WindowHandle::new(self.0);
        // SAFETY: `self.0` is the live main tao window HWND owned by the process event loop.
        Ok(unsafe {
            raw_window_handle::WindowHandle::borrow_raw(
                raw_window_handle::RawWindowHandle::Win32(handle),
            )
        })
    }
}

#[cfg(windows)]
impl raw_window_handle::HasDisplayHandle for HwndParent {
    fn display_handle(
        &self,
    ) -> Result<raw_window_handle::DisplayHandle<'_>, raw_window_handle::HandleError> {
        let handle = raw_window_handle::WindowsDisplayHandle::new();
        // SAFETY: Windows display handle is zero-sized and always valid on Windows.
        Ok(unsafe {
            raw_window_handle::DisplayHandle::borrow_raw(
                raw_window_handle::RawDisplayHandle::Windows(handle),
            )
        })
    }
}

fn new_modal_file_dialog(hwnd_raw: isize) -> rfd::FileDialog {
    let dialog = rfd::FileDialog::new();
    #[cfg(windows)]
    if let Some(nz) = std::num::NonZeroIsize::new(hwnd_raw) {
        let parent = HwndParent(nz);
        return dialog.set_parent(&parent);
    }
    #[cfg(not(windows))]
    let _ = hwnd_raw;
    dialog
}

async fn api_pick_torrent(State(state): State<Arc<AppState>>) -> Json<serde_json::Value> {
    let Some(_guard) = state.try_acquire_dialog() else {
        return Json(serde_json::json!({ "cancelled": true, "busy": true }));
    };
    let filter_label = if state.is_english() {
        "Torrent files"
    } else {
        "Торрент-файлы"
    };
    let hwnd = state.window_hwnd.load(Ordering::Relaxed);
    let picked = tokio::task::spawn_blocking(move || {
        new_modal_file_dialog(hwnd)
            .add_filter(filter_label, &["torrent"])
            .pick_file()
    })
    .await
    .ok()
    .flatten();

    let Some(path) = picked else {
        return Json(serde_json::json!({ "cancelled": true }));
    };

    let state_bg = state.clone();
    let staged = tokio::task::spawn_blocking(move || state_bg.stage_torrent_path(path)).await;
    match staged {
        Ok(Ok((token, meta))) => Json(serde_json::json!({
            "cancelled": false,
            "token": token,
            "meta": meta,
        })),
        Ok(Err(e)) => Json(serde_json::json!({
            "cancelled": false,
            "error": format!("{e:#}"),
        })),
        Err(e) => Json(serde_json::json!({
            "cancelled": false,
            "error": format!("Task error: {e}"),
        })),
    }
}

async fn api_pick_folder(State(state): State<Arc<AppState>>) -> Json<serde_json::Value> {
    let Some(_guard) = state.try_acquire_dialog() else {
        return Json(serde_json::json!({ "path": null, "busy": true }));
    };
    let hwnd = state.window_hwnd.load(Ordering::Relaxed);
    let picked = tokio::task::spawn_blocking(move || {
        new_modal_file_dialog(hwnd).pick_folder().map(|p| {
            let free = get_disk_space(&p).map(|d| d.free_bytes).unwrap_or(0);
            (p, free)
        })
    })
    .await
    .ok()
    .flatten();
    if let Some((p, free)) = picked {
        Json(serde_json::json!({
            "path": p.to_string_lossy().into_owned(),
            "free_bytes": free,
        }))
    } else {
        Json(serde_json::json!({ "path": null }))
    }
}

async fn api_pick_file(State(state): State<Arc<AppState>>) -> Json<serde_json::Value> {
    let Some(_guard) = state.try_acquire_dialog() else {
        return Json(serde_json::json!({ "path": null, "busy": true }));
    };
    let hwnd = state.window_hwnd.load(Ordering::Relaxed);
    let picked = tokio::task::spawn_blocking(move || new_modal_file_dialog(hwnd).pick_file())
        .await
        .ok()
        .flatten();
    Json(serde_json::json!({
        "path": picked.map(|p| p.to_string_lossy().into_owned()),
    }))
}

async fn api_save_torrent(State(state): State<Arc<AppState>>) -> Json<serde_json::Value> {
    let Some(_guard) = state.try_acquire_dialog() else {
        return Json(serde_json::json!({ "path": null, "busy": true }));
    };
    let filter_label = if state.is_english() {
        "Torrent file"
    } else {
        "Торрент-файл"
    };
    let hwnd = state.window_hwnd.load(Ordering::Relaxed);
    let picked = tokio::task::spawn_blocking(move || {
        new_modal_file_dialog(hwnd)
            .add_filter(filter_label, &["torrent"])
            .save_file()
    })
    .await
    .ok()
    .flatten();
    Json(serde_json::json!({
        "path": picked.map(|p| p.to_string_lossy().into_owned()),
    }))
}

fn default_true() -> bool {
    true
}

#[derive(Deserialize)]
struct AddTorrentFileReq {
    token: String,
    output_folder: Option<String>,
    only_files: Option<Vec<usize>>,
    paused: bool,
    overwrite: bool,
    #[serde(default = "default_true")]
    create_subfolder: bool,
    category: String,
}

fn sanitize_folder_name(raw: &str, strip_file_ext: bool) -> String {
    let mut name = raw.trim().to_string();
    if strip_file_ext && let Some(dot) = name.rfind('.') {
        let ext = &name[dot + 1..];
        if dot > 0
            && !ext.is_empty()
            && ext.len() <= 6
            && ext.chars().all(|c| c.is_ascii_alphanumeric())
        {
            name = name[..dot].to_string();
        }
    }

    let mut clean = String::with_capacity(name.len());
    for ch in name.chars() {
        let forbidden = matches!(ch, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*')
            || (ch as u32) < 32;
        if forbidden {
            clean.push('_');
        } else {
            clean.push(ch);
        }
    }

    let trimmed = clean.trim().trim_end_matches(['.', ' ']).to_string();
    if trimmed.is_empty() || trimmed == "." || trimmed == ".." {
        return String::new();
    }

    // On Windows, reserved device names are illegal both bare ("CON") and with any extension ("CON.release")
    let (stem, rest_opt) = match trimmed.split_once('.') {
        Some((s, r)) => (s, Some(r)),
        None => (trimmed.as_str(), None),
    };
    let stem_upper = stem.trim_end_matches(' ').to_ascii_uppercase();
    let is_reserved = matches!(
        stem_upper.as_str(),
        "CON" | "PRN" | "AUX" | "NUL"
            | "COM1" | "COM2" | "COM3" | "COM4" | "COM5" | "COM6" | "COM7" | "COM8" | "COM9"
            | "LPT1" | "LPT2" | "LPT3" | "LPT4" | "LPT5" | "LPT6" | "LPT7" | "LPT8" | "LPT9"
    );
    if is_reserved {
        match rest_opt {
            Some(rest) => format!("{stem}_.{rest}"),
            None => format!("{trimmed}_"),
        }
    } else {
        trimmed
    }
}

pub(crate) fn resolve_target_folder(
    base_opt: Option<String>,
    default_dir: &std::path::Path,
    torrent_name: &str,
    is_single_file: bool,
    create_subfolder: bool,
) -> Option<String> {
    let base_path = match base_opt.map(|s| s.trim().to_string()).filter(|s| !s.is_empty()) {
        Some(s) => {
            // Normalize bare drive letter like "C:" to "C:\" on Windows
            if s.len() == 2 && s.as_bytes()[1] == b':' {
                PathBuf::from(format!("{s}\\"))
            } else {
                PathBuf::from(s)
            }
        }
        None => default_dir.to_path_buf(),
    };

    if !create_subfolder {
        return Some(base_path.to_string_lossy().into_owned());
    }

    let folder_name = sanitize_folder_name(torrent_name, is_single_file);
    if folder_name.is_empty() {
        return Some(base_path.to_string_lossy().into_owned());
    }

    // Avoid double-nesting if base_path already ends with the same folder name
    let already_named = base_path
        .file_name()
        .map(|f| f.to_string_lossy().eq_ignore_ascii_case(&folder_name))
        .unwrap_or(false);

    let final_path = if already_named {
        base_path
    } else {
        base_path.join(&folder_name)
    };

    Some(final_path.to_string_lossy().into_owned())
}

pub(crate) fn extract_magnet_dn(uri: &str) -> Option<String> {
    let query = uri.split_once('?')?.1;
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=')
            && k.eq_ignore_ascii_case("dn")
        {
            let raw = v.replace('+', " ");
            let decoded = urlencoding::decode(&raw).ok()?.trim().to_string();
            if !decoded.is_empty() {
                return Some(decoded);
            }
        }
    }
    None
}

#[derive(Deserialize)]
struct DiscardStagedReq {
    token: String,
}

async fn api_discard_staged(
    State(state): State<Arc<AppState>>,
    Json(req): Json<DiscardStagedReq>,
) -> Json<serde_json::Value> {
    state.discard_staged(&req.token);
    Json(serde_json::json!({ "ok": true }))
}

async fn api_add_torrent_file(
    State(state): State<Arc<AppState>>,
    Json(req): Json<AddTorrentFileReq>,
) -> Json<serde_json::Value> {
    let staged = state
        .staged_torrents
        .lock()
        .ok()
        .and_then(|s| s.get_clone(&req.token));
    let Some((bytes, meta)) = staged else {
        let is_en = state.is_english();
        return Json(serde_json::json!({
            "ok": false,
            "error": if is_en {
                "Torrent file token expired, please pick the file again"
            } else {
                "Срок действия .torrent-файла истёк, выберите файл снова"
            }
        }));
    };

    let default_dir = state
        .settings
        .read()
        .map(|s| s.download_dir.clone())
        .unwrap_or_else(|_| PathBuf::from("Downloads"));

    let is_single_file = !meta.is_multi_file;
    let out_folder = resolve_target_folder(
        req.output_folder.clone(),
        &default_dir,
        &meta.name,
        is_single_file,
        req.create_subfolder,
    );

    let (reply_tx, reply_rx) = tokio::sync::oneshot::channel();
    state.engine.send(EngineCommand::AddTorrentBytes {
        bytes,
        output_folder: out_folder,
        only_files: req.only_files,
        paused: req.paused,
        overwrite: req.overwrite,
        display_name: meta.name.clone(),
        category: req.category,
        comment: meta.comment,
        created_by: meta.created_by,
        recent_dir: req.output_folder,
        is_private: meta.private,
        reply: Some(reply_tx),
    });

    match tokio::time::timeout(std::time::Duration::from_secs(15), reply_rx).await {
        Ok(Ok(Ok(AddTorrentOutcome::Added {
            id,
            name,
            info_hash,
        }))) => {
            state.discard_staged(&req.token);
            Json(serde_json::json!({
                "ok": true,
                "id": id,
                "name": name,
                "info_hash": info_hash
            }))
        }
        Ok(Ok(Ok(AddTorrentOutcome::AlreadyManaged { id, name }))) => {
            state.discard_staged(&req.token);
            let is_en = state.is_english();
            Json(serde_json::json!({
                "ok": false,
                "duplicate": true,
                "error": if is_en {
                    format!("Torrent already in list (#{id}): {name}")
                } else {
                    format!("Торрент уже в списке (#{id}): {name}")
                }
            }))
        }
        Ok(Ok(Err(err))) => Json(serde_json::json!({ "ok": false, "error": err })),
        Ok(Err(_)) => {
            let is_en = state.is_english();
            Json(serde_json::json!({
                "ok": false,
                "error": if is_en {
                    "Engine did not respond while adding torrent"
                } else {
                    "Движок не ответил при добавлении торрента"
                }
            }))
        }
        Err(_) => {
            // The background task in engine.rs will still finish adding the torrent, persist
            // metadata/recent_dir, and push a toast. Discard the token to prevent duplicate submits.
            state.discard_staged(&req.token);
            let is_en = state.is_english();
            Json(serde_json::json!({
                "ok": false,
                "pending": true,
                "error": if is_en {
                    "Adding in background — the torrent will appear in the list shortly"
                } else {
                    "Добавление выполняется в фоне — результат появится в списке"
                }
            }))
        }
    }
}

#[derive(Deserialize)]
struct AddMagnetReq {
    uris: Vec<String>,
    output_folder: Option<String>,
    paused: bool,
    overwrite: bool,
    #[serde(default = "default_true")]
    create_subfolder: bool,
    category: String,
}

async fn api_add_magnet(
    State(state): State<Arc<AppState>>,
    Json(req): Json<AddMagnetReq>,
) -> Json<serde_json::Value> {
    let mut valid_uris = Vec::new();
    let mut skipped = 0usize;
    for raw in req.uris {
        if let Some(normalized_uri) = normalize_torrent_uri(&raw) {
            valid_uris.push(normalized_uri);
        } else if !raw.trim().is_empty() {
            skipped += 1;
        }
    }

    if valid_uris.is_empty() {
        let is_en = state.is_english();
        return Json(serde_json::json!({
            "ok": false,
            "added": 0,
            "skipped": skipped,
            "error": if is_en {
                "No valid Magnet links, HTTP URLs, or Info-Hashes found"
            } else {
                "Не найдено корректных Magnet-ссылок, HTTP URL или Info-Hash"
            }
        }));
    }

    let to_save = if let Some(ref f) = req.output_folder
        && let Ok(mut s) = state.settings.write()
    {
        s.record_recent_dir(f);
        Some(s.clone())
    } else {
        None
    };
    if let Some(s) = to_save {
        let _ = tokio::task::spawn_blocking(move || s.save()).await;
    }

    let count = valid_uris.len();
    for uri in valid_uris {
        state.engine.send(EngineCommand::AddMagnetOrUrl {
            uri,
            base_folder: req.output_folder.clone(),
            create_subfolder: req.create_subfolder,
            paused: req.paused,
            overwrite: req.overwrite,
            category: req.category.clone(),
        });
    }

    Json(serde_json::json!({
        "ok": true,
        "added": count,
        "queued": count,
        "skipped": skipped,
    }))
}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
enum TorrentActionReq {
    Pause { ids: Vec<usize> },
    Resume { ids: Vec<usize> },
    PauseAll,
    ResumeAll,
    Reannounce { ids: Vec<usize> },
    Redownload { ids: Vec<usize> },
    Delete {
        ids: Vec<usize>,
        delete_files: bool,
    },
    UpdateFiles {
        id: usize,
        only_files: Vec<usize>,
    },
    SetCategory {
        hashes: Vec<String>,
        category: String,
    },
    OpenFolder { id: usize },
    OpenFile { id: usize, file_index: usize },
    OpenExternalUrl { url: String },
}

fn resolve_safe_torrent_file(folder: &Path, relative: &str) -> Option<PathBuf> {
    let rel_path = Path::new(relative);
    if rel_path.as_os_str().is_empty() {
        return None;
    }
    for comp in rel_path.components() {
        if !matches!(comp, Component::Normal(_)) {
            return None;
        }
    }
    let joined = folder.join(rel_path);
    if let (Ok(canon_folder), Ok(canon_file)) = (folder.canonicalize(), joined.canonicalize()) {
        if !canon_file.starts_with(&canon_folder) {
            return None;
        }
        return Some(canon_file);
    }
    Some(joined)
}

async fn await_engine_action(
    reply_rx: tokio::sync::oneshot::Receiver<Result<(), String>>,
    is_en: bool,
) -> Json<serde_json::Value> {
    await_engine_action_with_timeout(reply_rx, is_en, std::time::Duration::from_secs(10)).await
}

async fn await_engine_action_with_timeout(
    reply_rx: tokio::sync::oneshot::Receiver<Result<(), String>>,
    is_en: bool,
    timeout: std::time::Duration,
) -> Json<serde_json::Value> {
    match tokio::time::timeout(timeout, reply_rx).await {
        Ok(Ok(Ok(()))) => Json(serde_json::json!({ "ok": true })),
        Ok(Ok(Err(err))) => Json(serde_json::json!({ "ok": false, "error": err })),
        Ok(Err(_)) | Err(_) => Json(serde_json::json!({
            "ok": false,
            "error": if is_en {
                "Engine command timed out"
            } else {
                "Таймаут выполнения команды движком"
            }
        })),
    }
}

async fn api_torrent_action(
    State(state): State<Arc<AppState>>,
    Json(req): Json<TorrentActionReq>,
) -> Json<serde_json::Value> {
    let is_en = state.is_english();
    match req {
        TorrentActionReq::Pause { ids } => {
            let (tx, rx) = tokio::sync::oneshot::channel();
            state
                .engine
                .send(EngineCommand::PauseMany { ids, reply: Some(tx) });
            return await_engine_action(rx, is_en).await;
        }
        TorrentActionReq::Resume { ids } => {
            let (tx, rx) = tokio::sync::oneshot::channel();
            state
                .engine
                .send(EngineCommand::ResumeMany { ids, reply: Some(tx) });
            return await_engine_action(rx, is_en).await;
        }
        TorrentActionReq::PauseAll => {
            let (tx, rx) = tokio::sync::oneshot::channel();
            state
                .engine
                .send(EngineCommand::PauseAll { reply: Some(tx) });
            return await_engine_action(rx, is_en).await;
        }
        TorrentActionReq::ResumeAll => {
            let (tx, rx) = tokio::sync::oneshot::channel();
            state
                .engine
                .send(EngineCommand::ResumeAll { reply: Some(tx) });
            return await_engine_action(rx, is_en).await;
        }
        TorrentActionReq::Reannounce { ids } => {
            let (tx, rx) = tokio::sync::oneshot::channel();
            state
                .engine
                .send(EngineCommand::ReannounceMany { ids, reply: Some(tx) });
            return await_engine_action(rx, is_en).await;
        }
        TorrentActionReq::Redownload { ids } => {
            let (tx, rx) = tokio::sync::oneshot::channel();
            state
                .engine
                .send(EngineCommand::RedownloadMany { ids, reply: Some(tx) });
            return await_engine_action(rx, is_en).await;
        }
        TorrentActionReq::Delete { ids, delete_files } => {
            let (tx, rx) = tokio::sync::oneshot::channel();
            state.engine.send(EngineCommand::DeleteMany {
                ids,
                delete_files,
                reply: Some(tx),
            });
            let timeout = if delete_files {
                std::time::Duration::from_secs(60)
            } else {
                std::time::Duration::from_secs(15)
            };
            return await_engine_action_with_timeout(rx, is_en, timeout).await;
        }
        TorrentActionReq::UpdateFiles { id, only_files } => {
            let is_en = state.is_english();
            let set: HashSet<usize> = only_files.into_iter().collect();
            if set.is_empty() {
                return Json(serde_json::json!({
                    "ok": false,
                    "error": if is_en { "No files selected" } else { "Не выбрано ни одного файла" }
                }));
            }
            let (reply_tx, reply_rx) = tokio::sync::oneshot::channel();
            state.engine.send(EngineCommand::UpdateOnlyFiles {
                id,
                only_files: set,
                reply: Some(reply_tx),
            });
            return match tokio::time::timeout(std::time::Duration::from_secs(10), reply_rx).await {
                Ok(Ok(Ok(_))) => Json(serde_json::json!({ "ok": true })),
                Ok(Ok(Err(err))) => Json(serde_json::json!({ "ok": false, "error": err })),
                Ok(Err(_)) | Err(_) => Json(serde_json::json!({
                    "ok": false,
                    "error": if is_en {
                        "Timed out applying file selection"
                    } else {
                        "Таймаут применения выбора файлов"
                    }
                })),
            };
        }
        TorrentActionReq::SetCategory { hashes, category } => {
            let to_save = if let Ok(mut s) = state.settings.write() {
                for h in hashes {
                    let entry = s.torrent_meta.entry(h).or_default();
                    entry.category = category.clone();
                }
                Some(s.clone())
            } else {
                None
            };
            if let Some(s) = to_save {
                let _ = tokio::task::spawn_blocking(move || s.save()).await;
            }
        }
        TorrentActionReq::OpenFolder { id } => {
            let is_en = state.is_english();
            let folder_opt = state.engine.snapshot.read().ok().and_then(|s| {
                s.torrents
                    .iter()
                    .find(|t| t.id == id)
                    .map(|t| PathBuf::from(&t.output_folder))
            });
            let Some(folder) = folder_opt else {
                return Json(serde_json::json!({
                    "ok": false,
                    "error": if is_en { "Torrent not found" } else { "Торрент не найден" }
                }));
            };
            let res = tokio::task::spawn_blocking(move || {
                if !folder.exists() {
                    return Err(if is_en {
                        "Download folder has not been created yet".to_string()
                    } else {
                        "Папка загрузки ещё не создана".to_string()
                    });
                }
                open::that(&folder).map_err(|e| {
                    if is_en {
                        format!("Failed to open folder: {e}")
                    } else {
                        format!("Не удалось открыть папку: {e}")
                    }
                })
            })
            .await;
            return match res {
                Ok(Ok(())) => Json(serde_json::json!({ "ok": true })),
                Ok(Err(e)) => Json(serde_json::json!({ "ok": false, "error": e })),
                Err(e) => Json(serde_json::json!({ "ok": false, "error": format!("Task error: {e}") })),
            };
        }
        TorrentActionReq::OpenFile { id, file_index } => {
            let is_en = state.is_english();
            let file_info = state.engine.snapshot.read().ok().and_then(|s| {
                let t = s.torrents.iter().find(|t| t.id == id)?;
                let f = t.files.iter().find(|f| f.index == file_index)?;
                Some((PathBuf::from(&t.output_folder), f.path.clone()))
            });
            let Some((folder, relative)) = file_info else {
                return Json(serde_json::json!({
                    "ok": false,
                    "error": if is_en { "Torrent file not found" } else { "Файл торрента не найден" }
                }));
            };
            let res = tokio::task::spawn_blocking(move || {
                let Some(safe_file) = resolve_safe_torrent_file(&folder, &relative) else {
                    return Err(if is_en {
                        "Unsafe file path".to_string()
                    } else {
                        "Небезопасный путь к файлу".to_string()
                    });
                };
                if safe_file.exists() {
                    open::that(&safe_file).map_err(|e| {
                        if is_en {
                            format!("Failed to open file: {e}")
                        } else {
                            format!("Не удалось открыть файл: {e}")
                        }
                    })
                } else if folder.exists() {
                    open::that(&folder).map_err(|e| {
                        if is_en {
                            format!("Failed to open folder: {e}")
                        } else {
                            format!("Не удалось открыть папку: {e}")
                        }
                    })
                } else {
                    Err(if is_en {
                        "File and folder have not been created yet".to_string()
                    } else {
                        "Файл и папка ещё не созданы".to_string()
                    })
                }
            })
            .await;
            return match res {
                Ok(Ok(())) => Json(serde_json::json!({ "ok": true })),
                Ok(Err(e)) => Json(serde_json::json!({ "ok": false, "error": e })),
                Err(e) => Json(serde_json::json!({ "ok": false, "error": format!("Task error: {e}") })),
            };
        }
        TorrentActionReq::OpenExternalUrl { url } => {
            let is_en = state.is_english();
            let port = state.http_port.load(Ordering::Relaxed);
            if !is_allowed_external_url(&url, port) {
                return Json(serde_json::json!({
                    "ok": false,
                    "error": if is_en {
                        "Opening external URLs is not allowed"
                    } else {
                        "Открытие внешних URL запрещено"
                    }
                }));
            }
            let res = tokio::task::spawn_blocking(move || {
                open::that(url).map_err(|e| {
                    if is_en {
                        format!("Failed to open browser: {e}")
                    } else {
                        format!("Не удалось открыть браузер: {e}")
                    }
                })
            })
            .await;
            return match res {
                Ok(Ok(())) => Json(serde_json::json!({ "ok": true })),
                Ok(Err(e)) => Json(serde_json::json!({ "ok": false, "error": e })),
                Err(e) => Json(serde_json::json!({ "ok": false, "error": format!("Task error: {e}") })),
            };
        }
    }

    Json(serde_json::json!({ "ok": true }))
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
enum CategoryOpReq {
    Add {
        name: String,
        #[serde(default)]
        default_dir: Option<String>,
    },
    Update {
        old_name: String,
        new_name: String,
        #[serde(default)]
        default_dir: Option<String>,
    },
    Remove {
        name: String,
    },
}

async fn api_categories(
    State(state): State<Arc<AppState>>,
    Json(req): Json<CategoryOpReq>,
) -> Json<serde_json::Value> {
    let is_en = state.is_english();
    let to_save = if let Ok(mut s) = state.settings.write() {
        match req {
            CategoryOpReq::Add { name, default_dir } => {
                let clean = name.trim().to_string();
                if clean.is_empty() {
                    return Json(serde_json::json!({
                        "ok": false,
                        "error": if is_en { "Category name cannot be empty" } else { "Название категории не может быть пустым" }
                    }));
                }
                if s.categories.iter().any(|c| c.eq_ignore_ascii_case(&clean)) {
                    return Json(serde_json::json!({
                        "ok": false,
                        "error": if is_en { "A category with this name already exists" } else { "Категория с таким названием уже существует" }
                    }));
                }
                s.categories.push(clean.clone());
                if let Some(dir) = default_dir {
                    let d = dir.trim().to_string();
                    if d.is_empty() {
                        s.category_dirs.remove(&clean);
                    } else {
                        s.category_dirs.insert(clean, d);
                    }
                }
            }
            CategoryOpReq::Update {
                old_name,
                new_name,
                default_dir,
            } => {
                let clean_new = new_name.trim().to_string();
                if clean_new.is_empty() {
                    return Json(serde_json::json!({
                        "ok": false,
                        "error": if is_en { "Category name cannot be empty" } else { "Название категории не может быть пустым" }
                    }));
                }
                if s.categories
                    .iter()
                    .any(|c| c != &old_name && c.eq_ignore_ascii_case(&clean_new))
                {
                    return Json(serde_json::json!({
                        "ok": false,
                        "error": if is_en { "A category with this name already exists" } else { "Категория с таким названием уже существует" }
                    }));
                }
                if let Some(slot) = s.categories.iter_mut().find(|c| **c == old_name) {
                    *slot = clean_new.clone();
                } else {
                    s.categories.push(clean_new.clone());
                }
                if clean_new != old_name {
                    for meta in s.torrent_meta.values_mut() {
                        if meta.category == old_name {
                            meta.category = clean_new.clone();
                        }
                    }
                }
                let prev_dir = s.category_dirs.remove(&old_name);
                match default_dir {
                    Some(dir) => {
                        let d = dir.trim().to_string();
                        if !d.is_empty() {
                            s.category_dirs.insert(clean_new, d);
                        }
                    }
                    None => {
                        if let Some(d) = prev_dir
                            && !d.trim().is_empty()
                        {
                            s.category_dirs.insert(clean_new, d);
                        }
                    }
                }
            }
            CategoryOpReq::Remove { name } => {
                s.categories.retain(|c| c != &name);
                s.category_dirs.remove(&name);
                for meta in s.torrent_meta.values_mut() {
                    if meta.category == name {
                        meta.category.clear();
                    }
                }
            }
        }
        s.sanitize();
        Some(s.clone())
    } else {
        None
    };
    if let Some(s) = to_save {
        let _ = tokio::task::spawn_blocking(move || s.save()).await;
    }
    Json(serde_json::json!({ "ok": true }))
}

async fn api_save_settings(
    State(state): State<Arc<AppState>>,
    Json(mut incoming): Json<Settings>,
) -> Json<serde_json::Value> {
    incoming.sanitize();

    let autostart_changed = {
        let Ok(cur) = state.settings.read() else {
            return Json(serde_json::json!({ "ok": false, "error": "Settings lock poisoned" }));
        };
        cur.start_with_windows != incoming.start_with_windows
    };

    let is_en = incoming.language == crate::settings::Language::En;
    if autostart_changed {
        let enable = incoming.start_with_windows;
        match tokio::task::spawn_blocking(move || set_windows_autostart(enable)).await {
            Ok(Ok(())) => {}
            Ok(Err(e)) => {
                return Json(serde_json::json!({
                    "ok": false,
                    "error": if is_en {
                        format!("Failed to update Windows startup: {e:#}")
                    } else {
                        format!("Не удалось обновить автозапуск Windows: {e:#}")
                    }
                }));
            }
            Err(e) => {
                return Json(serde_json::json!({
                    "ok": false,
                    "error": if is_en {
                        format!("Startup task error: {e}")
                    } else {
                        format!("Ошибка задачи автозапуска: {e}")
                    }
                }));
            }
        }
    }

    // Merge server-managed fields and compute diffs inside the write lock to avoid lost updates
    // while set_windows_autostart was running.
    let (network_changed, dir_changed, theme_changed, merged) = {
        let Ok(mut s) = state.settings.write() else {
            return Json(serde_json::json!({ "ok": false, "error": "Settings lock poisoned" }));
        };
        let net = s.listen_port_start != incoming.listen_port_start
            || s.listen_port_end != incoming.listen_port_end
            || s.enable_dht != incoming.enable_dht
            || s.enable_upnp != incoming.enable_upnp
            || s.enable_utp != incoming.enable_utp
            || s.enable_lsd != incoming.enable_lsd
            || s.ipv4_only != incoming.ipv4_only;
        let dir = s.download_dir != incoming.download_dir;
        let th = s.theme != incoming.theme;
        incoming.torrent_meta = s.torrent_meta.clone();
        incoming.recent_dirs = s.recent_dirs.clone();
        incoming.window_width = s.window_width;
        incoming.window_height = s.window_height;
        incoming.ui_sort_col = s.ui_sort_col.clone();
        incoming.ui_sort_asc = s.ui_sort_asc;
        incoming.ui_drawer_expanded = s.ui_drawer_expanded;
        incoming.ui_drawer_tab = s.ui_drawer_tab.clone();
        incoming.ui_sidebar_width = s.ui_sidebar_width;
        incoming.ui_drawer_height = s.ui_drawer_height;
        incoming.ui_hidden_cols = s.ui_hidden_cols.clone();
        incoming.categories = s.categories.clone();
        incoming.category_dirs = s.category_dirs.clone();
        *s = incoming.clone();
        (net, dir, th, incoming)
    };

    let to_save = merged.clone();
    match tokio::task::spawn_blocking(move || to_save.save()).await {
        Ok(Ok(())) => {}
        Ok(Err(e)) => {
            return Json(serde_json::json!({
                "ok": false,
                "error": if is_en {
                    format!("Failed to save settings: {e:#}")
                } else {
                    format!("Не удалось сохранить настройки: {e:#}")
                }
            }));
        }
        Err(e) => {
            return Json(serde_json::json!({
                "ok": false,
                "error": if is_en {
                    format!("Settings save task error: {e}")
                } else {
                    format!("Ошибка сохранения настроек: {e}")
                }
            }));
        }
    }

    if theme_changed {
        let _ = state
            .window_proxy
            .send_event(WindowSignal::SetTheme(merged.theme));
    }

    if network_changed {
        state.engine.send(EngineCommand::RestartSession(merged));
    } else {
        if dir_changed {
            state
                .engine
                .send(EngineCommand::UpdateDownloadDir(merged.download_dir.clone()));
        }
        state.engine.send(EngineCommand::SetRateLimits {
            download_bps: merged.effective_download_limit_bps(),
            upload_bps: merged.effective_upload_limit_bps(),
        });
    }

    Json(serde_json::json!({ "ok": true, "restarted": network_changed }))
}

#[derive(Deserialize)]
struct PreviewThemeReq {
    theme: ThemePreset,
}

async fn api_preview_theme(
    State(state): State<Arc<AppState>>,
    Json(req): Json<PreviewThemeReq>,
) -> Json<serde_json::Value> {
    let _ = state
        .window_proxy
        .send_event(WindowSignal::SetTheme(req.theme));
    Json(serde_json::json!({ "ok": true }))
}

async fn api_app_quit(State(state): State<Arc<AppState>>) -> Json<serde_json::Value> {
    let _ = state.window_proxy.send_event(WindowSignal::Quit);
    Json(serde_json::json!({ "ok": true }))
}

#[derive(Deserialize)]
struct QuickSpeedReq {
    download_limit_kib: Option<u32>,
    upload_limit_kib: Option<u32>,
    alt_speed_enabled: Option<bool>,
}

async fn api_quick_speed_limit(
    State(state): State<Arc<AppState>>,
    Json(req): Json<QuickSpeedReq>,
) -> Json<serde_json::Value> {
    let (dl, ul, to_save) = {
        let Ok(mut s) = state.settings.write() else {
            return Json(serde_json::json!({ "ok": false, "error": "Settings lock poisoned" }));
        };
        if let Some(alt) = req.alt_speed_enabled {
            s.alt_speed_enabled = alt;
        }
        if let Some(kib) = req.download_limit_kib {
            s.alt_speed_enabled = false;
            s.download_limit_kib = kib;
        }
        if let Some(kib) = req.upload_limit_kib {
            s.alt_speed_enabled = false;
            s.upload_limit_kib = kib;
        }
        (
            s.effective_download_limit_bps(),
            s.effective_upload_limit_bps(),
            s.clone(),
        )
    };
    let _ = tokio::task::spawn_blocking(move || to_save.save()).await;

    state.engine.send(EngineCommand::SetRateLimits {
        download_bps: dl,
        upload_bps: ul,
    });
    Json(serde_json::json!({ "ok": true }))
}

#[derive(Deserialize)]
struct CreateTorrentReq {
    source_path: String,
    output_path: String,
    trackers: Vec<String>,
    piece_size: Option<u64>,
    comment: String,
    private: bool,
    seed_after: bool,
}

fn localize_create_torrent_error(raw: &str, is_en: bool) -> String {
    if is_en {
        if raw.contains("Размер куска должен быть") {
            return "Piece size must be a power of two between 16 KB and 64 MB".to_string();
        }
        if raw.contains("Путь сохранения указывает на папку") {
            return "Output path points to a folder instead of a file".to_string();
        }
        if raw.contains("Файл сохранения совпадает с исходным путём") {
            return "Output .torrent path matches the source path".to_string();
        }
        if raw.contains("Нельзя сохранять .torrent внутри исходной папки") {
            return "Cannot save .torrent inside the source folder".to_string();
        }
        if raw.contains("Файл изменился") || raw.contains("Размер файла изменился") {
            return "Source file changed during hashing".to_string();
        }
        if raw.contains("Общий размер файлов изменился") {
            return "Total file size changed during hashing".to_string();
        }
    } else {
        if raw.contains("Cancelled by user") {
            return "Создание отменено пользователем".to_string();
        }
        if raw.contains("Selected directory contains no files") {
            return "Выбранная папка не содержит файлов".to_string();
        }
        if raw.contains("Total content size is 0 bytes") {
            return "Общий размер выбранных файлов равен 0 Б".to_string();
        }
        if raw.contains("Output .torrent path must include a file name") {
            return "Путь сохранения .torrent должен содержать имя файла".to_string();
        }
        if raw.contains("Directory nesting depth exceeds limit") {
            return "Превышена максимальная глубина вложенности папок".to_string();
        }
    }
    raw.to_string()
}

fn ensure_torrent_extension(out: PathBuf) -> PathBuf {
    let has_torrent_ext = out
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("torrent"));
    if has_torrent_ext {
        out
    } else {
        let mut os = out.into_os_string();
        os.push(".torrent");
        PathBuf::from(os)
    }
}

async fn api_create_torrent_start(
    State(state): State<Arc<AppState>>,
    Json(req): Json<CreateTorrentReq>,
) -> Json<serde_json::Value> {
    let is_en = state.is_english();
    let source_raw = req.source_path.trim();
    let out_raw = req.output_path.trim();
    if source_raw.is_empty() || out_raw.is_empty() {
        return Json(serde_json::json!({
            "ok": false,
            "error": if is_en {
                "Select source path and output file"
            } else {
                "Укажите исходный путь и файл сохранения"
            }
        }));
    }

    if let Some(ps) = req.piece_size
        && let Err(e) = validate_piece_size(Some(ps), 0)
    {
        return Json(serde_json::json!({
            "ok": false,
            "error": localize_create_torrent_error(&format!("{e:#}"), is_en)
        }));
    }

    let source = PathBuf::from(source_raw);
    let out = ensure_torrent_extension(PathBuf::from(out_raw));

    // Validate paths synchronously before starting the background hashing job.
    let src_chk = source.clone();
    let out_chk = out.clone();
    match tokio::task::spawn_blocking(move || validate_torrent_output_path(&src_chk, &out_chk)).await
    {
        Ok(Ok(())) => {}
        Ok(Err(e)) => {
            return Json(serde_json::json!({
                "ok": false,
                "error": localize_create_torrent_error(&format!("{e:#}"), is_en)
            }));
        }
        Err(e) => {
            return Json(serde_json::json!({ "ok": false, "error": format!("Task error: {e}") }));
        }
    }

    let prog = CreateTorrentProgress::new();
    {
        let Ok(mut job) = state.create_job.lock() else {
            return Json(serde_json::json!({ "ok": false, "error": "Job lock poisoned" }));
        };
        if job.running {
            let is_en = state.is_english();
            return Json(serde_json::json!({
                "ok": false,
                "error": if is_en {
                    "Already creating a torrent"
                } else {
                    "Создание торрента уже выполняется"
                }
            }));
        }
        job.running = true;
        job.progress = Some(prog.clone());
        job.done = false;
        job.error = None;
        job.info_hash = None;
        job.output_path = Some(out.to_string_lossy().into_owned());
        job.source_path = Some(source.to_string_lossy().into_owned());
        job.seed_after = req.seed_after;
    }

    let cfg = CreateTorrentConfig {
        source_path: source.clone(),
        output_torrent_path: out.clone(),
        trackers: req.trackers,
        piece_size: req.piece_size,
        comment: req.comment,
        private: req.private,
    };

    let job_arc = state.create_job.clone();
    let engine = state.engine.clone();

    std::thread::spawn(move || {
        // Drop-guard ensures job.running can never remain stuck at true even if create_torrent_file panics.
        struct CreateJobGuard {
            job: Arc<Mutex<CreateJobState>>,
            is_en: bool,
            finished: bool,
        }
        impl Drop for CreateJobGuard {
            fn drop(&mut self) {
                if !self.finished
                    && let Ok(mut j) = self.job.lock()
                {
                    j.running = false;
                    j.done = true;
                    if j.error.is_none() {
                        j.error = Some(if self.is_en {
                            "Unexpected error in .torrent creation thread".to_string()
                        } else {
                            "Неожиданная остановка потока создания .torrent".to_string()
                        });
                    }
                }
            }
        }
        let mut guard = CreateJobGuard {
            job: job_arc.clone(),
            is_en,
            finished: false,
        };

        let res = create_torrent_file(&cfg, &prog);
        match res {
            Ok(ih) => {
                if cfg.output_torrent_path.exists() {
                    let seed = job_arc.lock().map(|j| j.seed_after).unwrap_or(false);
                    if seed && let Ok(bytes) = std::fs::read(&out) {
                        let seed_folder = seed_output_folder_for_source(&source);
                        let name = source
                            .file_name()
                            .map(|s| s.to_string_lossy().into_owned())
                            .unwrap_or_else(|| "Seed".to_string());
                        engine.send(EngineCommand::AddTorrentBytes {
                            bytes,
                            output_folder: seed_folder,
                            only_files: None,
                            paused: false,
                            overwrite: true,
                            display_name: name,
                            category: String::new(),
                            comment: cfg.comment.clone(),
                            created_by: concat!("MqTorrent ", env!("CARGO_PKG_VERSION")).to_string(),
                            recent_dir: None,
                            is_private: cfg.private,
                            reply: None,
                        });
                    }
                }
                engine.push_log_bi(
                    LogLevel::Success,
                    format!(
                        "Создан .torrent ({}): {}",
                        &ih[..12.min(ih.len())],
                        out.display()
                    ),
                    format!(
                        "Created .torrent ({}): {}",
                        &ih[..12.min(ih.len())],
                        out.display()
                    ),
                );
                if let Ok(mut j) = job_arc.lock() {
                    j.running = false;
                    j.done = true;
                    j.info_hash = Some(ih);
                }
                guard.finished = true;
            }
            Err(e) => {
                let raw_err = format!("{e:#}");
                let err_ru = localize_create_torrent_error(&raw_err, false);
                let err_en = localize_create_torrent_error(&raw_err, true);
                engine.push_log_bi(
                    LogLevel::Error,
                    format!("Создание .torrent: {err_ru}"),
                    format!("Create .torrent: {err_en}"),
                );
                if let Ok(mut j) = job_arc.lock() {
                    j.running = false;
                    j.done = true;
                    j.error = Some(if is_en { err_en } else { err_ru });
                }
                guard.finished = true;
            }
        }
    });

    Json(serde_json::json!({ "ok": true }))
}

async fn api_create_torrent_status(State(state): State<Arc<AppState>>) -> Json<serde_json::Value> {
    let Ok(job) = state.create_job.lock() else {
        return Json(serde_json::json!({
            "running": false,
            "done": true,
            "fraction": 0.0,
            "error": "Job lock poisoned",
        }));
    };
    let fraction = job.progress.as_ref().map(|p| p.fraction()).unwrap_or(0.0);
    Json(serde_json::json!({
        "running": job.running,
        "done": job.done,
        "fraction": if job.done && job.error.is_none() { 1.0 } else { fraction },
        "error": job.error,
        "info_hash": job.info_hash,
        "output_path": job.output_path,
    }))
}

async fn api_create_torrent_cancel(State(state): State<Arc<AppState>>) -> Json<serde_json::Value> {
    if let Ok(job) = state.create_job.lock()
        && let Some(ref p) = job.progress
    {
        p.cancelled.store(true, Ordering::Relaxed);
    }
    Json(serde_json::json!({ "ok": true }))
}

async fn api_system_associate() -> Json<serde_json::Value> {
    match tokio::task::spawn_blocking(register_windows_associations).await {
        Ok(Ok(())) => Json(serde_json::json!({ "ok": true })),
        Ok(Err(e)) => Json(serde_json::json!({ "ok": false, "error": format!("{e:#}") })),
        Err(e) => Json(serde_json::json!({ "ok": false, "error": format!("Task error: {e}") })),
    }
}

async fn api_system_unassociate() -> Json<serde_json::Value> {
    match tokio::task::spawn_blocking(unregister_windows_associations).await {
        Ok(Ok(())) => Json(serde_json::json!({ "ok": true })),
        Ok(Err(e)) => Json(serde_json::json!({ "ok": false, "error": format!("{e:#}") })),
        Err(e) => Json(serde_json::json!({ "ok": false, "error": format!("Task error: {e}") })),
    }
}

#[derive(Deserialize)]
struct UiPrefsReq {
    sort_col: Option<String>,
    sort_asc: Option<bool>,
    drawer_expanded: Option<bool>,
    drawer_tab: Option<String>,
    sidebar_width: Option<u32>,
    drawer_height: Option<u32>,
    hidden_cols: Option<Vec<String>>,
}

async fn api_save_ui_prefs(
    State(state): State<Arc<AppState>>,
    Json(req): Json<UiPrefsReq>,
) -> Json<serde_json::Value> {
    let to_save = if let Ok(mut s) = state.settings.write() {
        if let Some(c) = req.sort_col {
            s.ui_sort_col = c;
        }
        if let Some(a) = req.sort_asc {
            s.ui_sort_asc = a;
        }
        if let Some(e) = req.drawer_expanded {
            s.ui_drawer_expanded = e;
        }
        if let Some(t) = req.drawer_tab {
            s.ui_drawer_tab = t;
        }
        if req.sidebar_width.is_some() {
            s.ui_sidebar_width = req.sidebar_width;
        }
        if req.drawer_height.is_some() {
            s.ui_drawer_height = req.drawer_height;
        }
        if let Some(cols) = req.hidden_cols {
            s.ui_hidden_cols = cols;
        }
        s.sanitize();
        Some(s.clone())
    } else {
        None
    };
    if let Some(s) = to_save {
        let _ = tokio::task::spawn_blocking(move || s.save()).await;
    }
    Json(serde_json::json!({ "ok": true }))
}

async fn api_system_open_data(State(state): State<Arc<AppState>>) -> Json<serde_json::Value> {
    let is_en = state.is_english();
    let res = tokio::task::spawn_blocking(move || {
        let dir = Settings::data_dir();
        let _ = std::fs::create_dir_all(&dir);
        open::that(&dir).map_err(|e| {
            if is_en {
                format!("Failed to open data folder: {e}")
            } else {
                format!("Не удалось открыть папку данных: {e}")
            }
        })
    })
    .await;
    match res {
        Ok(Ok(())) => Json(serde_json::json!({ "ok": true })),
        Ok(Err(e)) => Json(serde_json::json!({ "ok": false, "error": e })),
        Err(e) => Json(serde_json::json!({ "ok": false, "error": format!("Task error: {e}") })),
    }
}

async fn api_clear_logs(State(state): State<Arc<AppState>>) -> Json<serde_json::Value> {
    state.engine.send(EngineCommand::ClearLogs);
    Json(serde_json::json!({ "ok": true }))
}

// ---------------------------------------------------------------------------
// Live HTTP/1.1 Range Streaming (206 Partial Content + seeking via librqbit!)
// ---------------------------------------------------------------------------

fn sanitize_stream_mime(raw: &str) -> &str {
    // Allow only passive media/raster MIME types so untrusted torrent files (HTML/SVG/XML/JS)
    // can never execute scripts in our UI origin.
    let base = raw.split(';').next().unwrap_or("").trim();
    let lower = base.to_ascii_lowercase();
    if lower.starts_with("video/")
        || lower.starts_with("audio/")
        || matches!(
            lower.as_str(),
            "image/png" | "image/jpeg" | "image/gif" | "image/webp" | "image/bmp" | "image/avif"
        )
    {
        base
    } else {
        "application/octet-stream"
    }
}

async fn api_stream_file(
    State(state): State<Arc<AppState>>,
    AxumPath((tid, fidx, _fname)): AxumPath<(usize, usize, String)>,
    headers: HeaderMap,
) -> Response {
    let Some(api) = state.engine.get_api() else {
        return (StatusCode::SERVICE_UNAVAILABLE, "Engine not ready").into_response();
    };

    let raw_mime = api
        .torrent_file_mime_type(TorrentIdOrHash::Id(tid), fidx)
        .unwrap_or("application/octet-stream");
    let mime = sanitize_stream_mime(raw_mime);

    let Ok(mut file_stream) = api.api_stream(TorrentIdOrHash::Id(tid), fidx).await else {
        return (StatusCode::NOT_FOUND, "Stream unavailable").into_response();
    };

    let total_len = file_stream.len();
    let range_hdr = headers
        .get(header::RANGE)
        .and_then(|v| v.to_str().ok());

    let (status, start, end) = if let Some(rh) = range_hdr {
        if let Some((s, e)) = parse_byte_range(rh, total_len) {
            (StatusCode::PARTIAL_CONTENT, s, e)
        } else {
            return Response::builder()
                .status(StatusCode::RANGE_NOT_SATISFIABLE)
                .header(header::CONTENT_RANGE, format!("bytes */{total_len}"))
                .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
                .header(
                    header::CONTENT_SECURITY_POLICY,
                    "sandbox; default-src 'none'; media-src 'self'",
                )
                .body(Body::empty())
                .unwrap_or_else(|_| StatusCode::RANGE_NOT_SATISFIABLE.into_response());
        }
    } else {
        (StatusCode::OK, 0, total_len.saturating_sub(1))
    };

    let content_len = if total_len == 0 { 0 } else { end - start + 1 };

    if start > 0 && file_stream.seek(SeekFrom::Start(start)).await.is_err() {
        return (StatusCode::INTERNAL_SERVER_ERROR, "Seek failed").into_response();
    }

    let limited = file_stream.take(content_len);
    let body = Body::from_stream(ReaderStream::with_capacity(limited, 64 * 1024));

    let mut builder = Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, mime)
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
        .header(
            header::CONTENT_SECURITY_POLICY,
            "sandbox; default-src 'none'; media-src 'self'",
        )
        .header(header::ACCEPT_RANGES, "bytes")
        .header(header::CONTENT_LENGTH, content_len.to_string());

    if status == StatusCode::PARTIAL_CONTENT {
        builder = builder.header(
            header::CONTENT_RANGE,
            format!("bytes {start}-{end}/{total_len}"),
        );
    }

    builder
        .body(body)
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

fn parse_byte_range(header: &str, total: u64) -> Option<(u64, u64)> {
    if total == 0 {
        return None;
    }
    let trimmed = header.trim();
    if trimmed.len() < 6 || !trimmed[..6].eq_ignore_ascii_case("bytes=") {
        return None;
    }
    let spec = trimmed[6..].split(',').next()?.trim();
    let (start_s, end_s) = spec.split_once('-')?;
    if start_s.is_empty() {
        let suffix: u64 = end_s.parse().ok()?;
        if suffix == 0 {
            return None;
        }
        return Some((total.saturating_sub(suffix), total - 1));
    }
    let start: u64 = start_s.parse().ok()?;
    if start >= total {
        return None;
    }
    let end = if end_s.is_empty() {
        total - 1
    } else {
        end_s.parse::<u64>().ok()?.min(total - 1)
    };
    if start > end {
        return None;
    }
    Some((start, end))
}

fn decode_base32_sha1_to_hex(s: &str) -> Option<String> {
    if s.len() != 32 {
        return None;
    }
    let mut bytes = [0u8; 20];
    let mut bit_buf: u32 = 0;
    let mut bit_len: u32 = 0;
    let mut out_idx = 0usize;
    for b in s.bytes() {
        let val = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a',
            b'2'..=b'7' => b - b'2' + 26,
            _ => return None,
        } as u32;
        bit_buf = (bit_buf << 5) | val;
        bit_len += 5;
        if bit_len >= 8 {
            bit_len -= 8;
            bytes[out_idx] = ((bit_buf >> bit_len) & 0xff) as u8;
            out_idx += 1;
        }
    }
    Some(hex::encode(bytes))
}

pub(crate) fn normalize_torrent_uri(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("magnet:") {
        // Require a valid BTv1 info-hash and lowercase scheme so librqbit accepts MAGNET: URIs.
        extract_info_hash(trimmed)?;
        let rest = &trimmed["magnet:".len()..];
        return Some(format!("magnet:{rest}"));
    }
    if lower.starts_with("http://") || lower.starts_with("https://") {
        let (scheme, after_scheme) = trimmed.split_once("://")?;
        let host = after_scheme
            .split(['/', '?', '#'])
            .next()
            .unwrap_or_default();
        if host.is_empty() || host.chars().any(char::is_whitespace) {
            return None;
        }
        return Some(format!("{}://{after_scheme}", scheme.to_ascii_lowercase()));
    }
    if lower.len() == 40 && lower.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Some(format!("magnet:?xt=urn:btih:{lower}"));
    }
    if let Some(hex_hash) = decode_base32_sha1_to_hex(&lower) {
        return Some(format!("magnet:?xt=urn:btih:{hex_hash}"));
    }
    None
}

pub(crate) fn extract_info_hash(uri: &str) -> Option<String> {
    let lower = uri.trim().to_ascii_lowercase();
    if lower.len() == 40 && lower.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Some(lower);
    }
    if let Some(hex_hash) = decode_base32_sha1_to_hex(&lower) {
        return Some(hex_hash);
    }
    if let Some(pos) = lower.find("urn:btih:") {
        let rest = &lower[pos + 9..];
        let end = rest.find('&').unwrap_or(rest.len());
        let h = &rest[..end];
        if h.len() == 40 && h.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Some(h.to_string());
        }
        if let Some(hex_hash) = decode_base32_sha1_to_hex(h) {
            return Some(hex_hash);
        }
    }
    None
}

fn seed_output_folder_for_source(source: &std::path::Path) -> Option<String> {
    // For a multi-file directory torrent, librqbit expects output_folder to be
    // the directory itself (file paths inside info.files are relative to it).
    // For a single-file torrent, output_folder must be the parent directory.
    if source.is_dir() {
        Some(source.to_string_lossy().into_owned())
    } else {
        source
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map(|p| p.to_string_lossy().into_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn test_sanitize_folder_name_edge_cases() {
        assert_eq!(sanitize_folder_name("Movie: 2026 <HD>?.mkv", true), "Movie_ 2026 _HD__");
        assert_eq!(sanitize_folder_name("CON", false), "CON_");
        assert_eq!(sanitize_folder_name("CON.release", false), "CON_.release");
        assert_eq!(sanitize_folder_name("aux.2026.1080p", true), "aux_.2026");
        assert_eq!(sanitize_folder_name("Folder...", false), "Folder");
        assert_eq!(sanitize_folder_name("..", false), "");
        assert_eq!(sanitize_folder_name("Game.v1.2.3", false), "Game.v1.2.3");
    }

    #[test]
    fn test_extract_magnet_dn_ignores_cdn_param() {
        let uri = "magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567&cdn=1&dn=Ubuntu+24.04%20LTS&tr=udp://a";
        assert_eq!(extract_magnet_dn(uri).as_deref(), Some("Ubuntu 24.04 LTS"));
        let dn_first = "magnet:?dn=%D0%A4%D0%B8%D0%BB%D1%8C%D0%BC&xt=urn:btih:0123456789abcdef0123456789abcdef01234567";
        assert_eq!(extract_magnet_dn(dn_first).as_deref(), Some("Фильм"));
    }

    #[test]
    fn test_extract_and_normalize_hex_and_base32_hashes() {
        let hex_h = "0123456789abcdef0123456789abcdef01234567";
        assert_eq!(extract_info_hash(hex_h).as_deref(), Some(hex_h));
        assert_eq!(
            normalize_torrent_uri(hex_h).as_deref(),
            Some("magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567")
        );
        // Base32 of 20 zero bytes is 32 'A's
        let b32_zero = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA";
        let hex_zero = "0000000000000000000000000000000000000000";
        assert_eq!(extract_info_hash(b32_zero).as_deref(), Some(hex_zero));
        assert_eq!(
            extract_info_hash(&format!("magnet:?xt=urn:btih:{b32_zero}&dn=Test")).as_deref(),
            Some(hex_zero)
        );
        assert_eq!(normalize_torrent_uri("not a valid link"), None);
    }

    #[test]
    fn test_parse_byte_range_cases() {
        assert_eq!(parse_byte_range("bytes=0-99", 1000), Some((0, 99)));
        assert_eq!(parse_byte_range("BYTES=0-99", 1000), Some((0, 99)));
        assert_eq!(parse_byte_range("bytes=500-", 1000), Some((500, 999)));
        assert_eq!(parse_byte_range("bytes=-100", 1000), Some((900, 999)));
        assert_eq!(parse_byte_range("bytes=-0", 1000), None);
        assert_eq!(parse_byte_range("bytes=900-5000", 1000), Some((900, 999)));
        assert_eq!(parse_byte_range("bytes=1000-1005", 1000), None);
        assert_eq!(parse_byte_range("bytes=50-10", 1000), None);
    }

    #[test]
    fn test_normalize_torrent_uri_rejects_malformed() {
        assert_eq!(normalize_torrent_uri("magnet:"), None);
        assert_eq!(normalize_torrent_uri("magnet:?dn=NoHash"), None);
        assert_eq!(normalize_torrent_uri("http://"), None);
        assert_eq!(normalize_torrent_uri("https://"), None);
        assert_eq!(normalize_torrent_uri("https://bad host/a.torrent"), None);
        assert!(normalize_torrent_uri("https://example.org/file.torrent").is_some());
    }

    #[test]
    fn test_staged_torrents_fifo_eviction_preserves_recent() {
        let mut staged = StagedTorrents::default();
        let dummy_meta = ParsedTorrentMeta {
            name: "t".to_string(),
            info_hash: "0".repeat(40),
            total_size: 1,
            padded_total_size: 1,
            piece_length: 16384,
            comment: String::new(),
            created_by: String::new(),
            private: false,
            is_multi_file: false,
            trackers: Vec::new(),
            files: Vec::new(),
        };
        for i in 0..(MAX_STAGED_TORRENTS + 10) {
            staged.insert(
                format!("tok_{i}"),
                CachedTorrentFile {
                    bytes: vec![i as u8],
                    meta: dummy_meta.clone(),
                },
            );
        }
        assert_eq!(staged.map.len(), MAX_STAGED_TORRENTS);
        assert!(staged.get_clone("tok_0").is_none());
        assert!(staged.get_clone("tok_9").is_none());
        assert!(staged.get_clone("tok_10").is_some());
        assert!(staged.get_clone(&format!("tok_{}", MAX_STAGED_TORRENTS + 9)).is_some());
    }

    #[test]
    fn test_seed_output_folder_for_dir_and_file() {
        let tmp = std::env::temp_dir().join(format!("mqtorrent_seed_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let file = tmp.join("movie.mkv");
        std::fs::write(&file, b"data").unwrap();

        assert_eq!(
            seed_output_folder_for_source(&tmp).as_deref(),
            Some(tmp.to_string_lossy().as_ref())
        );
        assert_eq!(
            seed_output_folder_for_source(&file).as_deref(),
            Some(tmp.to_string_lossy().as_ref())
        );

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_resolve_target_folder_no_double_nesting() {
        let p = resolve_target_folder(
            Some("C:\\Downloads\\MyAlbum".to_string()),
            Path::new("C:\\Downloads"),
            "MyAlbum",
            false,
            true,
        );
        assert_eq!(p.as_deref(), Some("C:\\Downloads\\MyAlbum"));
    }

    #[test]
    fn test_ensure_torrent_extension_handles_dots_and_case() {
        assert_eq!(
            ensure_torrent_extension(PathBuf::from("C:\\out\\Ubuntu.24.04")),
            PathBuf::from("C:\\out\\Ubuntu.24.04.torrent")
        );
        assert_eq!(
            ensure_torrent_extension(PathBuf::from("C:\\out\\movie.mkv")),
            PathBuf::from("C:\\out\\movie.mkv.torrent")
        );
        assert_eq!(
            ensure_torrent_extension(PathBuf::from("C:\\out\\already.TORRENT")),
            PathBuf::from("C:\\out\\already.TORRENT")
        );
    }

    #[test]
    fn test_http_security_and_safe_open_guards() {
        assert!(is_allowed_host("127.0.0.1:51234", 51234));
        assert!(is_allowed_host("localhost:51234", 51234));
        assert!(!is_allowed_host("evil.com:51234", 51234));
        assert!(!is_allowed_host("127.0.0.1:9999", 51234));

        assert!(is_allowed_origin("http://127.0.0.1:51234", 51234));
        assert!(!is_allowed_origin("https://evil.com", 51234));
        assert!(!is_allowed_origin("null", 51234));

        assert!(is_allowed_external_url(
            "http://127.0.0.1:51234/stream/0/0/movie.mp4",
            51234
        ));
        assert!(!is_allowed_external_url("file:///C:/Windows/notepad.exe", 51234));
        assert!(!is_allowed_external_url("https://example.com/payload.exe", 51234));
        assert!(!is_allowed_external_url(
            "http://127.0.0.1:51234/api/state",
            51234
        ));

        let base = Path::new("C:\\Downloads\\Movie");
        assert!(resolve_safe_torrent_file(base, "..\\secret.txt").is_none());
        assert!(resolve_safe_torrent_file(base, "sub\\..\\..\\evil.exe").is_none());
        assert!(resolve_safe_torrent_file(base, "C:\\Windows\\win.ini").is_none());
        assert!(resolve_safe_torrent_file(base, "sub\\video.mkv").is_some());
    }

    #[test]
    fn test_sanitize_stream_mime_blocks_active_content_and_uppercase_schemes() {
        assert_eq!(sanitize_stream_mime("video/mp4"), "video/mp4");
        assert_eq!(sanitize_stream_mime("audio/mpeg"), "audio/mpeg");
        assert_eq!(sanitize_stream_mime("image/png"), "image/png");
        assert_eq!(sanitize_stream_mime("text/html; charset=utf-8"), "application/octet-stream");
        assert_eq!(sanitize_stream_mime("image/svg+xml"), "application/octet-stream");
        assert_eq!(sanitize_stream_mime("application/xhtml+xml"), "application/octet-stream");
        assert_eq!(sanitize_stream_mime("application/javascript"), "application/octet-stream");

        assert_eq!(
            normalize_torrent_uri("MAGNET:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567")
                .as_deref(),
            Some("magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567")
        );
        assert_eq!(
            normalize_torrent_uri("HTTPS://Example.org/File.torrent").as_deref(),
            Some("https://Example.org/File.torrent")
        );
    }
}
