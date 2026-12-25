use crate::port_forward;
use crate::settings::{Settings, TorrentUserMeta};
use crate::system::{drive_label, get_disk_space, is_media_file};
use chrono::{DateTime, Local, Utc};
use librqbit::api::{Api, TorrentIdOrHash};
use librqbit::dht::DhtPersistenceConfig;
use librqbit::limits::LimitsConfig;
use librqbit::storage::filesystem::FilesystemStorageFactory;
use librqbit::storage::{BoxStorageFactory, StorageFactory, StorageFactoryExt, TorrentStorage};
use librqbit::{
    AddTorrent, AddTorrentOptions, AddTorrentResponse, ConnectionOptions, DhtSessionConfig,
    ListenerMode, ListenerOptions, ManagedTorrent, ManagedTorrentShared,
    PeerConnectionOptions, Session, SessionOptions, SessionPersistenceConfig, TorrentMetadata,
    TorrentStatsState,
};
use serde::Serialize;
use std::any::TypeId;
use std::collections::{HashMap, HashSet, VecDeque};
use std::io::IoSlice;
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr};
use std::num::{NonZeroU32, NonZeroUsize};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, RwLock, Weak};
use std::time::{Duration, Instant};
use tokio::sync::{Notify, mpsc, oneshot};

const PUBLIC_FALLBACK_TRACKERS: &[&str] = &[
    "udp://tracker.opentrackr.org:1337/announce",
    "http://tracker.opentrackr.org:1337/announce",
    "udp://open.demonii.com:1337/announce",
    "udp://open.stealth.si:80/announce",
    "udp://tracker.torrent.eu.org:451/announce",
    "udp://explodie.org:6969/announce",
    "https://tracker.tamersunion.org:443/announce",
    "udp://tracker.dler.org:6969/announce",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TorrentDisplayState {
    Initializing,
    Downloading,
    Seeding,
    Paused,
    Completed,
    Missing,
    Error,
}

#[derive(Debug, Clone, Serialize)]
pub struct FileEntryView {
    pub index: usize,
    pub path: String,
    pub size: u64,
    pub downloaded: u64,
    pub included: bool,
    pub is_media: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct PeerEntryView {
    pub address: String,
    pub state: String,
    pub conn_kind: String,
    pub client_name: String,
    pub downloaded: u64,
    pub uploaded: u64,
    pub pieces: u32,
    pub errors: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct TorrentView {
    pub id: usize,
    pub info_hash: String,
    pub name: String,
    pub state: TorrentDisplayState,
    pub error_message: Option<String>,
    pub total_bytes: u64,
    pub downloaded_bytes: u64,
    pub uploaded_bytes: u64,
    pub progress: f32,
    pub finished: bool,
    pub download_speed_bps: f64,
    pub upload_speed_bps: f64,
    pub eta_secs: Option<u64>,
    pub ratio: f64,
    pub peers_live: u32,
    pub peers_seeders: u32,
    pub peers_connecting: u32,
    pub peers_seen: u32,
    pub total_pieces: u32,
    pub output_folder: String,
    pub trackers: Vec<String>,
    pub files: Vec<FileEntryView>,
    pub magnet_uri: String,
    pub primary_media_file: Option<(usize, String)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LogLevel {
    Info,
    Success,
    Warn,
    Error,
}

#[derive(Debug, Clone, Serialize)]
pub struct LogEntry {
    pub timestamp: String,
    pub level: LogLevel,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_en: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct SelectedTorrentDetails {
    pub torrent_id: Option<usize>,
    pub peers: Vec<PeerEntryView>,
    pub piece_bins: Vec<f32>,
    pub total_pieces: u32,
    pub have_pieces: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct EngineSnapshot {
    pub ready: bool,
    pub startup_error: Option<String>,
    pub torrents: Vec<TorrentView>,
    pub total_download_bps: f64,
    pub total_upload_bps: f64,
    pub session_downloaded: u64,
    pub session_uploaded: u64,
    pub dht_enabled: bool,
    pub dht_nodes: usize,
    pub listen_port: Option<u16>,
    pub port_forwarded: Option<bool>,
    pub port_behind_cgnat: bool,
    pub external_ip: Option<String>,
    pub port_forward_status: String,
    pub port_forward_status_en: String,
    pub uptime_secs: u64,
    pub total_live_peers: u32,
    pub disk_free_bytes: u64,
    pub disk_total_bytes: u64,
    pub disk_label: String,
    pub speed_history: VecDeque<(f64, f64)>,
    pub logs: VecDeque<LogEntry>,
    pub log_seq: u64,
}

impl Default for EngineSnapshot {
    fn default() -> Self {
        Self {
            ready: false,
            startup_error: None,
            torrents: Vec::new(),
            total_download_bps: 0.0,
            total_upload_bps: 0.0,
            session_downloaded: 0,
            session_uploaded: 0,
            dht_enabled: true,
            dht_nodes: 0,
            listen_port: None,
            port_forwarded: None,
            port_behind_cgnat: false,
            external_ip: None,
            port_forward_status: String::new(),
            port_forward_status_en: String::new(),
            uptime_secs: 0,
            total_live_peers: 0,
            disk_free_bytes: 0,
            disk_total_bytes: 0,
            disk_label: "C:".to_string(),
            speed_history: VecDeque::with_capacity(185),
            logs: VecDeque::with_capacity(512),
            log_seq: 0,
        }
    }
}

#[derive(Debug, Clone)]
pub enum AddTorrentOutcome {
    Added {
        id: usize,
        name: String,
        info_hash: String,
    },
    AlreadyManaged {
        id: usize,
        name: String,
    },
}

pub enum EngineCommand {
    AddTorrentBytes {
        bytes: Vec<u8>,
        output_folder: Option<String>,
        only_files: Option<Vec<usize>>,
        paused: bool,
        overwrite: bool,
        display_name: String,
        category: String,
        comment: String,
        created_by: String,
        recent_dir: Option<String>,
        is_private: bool,
        reply: Option<oneshot::Sender<Result<AddTorrentOutcome, String>>>,
    },
    AddMagnetOrUrl {
        uri: String,
        base_folder: Option<String>,
        create_subfolder: bool,
        paused: bool,
        overwrite: bool,
        category: String,
    },
    PauseMany {
        ids: Vec<usize>,
        reply: Option<oneshot::Sender<Result<(), String>>>,
    },
    ResumeMany {
        ids: Vec<usize>,
        reply: Option<oneshot::Sender<Result<(), String>>>,
    },
    PauseAll {
        reply: Option<oneshot::Sender<Result<(), String>>>,
    },
    ResumeAll {
        reply: Option<oneshot::Sender<Result<(), String>>>,
    },
    ReannounceMany {
        ids: Vec<usize>,
        reply: Option<oneshot::Sender<Result<(), String>>>,
    },
    RedownloadMany {
        ids: Vec<usize>,
        reply: Option<oneshot::Sender<Result<(), String>>>,
    },
    DeleteMany {
        ids: Vec<usize>,
        delete_files: bool,
        reply: Option<oneshot::Sender<Result<(), String>>>,
    },
    UpdateOnlyFiles {
        id: usize,
        only_files: HashSet<usize>,
        reply: Option<oneshot::Sender<Result<usize, String>>>,
    },
    SetRateLimits {
        download_bps: Option<u32>,
        upload_bps: Option<u32>,
    },
    UpdateDownloadDir(PathBuf),
    RestartSession(Settings),
    ClearLogs,
    Shutdown(Option<oneshot::Sender<()>>),
}

#[derive(Clone)]
pub struct TorrentEngine {
    pub snapshot: Arc<RwLock<EngineSnapshot>>,
    pub api_slot: Arc<RwLock<Option<Api>>>,
    pending_toasts: Arc<Mutex<VecDeque<(String, String)>>>,
    cmd_tx: mpsc::UnboundedSender<EngineCommand>,
}

impl TorrentEngine {
    pub fn spawn_on(handle: &tokio::runtime::Handle, settings: Arc<RwLock<Settings>>) -> Self {
        let snapshot = Arc::new(RwLock::new(EngineSnapshot::default()));
        let api_slot = Arc::new(RwLock::new(None));
        let pending_toasts = Arc::new(Mutex::new(VecDeque::new()));
        let (cmd_tx, cmd_rx) = mpsc::unbounded_channel();

        let snap_clone = snapshot.clone();
        let api_clone = api_slot.clone();
        let toasts_clone = pending_toasts.clone();

        handle.spawn(async move {
            engine_loop(settings, cmd_rx, snap_clone, api_clone, toasts_clone).await;
        });

        Self {
            snapshot,
            api_slot,
            pending_toasts,
            cmd_tx,
        }
    }

    pub fn send(&self, cmd: EngineCommand) {
        let _ = self.cmd_tx.send(cmd);
    }

    pub fn drain_toasts(&self) -> Vec<(String, String)> {
        let mut out = Vec::new();
        if let Ok(mut q) = self.pending_toasts.lock() {
            while let Some(item) = q.pop_front() {
                out.push(item);
            }
        }
        out
    }

    pub fn get_api(&self) -> Option<Api> {
        self.api_slot.read().ok().and_then(|g| g.clone())
    }

    pub fn fetch_selected_details(
        &self,
        sel_id: usize,
        want_peers: bool,
        want_pieces: bool,
    ) -> SelectedTorrentDetails {
        let mut details = SelectedTorrentDetails {
            torrent_id: Some(sel_id),
            ..Default::default()
        };
        let Some(api) = self.get_api() else {
            return details;
        };

        if want_peers
            && let Ok(peer_snap) =
                api.api_peer_stats(TorrentIdOrHash::Id(sel_id), Default::default())
        {
            let mut peers: Vec<PeerEntryView> = peer_snap
                .peers
                .into_iter()
                .map(|(addr, p)| PeerEntryView {
                    address: addr,
                    state: p.state.to_string(),
                    conn_kind: p
                        .conn_kind
                        .map(|k| format!("{k:?}"))
                        .unwrap_or_else(|| "—".to_string()),
                    client_name: p.client_name.unwrap_or_else(|| "—".to_string()),
                    downloaded: p.counters.fetched_bytes,
                    uploaded: p.counters.uploaded_bytes,
                    pieces: p.counters.downloaded_and_checked_pieces,
                    errors: p.counters.errors,
                })
                .collect();
            peers.sort_by(|a, b| {
                (b.downloaded.saturating_add(b.uploaded))
                    .cmp(&(a.downloaded.saturating_add(a.uploaded)))
                    .then_with(|| a.address.cmp(&b.address))
            });
            details.peers = peers;
        }

        if want_pieces
            && let Ok((bf, total_pieces)) = api.api_dump_haves(TorrentIdOrHash::Id(sel_id))
        {
            let len = total_pieces as usize;
            let actual_len = len.min(bf.len());
            let have_pieces = bf[..actual_len].count_ones() as u32;
            let bin_count = actual_len.min(320);
            let mut bins = Vec::with_capacity(bin_count);
            if bin_count > 0 {
                for i in 0..bin_count {
                    let start = i * actual_len / bin_count;
                    let end = ((i + 1) * actual_len / bin_count)
                        .max(start + 1)
                        .min(actual_len);
                    let ones = bf[start..end].count_ones();
                    bins.push(ones as f32 / (end - start) as f32);
                }
            }
            details.piece_bins = bins;
            details.total_pieces = total_pieces;
            details.have_pieces = have_pieces;
        }

        details
    }

    pub fn push_log_bi(
        &self,
        level: LogLevel,
        message_ru: impl Into<String>,
        message_en: impl Into<String>,
    ) {
        push_log_bi_locked(&self.snapshot, level, message_ru.into(), message_en.into());
    }
}

fn is_en_settings(settings_lock: &Arc<RwLock<Settings>>) -> bool {
    settings_lock
        .read()
        .map(|s| s.language == crate::settings::Language::En)
        .unwrap_or(false)
}

fn push_toast_locked(toasts: &Arc<Mutex<VecDeque<(String, String)>>>, msg: String, level: &str) {
    if let Ok(mut q) = toasts.lock() {
        if q.len() >= 32 {
            q.pop_front();
        }
        q.push_back((msg, level.to_string()));
    }
}

fn push_log_bi_locked(
    snapshot: &Arc<RwLock<EngineSnapshot>>,
    level: LogLevel,
    message: String,
    message_en: String,
) {
    if let Ok(mut s) = snapshot.write() {
        if s.logs.len() >= 500 {
            s.logs.pop_front();
        }
        let now: DateTime<Local> = Local::now();
        s.logs.push_back(LogEntry {
            timestamp: now.format("%H:%M:%S").to_string(),
            level,
            message,
            message_en: Some(message_en),
        });
        s.log_seq = s.log_seq.wrapping_add(1);
    }
}

const MAX_PORT_BIND_ATTEMPTS: usize = 64;
const MAGNET_RESOLVE_TIMEOUT: Duration = Duration::from_secs(120);

#[derive(Clone, Default)]
struct SessionCancel {
    inner: Arc<(AtomicBool, Notify)>,
}

impl SessionCancel {
    fn new() -> Self {
        Self::default()
    }

    fn cancel(&self) {
        self.inner.0.store(true, Ordering::Release);
        self.inner.1.notify_waiters();
    }

    fn is_cancelled(&self) -> bool {
        self.inner.0.load(Ordering::Acquire)
    }

    async fn cancelled(&self) {
        let notified = self.inner.1.notified();
        if self.is_cancelled() {
            return;
        }
        notified.await;
    }
}

fn fallback_trackers_for(auto_public_trackers: bool, is_private: bool) -> Option<Vec<String>> {
    // Strictly respect BEP 27: never append public trackers to private torrents.
    // Also avoids librqbit 9.1.0's SessionOptions::trackers bug where single-tracker
    // private torrents still inherit session-level trackers.
    if auto_public_trackers && !is_private {
        Some(
            PUBLIC_FALLBACK_TRACKERS
                .iter()
                .map(|u| (*u).to_string())
                .collect(),
        )
    } else {
        None
    }
}

fn is_port_bind_error(err: &anyhow::Error) -> bool {
    let full_msg = format!("{err:#}").to_ascii_lowercase();
    let has_socket_context = full_msg.contains("listener")
        || full_msg.contains("bind")
        || full_msg.contains("socket")
        || full_msg.contains("port")
        || full_msg.contains("tcp")
        || full_msg.contains("udp")
        || full_msg.contains("address already in use")
        || full_msg.contains("only one usage of each socket address");

    for cause in err.chain() {
        if let Some(io_err) = cause.downcast_ref::<std::io::Error>() {
            match io_err.kind() {
                std::io::ErrorKind::AddrInUse | std::io::ErrorKind::AddrNotAvailable => {
                    return true;
                }
                // Only treat PermissionDenied as a port bind error when the error context is a
                // socket/port bind (e.g. Windows excluded port range), not a filesystem error like session.json.
                std::io::ErrorKind::PermissionDenied if has_socket_context => {
                    return true;
                }
                _ => {}
            }
        }
        let msg = cause.to_string().to_ascii_lowercase();
        if msg.contains("tcp listener")
            || msg.contains("addrinuse")
            || msg.contains("address already in use")
            || msg.contains("only one usage of each socket address")
            || msg.contains("os error 10048")
        {
            return true;
        }
    }
    false
}

fn is_dht_bind_error(err: &anyhow::Error) -> bool {
    is_port_bind_error(err) && format!("{err:#}").to_ascii_lowercase().contains("dht")
}

fn update_disk_snapshot(snapshot: &Arc<RwLock<EngineSnapshot>>, dir: &std::path::Path) {
    let ds = get_disk_space(dir);
    let lbl = drive_label(dir);
    if let Ok(mut s) = snapshot.write() {
        s.disk_label = lbl;
        if let Some(info) = ds {
            s.disk_free_bytes = info.free_bytes;
            s.disk_total_bytes = info.total_bytes;
        } else {
            s.disk_free_bytes = 0;
            s.disk_total_bytes = 0;
        }
    }
}

/// Windows-friendly storage engine + missing-files guard.
///
/// Solves two major Windows usability issues with `librqbit`'s default `FilesystemStorage`:
/// 1. `librqbit` keeps every file open with `GENERIC_WRITE` forever (even after download finishes
///    and while seeding/paused), which makes Windows block running `.exe`/`.msi` files and opening
///    archives (`.zip`/`.rar`/`.7z`) with `ERROR_SHARING_VIOLATION`.
///    Here we open all handles with `FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE`,
///    open existing files read-only lazily for reads/seeding, never open write handles in `init()`
///    or `ensure_file_length()` when a file already has the right size, immediately drop write
///    handles as soon as a file finishes downloading (or pauses), and drop handles before `remove_file`.
/// 2. Torrents whose completed files were deleted from disk stay paused in "Missing files" state
///    without recreating 0-byte ghost files or auto-redownloading.
struct OpenFileSlot {
    file: std::fs::File,
    writable: bool,
}

struct ManagedStorageFile {
    path: PathBuf,
    is_padding: bool,
    handle: RwLock<Option<OpenFileSlot>>,
}

fn open_file_shared(
    path: &Path,
    writable: bool,
    create: bool,
) -> std::io::Result<std::fs::File> {
    let mut opts = std::fs::OpenOptions::new();
    opts.read(true);
    if writable {
        opts.write(true);
    }
    if create {
        opts.create(true).truncate(false);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        // FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE
        opts.share_mode(0x1 | 0x2 | 0x4);
    }
    opts.open(path)
}

/// Mark a newly opened writable file as sparse on Windows NTFS (`FSCTL_SET_SPARSE`).
///
/// Without `FSCTL_SET_SPARSE`, calling `set_len(large_size)` followed by a random-offset
/// `seek_write` forces NTFS to synchronously zero-fill every byte from 0 to `offset` inside
/// a single `WriteFile` call — stalling 100+ GiB torrents for minutes (collapsing speed to
/// a few KiB/s and blocking delete/pause commands).
/// Best-effort: silently returns `false` on filesystems that do not support sparse files
/// (e.g. FAT32/exFAT).
#[cfg(windows)]
fn mark_file_sparse(file: &std::fs::File) -> bool {
    use std::os::windows::io::AsRawHandle;

    const FSCTL_SET_SPARSE: u32 = 0x0009_00C4;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn DeviceIoControl(
            h_device: *mut std::ffi::c_void,
            dw_io_control_code: u32,
            lp_in_buffer: *const std::ffi::c_void,
            n_in_buffer_size: u32,
            lp_out_buffer: *mut std::ffi::c_void,
            n_out_buffer_size: u32,
            lp_bytes_returned: *mut u32,
            lp_overlapped: *mut std::ffi::c_void,
        ) -> i32;
    }

    let mut bytes_returned: u32 = 0;
    let ok = unsafe {
        DeviceIoControl(
            file.as_raw_handle(),
            FSCTL_SET_SPARSE,
            std::ptr::null(),
            0,
            std::ptr::null_mut(),
            0,
            &mut bytes_returned,
            std::ptr::null_mut(),
        )
    };
    ok != 0
}

#[cfg(not(windows))]
fn mark_file_sparse(_file: &std::fs::File) -> bool {
    false
}

#[cfg(windows)]
fn file_pread_exact(file: &std::fs::File, mut offset: u64, mut buf: &mut [u8]) -> anyhow::Result<()> {
    use std::os::windows::fs::FileExt;
    while !buf.is_empty() {
        let n = file.seek_read(buf, offset)?;
        if n == 0 {
            return Err(std::io::Error::new(std::io::ErrorKind::UnexpectedEof, "eof").into());
        }
        offset += n as u64;
        buf = &mut buf[n..];
    }
    Ok(())
}

#[cfg(not(windows))]
fn file_pread_exact(file: &std::fs::File, offset: u64, buf: &mut [u8]) -> anyhow::Result<()> {
    use std::os::unix::fs::FileExt;
    file.read_exact_at(buf, offset)?;
    Ok(())
}

#[cfg(windows)]
fn file_pwrite_all(file: &std::fs::File, mut offset: u64, mut buf: &[u8]) -> anyhow::Result<()> {
    use std::os::windows::fs::FileExt;
    while !buf.is_empty() {
        let n = file.seek_write(buf, offset)?;
        if n == 0 {
            return Err(std::io::Error::new(std::io::ErrorKind::WriteZero, "write zero").into());
        }
        offset += n as u64;
        buf = &buf[n..];
    }
    Ok(())
}

#[cfg(not(windows))]
fn file_pwrite_all(file: &std::fs::File, offset: u64, buf: &[u8]) -> anyhow::Result<()> {
    use std::os::unix::fs::FileExt;
    file.write_all_at(buf, offset)?;
    Ok(())
}

impl ManagedStorageFile {
    fn new(path: PathBuf, is_padding: bool) -> Self {
        Self {
            path,
            is_padding,
            handle: RwLock::new(None),
        }
    }

    fn pread_exact(&self, offset: u64, buf: &mut [u8]) -> anyhow::Result<()> {
        if self.is_padding {
            buf.fill(0);
            return Ok(());
        }
        if let Ok(g) = self.handle.read()
            && let Some(ref slot) = *g
        {
            return file_pread_exact(&slot.file, offset, buf);
        }
        let mut g = self
            .handle
            .write()
            .map_err(|_| anyhow::anyhow!("file lock poisoned"))?;
        if g.is_none() {
            let f = open_file_shared(&self.path, false, false)?;
            *g = Some(OpenFileSlot {
                file: f,
                writable: false,
            });
        }
        let slot = g.as_ref().ok_or_else(|| anyhow::anyhow!("file not open"))?;
        file_pread_exact(&slot.file, offset, buf)
    }

    fn pwrite_all(&self, offset: u64, buf: &[u8]) -> anyhow::Result<()> {
        if self.is_padding {
            return Ok(());
        }
        if let Ok(g) = self.handle.read()
            && let Some(ref slot) = *g
            && slot.writable
        {
            return file_pwrite_all(&slot.file, offset, buf);
        }
        let mut g = self
            .handle
            .write()
            .map_err(|_| anyhow::anyhow!("file lock poisoned"))?;
        let need_open = g.as_ref().is_none_or(|s| !s.writable);
        if need_open {
            // Drop any existing read-only handle before opening writable.
            *g = None;
            if let Some(parent) = self.path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let f = open_file_shared(&self.path, true, true)?;
            let _ = mark_file_sparse(&f);
            *g = Some(OpenFileSlot {
                file: f,
                writable: true,
            });
        }
        let slot = g.as_ref().ok_or_else(|| anyhow::anyhow!("file not open"))?;
        file_pwrite_all(&slot.file, offset, buf)
    }

    fn ensure_len(&self, len: u64) -> anyhow::Result<()> {
        if self.is_padding {
            return Ok(());
        }
        // Fast path: if the file already exists with the expected size, do NOT open a write handle!
        // This keeps completed/seeding .exe and archive files completely unlocked on Windows.
        if let Ok(meta) = std::fs::metadata(&self.path)
            && meta.is_file()
            && meta.len() == len
        {
            self.close_if_writable();
            return Ok(());
        }
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let f = open_file_shared(&self.path, true, true)?;
        let _ = mark_file_sparse(&f);
        f.set_len(len)?;
        // Drop the temporary write handle immediately; pwrite_all will open it lazily when writing chunks.
        drop(f);
        Ok(())
    }

    fn close_if_writable(&self) {
        let has_writable = self
            .handle
            .read()
            .is_ok_and(|g| g.as_ref().is_some_and(|s| s.writable));
        if has_writable
            && let Ok(mut g) = self.handle.write()
            && g.as_ref().is_some_and(|s| s.writable)
        {
            *g = None;
        }
    }

    fn close_any(&self) {
        let is_open = self.handle.read().is_ok_and(|g| g.is_some());
        if is_open && let Ok(mut g) = self.handle.write() {
            *g = None;
        }
    }
}

struct SharedTorrentStorage {
    output_folder: PathBuf,
    files: Vec<ManagedStorageFile>,
}

impl SharedTorrentStorage {
    fn close_all_writable(&self) {
        for f in &self.files {
            f.close_if_writable();
        }
    }

    fn close_file_writable(&self, file_id: usize) {
        if let Some(f) = self.files.get(file_id) {
            f.close_if_writable();
        }
    }

    fn close_all(&self) {
        for f in &self.files {
            f.close_any();
        }
    }
}

#[derive(Clone, Default)]
struct StorageHandleRegistry {
    entries: Arc<RwLock<HashMap<String, Weak<SharedTorrentStorage>>>>,
    folders: Arc<RwLock<HashMap<String, (PathBuf, bool)>>>,
}

impl StorageHandleRegistry {
    fn register_folder(&self, hash: String, output_folder: PathBuf, allow_overwrite: bool) {
        if let Ok(mut map) = self.folders.write() {
            map.insert(hash.to_ascii_lowercase(), (output_folder, allow_overwrite));
        }
    }

    fn get_folder(&self, hash: &str) -> Option<(PathBuf, bool)> {
        self.folders
            .read()
            .ok()
            .and_then(|m| m.get(&hash.to_ascii_lowercase()).cloned())
    }

    fn remove_folder(&self, hash: &str) {
        if let Ok(mut map) = self.folders.write() {
            map.remove(&hash.to_ascii_lowercase());
        }
    }

    fn register(&self, hash: String, storage: &Arc<SharedTorrentStorage>) {
        if let Ok(mut map) = self.entries.write() {
            map.insert(hash, Arc::downgrade(storage));
            map.retain(|_, v| v.strong_count() > 0);
        }
    }

    fn release_file_writable(&self, hash: &str, file_id: usize) {
        let storage = self
            .entries
            .read()
            .ok()
            .and_then(|m| m.get(hash).and_then(Weak::upgrade));
        if let Some(st) = storage {
            st.close_file_writable(file_id);
        }
    }

    fn release_writable(&self, hash: &str) {
        let storage = self
            .entries
            .read()
            .ok()
            .and_then(|m| m.get(hash).and_then(Weak::upgrade));
        if let Some(st) = storage {
            st.close_all_writable();
        }
    }

    fn release_all(&self, hash: &str) {
        let storage = self
            .entries
            .read()
            .ok()
            .and_then(|m| m.get(hash).and_then(Weak::upgrade));
        if let Some(st) = storage {
            st.close_all();
        }
    }
}

#[derive(Clone)]
struct MissingFilesGuardStorageFactory {
    missing_hashes: Arc<RwLock<HashSet<String>>>,
    registry: StorageHandleRegistry,
    default_output_folder: PathBuf,
}

impl MissingFilesGuardStorageFactory {
    fn new(
        missing_hashes: Arc<RwLock<HashSet<String>>>,
        registry: StorageHandleRegistry,
        default_output_folder: PathBuf,
    ) -> Self {
        Self {
            missing_hashes,
            registry,
            default_output_folder,
        }
    }
}

struct MissingFilesGuardStorage {
    inner: RwLock<Option<Arc<SharedTorrentStorage>>>,
    fallback_folder: RwLock<Option<PathBuf>>,
    missing_hashes: Arc<RwLock<HashSet<String>>>,
    registry: StorageHandleRegistry,
    default_output_folder: PathBuf,
}

impl StorageFactory for MissingFilesGuardStorageFactory {
    type Storage = MissingFilesGuardStorage;

    fn create(
        &self,
        _shared: &ManagedTorrentShared,
        _metadata: &TorrentMetadata,
    ) -> anyhow::Result<Self::Storage> {
        Ok(MissingFilesGuardStorage {
            inner: RwLock::new(None),
            fallback_folder: RwLock::new(None),
            missing_hashes: self.missing_hashes.clone(),
            registry: self.registry.clone(),
            default_output_folder: self.default_output_folder.clone(),
        })
    }

    fn is_type_id(&self, type_id: TypeId) -> bool {
        // Report as FilesystemStorageFactory so librqbit's JsonSessionPersistenceStore works natively.
        type_id == TypeId::of::<FilesystemStorageFactory>()
    }

    fn clone_box(&self) -> BoxStorageFactory {
        self.clone().boxed()
    }
}

impl MissingFilesGuardStorage {
    fn get_inner(&self) -> anyhow::Result<Arc<SharedTorrentStorage>> {
        self.inner
            .read()
            .map_err(|_| anyhow::anyhow!("storage lock poisoned"))?
            .clone()
            .ok_or_else(|| anyhow::anyhow!("Файл утерян"))
    }
}

impl TorrentStorage for MissingFilesGuardStorage {
    fn init(
        &mut self,
        shared: &ManagedTorrentShared,
        metadata: &TorrentMetadata,
    ) -> anyhow::Result<()> {
        let hash = shared.info_hash.as_string().to_ascii_lowercase();
        let (output_folder, allow_overwrite) = self
            .registry
            .get_folder(&hash)
            .unwrap_or_else(|| (self.default_output_folder.clone(), true));
        if let Ok(mut fb) = self.fallback_folder.write() {
            *fb = Some(output_folder.clone());
        }
        if self
            .missing_hashes
            .read()
            .is_ok_and(|set| set.contains(&hash))
        {
            if let Ok(mut g) = self.inner.write() {
                *g = None;
            }
            return Ok(());
        }

        let mut files = Vec::with_capacity(metadata.file_infos.len());
        for fi in metadata.file_infos.iter() {
            let full_path = output_folder.join(&fi.relative_filename);
            if fi.attrs.padding {
                files.push(ManagedStorageFile::new(full_path, true));
                continue;
            }
            if !allow_overwrite && full_path.exists() {
                anyhow::bail!(
                    "Файл уже существует (перезапись отключена): {}",
                    full_path.display()
                );
            }
            // Do NOT eagerly open with write(true) here — files are opened lazily read-only
            // for seeding/verification and writable only when pwrite_all actually writes chunks.
            files.push(ManagedStorageFile::new(full_path, false));
        }

        let storage = Arc::new(SharedTorrentStorage {
            output_folder,
            files,
        });
        self.registry.register(hash, &storage);
        if let Ok(mut g) = self.inner.write() {
            *g = Some(storage);
        }
        Ok(())
    }

    fn pread_exact(&self, file_id: usize, offset: u64, buf: &mut [u8]) -> anyhow::Result<()> {
        let st = self.get_inner()?;
        let f = st
            .files
            .get(file_id)
            .ok_or_else(|| anyhow::anyhow!("no such file {file_id}"))?;
        f.pread_exact(offset, buf)
    }

    fn pwrite_all(&self, file_id: usize, offset: u64, buf: &[u8]) -> anyhow::Result<()> {
        let st = self.get_inner()?;
        let f = st
            .files
            .get(file_id)
            .ok_or_else(|| anyhow::anyhow!("no such file {file_id}"))?;
        f.pwrite_all(offset, buf)
    }

    fn pwrite_all_vectored(
        &self,
        file_id: usize,
        offset: u64,
        bufs: [IoSlice<'_>; 2],
    ) -> anyhow::Result<usize> {
        match (bufs[0].len(), bufs[1].len()) {
            (len, 0) if len > 0 => {
                self.pwrite_all(file_id, offset, &bufs[0])?;
                Ok(len)
            }
            (0, len) if len > 0 => {
                self.pwrite_all(file_id, offset, &bufs[1])?;
                Ok(len)
            }
            (0, 0) => Ok(0),
            (l0, l1) => {
                let mut combined = Vec::with_capacity(l0 + l1);
                combined.extend_from_slice(&bufs[0]);
                combined.extend_from_slice(&bufs[1]);
                self.pwrite_all(file_id, offset, &combined)?;
                Ok(l0 + l1)
            }
        }
    }

    fn remove_file(&self, file_id: usize, filename: &Path) -> anyhow::Result<()> {
        let output_folder = match self.get_inner() {
            Ok(st) => {
                // Release our own file handle BEFORE deleting so Windows never fails with sharing violation.
                if let Some(f) = st.files.get(file_id) {
                    f.close_any();
                }
                st.output_folder.clone()
            }
            Err(_) => {
                // Even for "missing" torrents where inner is None, some files of a multi-file
                // torrent may still remain on disk and must be deleted when delete_files=true.
                let Some(fb) = self.fallback_folder.read().ok().and_then(|g| g.clone()) else {
                    return Ok(());
                };
                fb
            }
        };
        let target = output_folder.join(filename);
        match std::fs::remove_file(&target) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e.into()),
        }
    }

    fn remove_directory_if_empty(&self, path: &Path) -> anyhow::Result<()> {
        let output_folder = match self.get_inner() {
            Ok(st) => st.output_folder.clone(),
            Err(_) => {
                let Some(fb) = self.fallback_folder.read().ok().and_then(|g| g.clone()) else {
                    return Ok(());
                };
                fb
            }
        };
        let target = output_folder.join(path);
        if !target.is_dir() {
            return Ok(());
        }
        if std::fs::read_dir(&target)?.next().is_none() {
            let _ = std::fs::remove_dir(&target);
        }
        Ok(())
    }

    fn ensure_file_length(&self, file_id: usize, length: u64) -> anyhow::Result<()> {
        let Ok(st) = self.get_inner() else {
            return Ok(());
        };
        let f = st
            .files
            .get(file_id)
            .ok_or_else(|| anyhow::anyhow!("no such file {file_id}"))?;
        f.ensure_len(length)
    }

    fn take(&self) -> anyhow::Result<Box<dyn TorrentStorage>> {
        let taken = self
            .inner
            .write()
            .map_err(|_| anyhow::anyhow!("storage lock poisoned"))?
            .take();
        let taken_fb = self.fallback_folder.read().ok().and_then(|g| g.clone());
        Ok(Box::new(MissingFilesGuardStorage {
            inner: RwLock::new(taken),
            fallback_folder: RwLock::new(taken_fb),
            missing_hashes: self.missing_hashes.clone(),
            registry: self.registry.clone(),
            default_output_folder: self.default_output_folder.clone(),
        }))
    }
}

fn join_rel_torrent_path(output_folder: &Path, rel_path: &str) -> PathBuf {
    let mut p = output_folder.to_path_buf();
    for part in rel_path.split(['/', '\\']) {
        if !part.is_empty() && part != "." && part != ".." {
            p.push(part);
        }
    }
    p
}

fn is_bitv_completed(
    bitv_path: &Path,
    meta: &crate::torrent_creator::ParsedTorrentMeta,
    only_files: Option<&[usize]>,
) -> bool {
    let padded_total = meta.padded_total_size.max(meta.total_size);
    if meta.piece_length == 0 || padded_total == 0 {
        return false;
    }
    let Ok(bytes) = std::fs::read(bitv_path) else {
        return false;
    };
    let total_pieces = padded_total.div_ceil(meta.piece_length) as usize;
    if total_pieces == 0 || bytes.len() * 8 < total_pieces {
        return false;
    }
    let has_piece = |p: usize| -> bool {
        let byte = bytes[p / 8];
        let mask = 0x80u8 >> (p % 8);
        (byte & mask) != 0
    };
    match only_files {
        None => (0..total_pieces).all(has_piece),
        Some(selected) => {
            let mut checked_any = false;
            for f in &meta.files {
                if selected.contains(&f.index) && f.size > 0 {
                    checked_any = true;
                    let start_p = (f.byte_offset / meta.piece_length) as usize;
                    let end = f.byte_offset.saturating_add(f.size);
                    let end_p = ((end - 1) / meta.piece_length) as usize;
                    for p in start_p..=end_p.min(total_pieces.saturating_sub(1)) {
                        if !has_piece(p) {
                            return false;
                        }
                    }
                }
            }
            checked_any
        }
    }
}

fn has_all_selected_files_on_disk(
    output_folder: &Path,
    meta: &crate::torrent_creator::ParsedTorrentMeta,
    only_files: Option<&[usize]>,
) -> bool {
    let mut checked_any = false;
    for f in &meta.files {
        if let Some(sel) = only_files
            && !sel.contains(&f.index)
        {
            continue;
        }
        checked_any = true;
        let full = join_rel_torrent_path(output_folder, &f.path);
        match std::fs::metadata(&full) {
            Ok(m) if m.is_file() => {
                if f.size > 0 && m.len() == 0 {
                    return false;
                }
            }
            _ => return false,
        }
    }
    checked_any
}

fn handle_has_all_selected_files_on_disk(handle: &Arc<ManagedTorrent>) -> bool {
    let meta_guard = handle.metadata.load();
    let Some(meta) = meta_guard.as_ref() else {
        return true;
    };
    let output_folder = handle.output_folder();
    let only_files = handle.only_files();
    let mut checked_any = false;
    for (idx, fi) in meta.file_infos.iter().enumerate() {
        if fi.attrs.padding {
            continue;
        }
        if let Some(ref sel) = only_files
            && !sel.contains(&idx)
        {
            continue;
        }
        checked_any = true;
        let full = output_folder.join(&fi.relative_filename);
        match std::fs::metadata(&full) {
            Ok(m) if m.is_file() => {
                if fi.len > 0 && m.len() == 0 {
                    return false;
                }
            }
            _ => return false,
        }
    }
    checked_any
}

/// Scans `session.json` before `librqbit` restores persisted torrents.
/// Any torrent previously marked completed (in `settings.torrent_meta` or in its `.bitv`)
/// whose downloaded files are no longer present on disk is forced to `is_paused: true`
/// and returned in the missing-files set so `MissingFilesGuardStorageFactory` neither
/// recreates ghost files nor restarts downloading it.
fn detect_and_pause_missing_persisted_torrents(
    persist_dir: &Path,
    settings: &Settings,
    registry: &StorageHandleRegistry,
) -> HashSet<String> {
    let mut missing = HashSet::new();
    let db_path = persist_dir.join("session.json");
    let Ok(raw) = std::fs::read_to_string(&db_path) else {
        return missing;
    };
    let Ok(mut root) = serde_json::from_str::<serde_json::Value>(&raw) else {
        return missing;
    };
    let Some(torrents_obj) = root.get_mut("torrents").and_then(|v| v.as_object_mut()) else {
        return missing;
    };

    let mut modified = false;
    for entry in torrents_obj.values_mut() {
        let Some(hash) = entry
            .get("info_hash")
            .and_then(|v| v.as_str())
            .map(|s| s.to_ascii_lowercase())
        else {
            continue;
        };
        let Some(output_folder) = entry.get("output_folder").and_then(|v| v.as_str()) else {
            continue;
        };
        registry.register_folder(hash.clone(), PathBuf::from(output_folder), true);
        let only_files: Option<Vec<usize>> = entry.get("only_files").and_then(|v| {
            v.as_array().map(|arr| {
                arr.iter()
                    .filter_map(|n| n.as_u64().map(|x| x as usize))
                    .collect()
            })
        });

        let torrent_path = persist_dir.join(format!("{hash}.torrent"));
        let Ok(torrent_bytes) = std::fs::read(&torrent_path) else {
            continue;
        };
        let Ok(parsed) = crate::torrent_creator::parse_torrent_bytes(&torrent_bytes) else {
            continue;
        };

        let meta_completed = settings
            .torrent_meta
            .get(&hash)
            .is_some_and(|m| m.completed);
        let bitv_completed = is_bitv_completed(
            &persist_dir.join(format!("{hash}.bitv")),
            &parsed,
            only_files.as_deref(),
        );

        if (meta_completed || bitv_completed)
            && !has_all_selected_files_on_disk(
                Path::new(output_folder),
                &parsed,
                only_files.as_deref(),
            )
        {
            missing.insert(hash);
            if entry.get("is_paused").and_then(|v| v.as_bool()) != Some(true) {
                entry["is_paused"] = serde_json::Value::Bool(true);
                modified = true;
            }
        }
    }

    if modified && let Ok(serialized) = serde_json::to_vec(&root) {
        let tmp_path = persist_dir.join("session.json.preflight.tmp");
        if std::fs::write(&tmp_path, serialized).is_ok()
            && std::fs::rename(&tmp_path, &db_path).is_err()
        {
            let _ = std::fs::remove_file(&tmp_path);
        }
    }

    missing
}

async fn reattach_torrent_from_handle(
    session: &Arc<Session>,
    id: usize,
    handle: &Arc<ManagedTorrent>,
    paused: bool,
    missing_hashes: &Arc<RwLock<HashSet<String>>>,
    storage_registry: &StorageHandleRegistry,
    is_en: bool,
) -> Result<(), String> {
    let torrent_bytes = handle
        .metadata
        .load()
        .as_ref()
        .map(|m| m.torrent_bytes.clone())
        .filter(|b| !b.is_empty())
        .ok_or_else(|| {
            if is_en {
                "Torrent metadata unavailable".to_string()
            } else {
                "Метаданные торрента недоступны".to_string()
            }
        })?;
    let hash = handle.info_hash().as_string().to_ascii_lowercase();
    let output_folder = handle.output_folder().to_string_lossy().into_owned();
    let only_files = handle.only_files();
    let trackers: Vec<String> = handle
        .shared()
        .trackers
        .iter()
        .map(|u| u.to_string())
        .collect();

    if let Ok(mut m) = missing_hashes.write() {
        m.remove(&hash);
    }
    storage_registry.register_folder(hash, PathBuf::from(&output_folder), true);

    session
        .delete(TorrentIdOrHash::Id(id), false)
        .await
        .map_err(|e| {
            if is_en {
                format!("Failed to reattach #{id}: {e:#}")
            } else {
                format!("Ошибка переподключения #{id}: {e:#}")
            }
        })?;

    let opts = AddTorrentOptions {
        paused,
        overwrite: true,
        output_folder: Some(output_folder),
        only_files,
        preferred_id: Some(id),
        trackers: if trackers.is_empty() {
            None
        } else {
            Some(trackers)
        },
        ..Default::default()
    };

    session
        .add_torrent(AddTorrent::from_bytes(torrent_bytes), Some(opts))
        .await
        .map(|_| ())
        .map_err(|e| {
            if is_en {
                format!("Failed to restart torrent #{id}: {e:#}")
            } else {
                format!("Ошибка перезапуска торрента #{id}: {e:#}")
            }
        })
}

async fn create_session(
    settings: &Settings,
    missing_hashes: Arc<RwLock<HashSet<String>>>,
    storage_registry: StorageHandleRegistry,
) -> anyhow::Result<Arc<Session>> {
    let dl_dir = if settings.download_dir.as_os_str().is_empty() {
        PathBuf::from("Downloads")
    } else {
        settings.download_dir.clone()
    };
    let _ = std::fs::create_dir_all(&dl_dir);

    let persist_dir = Settings::session_persistence_dir();
    let _ = std::fs::create_dir_all(&persist_dir);
    let dht_persist_path = Settings::data_dir().join("dht.json");

    // Pre-flight check BEFORE librqbit opens session.json so completed torrents whose
    // files were deleted on disk are paused and never recreated or re-downloaded.
    let preflight_dir = persist_dir.clone();
    let preflight_settings = settings.clone();
    let preflight_reg = storage_registry.clone();
    let detected_missing = tokio::task::spawn_blocking(move || {
        detect_and_pause_missing_persisted_torrents(
            &preflight_dir,
            &preflight_settings,
            &preflight_reg,
        )
    })
    .await
    .unwrap_or_default();
    if let Ok(mut m) = missing_hashes.write() {
        *m = detected_missing;
    }

    let storage_factory_proto =
        MissingFilesGuardStorageFactory::new(missing_hashes, storage_registry, dl_dir.clone());

    let mode = if settings.enable_utp {
        ListenerMode::TcpAndUtp
    } else {
        ListenerMode::TcpOnly
    };

    // Standard BitTorrent KeepAlive is 60–120s. librqbit's default 10s read_write_timeout and
    // 10s uTP remote_inactivity_timeout prematurely drop idle leechers during seeding and mark
    // them NotNeeded permanently. Use 135s idle timeout + 60s keep-alive and larger uTP TX
    // buffers so seeding stays connected and fast across high-RTT links.
    let peer_opts = PeerConnectionOptions {
        connect_timeout: Some(Duration::from_secs(15)),
        read_write_timeout: Some(Duration::from_secs(135)),
        keep_alive_interval: Some(Duration::from_secs(60)),
        max_request_window: None,
    };

    let worker_threads = std::thread::available_parallelism()
        .map(|n| n.get().clamp(8, 24))
        .unwrap_or(8);

    let build_opts = |port: u16, dht_port: Option<u16>| {
        let utp_opts = if settings.enable_utp {
            Some(librqbit_utp::SocketOpts {
                remote_inactivity_timeout: Some(Duration::from_secs(135)),
                vsock_tx_bufsize_bytes_initial: NonZeroUsize::new(128 * 1024),
                vsock_tx_bufsize_bytes_max: NonZeroUsize::new(2 * 1024 * 1024),
                disable_nagle: true,
                ..Default::default()
            })
        } else {
            None
        };

        SessionOptions {
            dht: if settings.enable_dht {
                Some(DhtSessionConfig {
                    port: dht_port,
                    persistence: Some(DhtPersistenceConfig {
                        config_filename: Some(dht_persist_path.clone()),
                        ..Default::default()
                    }),
                    ..Default::default()
                })
            } else {
                None
            },
            fastresume: true,
            persistence: Some(SessionPersistenceConfig::Json {
                folder: Some(persist_dir.clone()),
            }),
            listen: Some(ListenerOptions {
                mode,
                listen_addr: if settings.ipv4_only {
                    SocketAddr::from((Ipv4Addr::UNSPECIFIED, port))
                } else {
                    SocketAddr::from((Ipv6Addr::UNSPECIFIED, port))
                },
                // Handled by our full UPnP (WANIPConnection:1/2 + WANPPPConnection:1, TCP+UDP)
                // and NAT-PMP port forwarder in port_forward.rs.
                enable_upnp_port_forwarding: false,
                utp_opts,
                ipv4_only: settings.ipv4_only,
                ..Default::default()
            }),
            connect: Some(ConnectionOptions {
                enable_tcp: true,
                proxy_url: None,
                peer_opts: Some(peer_opts),
            }),
            default_storage_factory: Some(storage_factory_proto.clone().boxed()),
            ratelimits: LimitsConfig {
                download_bps: settings.effective_download_limit_bps().and_then(NonZeroU32::new),
                upload_bps: settings.effective_upload_limit_bps().and_then(NonZeroU32::new),
            },
            // Keep session-level trackers empty so private torrents can never leak (BEP 27).
            trackers: HashSet::new(),
            peer_limit: Some(200),
            runtime_worker_threads: Some(worker_threads),
            disable_local_service_discovery: !settings.enable_lsd,
            ipv4_only: settings.ipv4_only,
            client_name_and_version: Some(
                concat!("MqTorrent ", env!("CARGO_PKG_VERSION")).to_string(),
            ),
            ..Default::default()
        }
    };

    let start = settings.listen_port_start;
    let end = settings.listen_port_end.max(start);
    let mut last_err = None;
    let mut dht_port: Option<u16> = None;

    for port in (start..=end).take(MAX_PORT_BIND_ATTEMPTS) {
        loop {
            match Session::new_with_opts(dl_dir.clone(), build_opts(port, dht_port)).await {
                Ok(session) => return Ok(session),
                Err(e) => {
                    if dht_port.is_none() && is_dht_bind_error(&e) {
                        // Persisted DHT UDP port in dht.json is occupied; switch to an
                        // OS-assigned free UDP port while preserving the DHT routing table.
                        dht_port = Some(0);
                        continue;
                    }
                    if !is_port_bind_error(&e) {
                        return Err(e);
                    }
                    last_err = Some(e);
                    break;
                }
            }
        }
    }

    loop {
        match Session::new_with_opts(dl_dir.clone(), build_opts(0, dht_port)).await {
            Ok(session) => return Ok(session),
            Err(e) => {
                if dht_port.is_none() && is_dht_bind_error(&e) {
                    dht_port = Some(0);
                    continue;
                }
                return Err(last_err.unwrap_or(e));
            }
        }
    }
}

fn spawn_port_forwarder(
    bt_port: Option<u16>,
    enable_upnp: bool,
    enable_utp: bool,
    dht_port: Option<u16>,
    snapshot: Arc<RwLock<EngineSnapshot>>,
    cancel: SessionCancel,
) {
    if !enable_upnp {
        if let Ok(mut s) = snapshot.write() {
            s.port_forwarded = None;
            s.port_behind_cgnat = false;
            s.external_ip = None;
            s.port_forward_status = "UPnP / NAT-PMP отключён в настройках".to_string();
            s.port_forward_status_en = "UPnP / NAT-PMP disabled in settings".to_string();
        }
        return;
    }
    let Some(port) = bt_port.filter(|&p| p > 0) else {
        return;
    };
    if let Ok(mut s) = snapshot.write() {
        s.port_forwarded = None;
        s.port_behind_cgnat = false;
        s.external_ip = None;
        s.port_forward_status = format!("Настройка проброса порта {port} (UPnP / NAT-PMP)...");
        s.port_forward_status_en = format!("Configuring port {port} forwarding (UPnP / NAT-PMP)...");
    }

    tokio::spawn(async move {
        let mut active: Option<port_forward::ActiveForwarding> = None;
        let mut logged_initial = false;

        loop {
            if cancel.is_cancelled() {
                break;
            }
            let (res, fwd) = tokio::select! {
                biased;
                _ = cancel.cancelled() => break,
                out = port_forward::forward_session_ports(port, enable_utp, dht_port) => out,
            };
            if cancel.is_cancelled() {
                if let Some(a) = fwd {
                    a.cleanup().await;
                }
                break;
            }

            let mapped = res.mapped_tcp || res.mapped_udp;
            if let Ok(mut s) = snapshot.write() {
                s.port_forwarded = Some(mapped);
                s.port_behind_cgnat = res.behind_cgnat;
                s.external_ip = res.external_ip.clone();
                s.port_forward_status = res.detail.clone();
                s.port_forward_status_en = res.detail_en.clone();
            }

            if !logged_initial || mapped {
                let level = if mapped && !res.behind_cgnat {
                    LogLevel::Success
                } else {
                    LogLevel::Warn
                };
                push_log_bi_locked(&snapshot, level, res.detail.clone(), res.detail_en.clone());
                logged_initial = true;
            }

            if let Some(a) = fwd {
                active = Some(a);
                // Renew active mapping every 25 minutes until session stops/restarts.
                loop {
                    tokio::select! {
                        biased;
                        _ = cancel.cancelled() => {
                            if let Some(cur) = active.take() {
                                cur.cleanup().await;
                            }
                            return;
                        }
                        _ = tokio::time::sleep(Duration::from_secs(25 * 60)) => {
                            if let Some(ref cur) = active {
                                cur.renew().await;
                            }
                        }
                    }
                }
            } else {
                // Retry discovery every 2 minutes in case router was rebooting or network changed.
                tokio::select! {
                    biased;
                    _ = cancel.cancelled() => break,
                    _ = tokio::time::sleep(Duration::from_secs(120)) => {}
                }
            }
        }

        if let Some(cur) = active.take() {
            cur.cleanup().await;
        }
    });
}

struct CachedTorrentStatic {
    info_hash: String,
    name: String,
    file_count: usize,
    total_pieces: u32,
    output_folder: String,
    trackers: Vec<String>,
    magnet_uri: String,
    file_entries: Vec<(usize, String, u64, bool)>, // (index, path, size, is_media)
}

const SPEED_WINDOW: Duration = Duration::from_secs(5);
const SPEED_MIN_WARMUP_SECS: f64 = 2.5;
const SPEED_IDLE_CUTOFF: Duration = Duration::from_secs(2);

/// Time-based 5-second sliding window speed meter with light EMA smoothing.
/// Replaces librqbit's per-torrent 0.5s window (5 samples @ 100ms), which caused
/// false 2–3x speed spikes (e.g. 30 MiB/s on a 12 MiB/s link) whenever OS socket
/// buffers drained after brief disk writes or SHA-1 checks.
#[derive(Default)]
struct SpeedMeter {
    samples: VecDeque<(Instant, u64)>,
    last_increase_at: Option<Instant>,
    smoothed_bps: f64,
}

impl SpeedMeter {
    fn reset(&mut self) {
        self.samples.clear();
        self.last_increase_at = None;
        self.smoothed_bps = 0.0;
    }

    fn update(&mut self, now: Instant, bytes: u64) -> f64 {
        if let Some(&(_, prev_bytes)) = self.samples.back() {
            if bytes < prev_bytes {
                self.reset();
            } else if bytes > prev_bytes {
                self.last_increase_at = Some(now);
            }
        } else if bytes > 0 {
            self.last_increase_at = Some(now);
        }

        let should_push = self
            .samples
            .back()
            .is_none_or(|&(t, _)| now.saturating_duration_since(t) >= Duration::from_millis(200));
        if should_push {
            self.samples.push_back((now, bytes));
        }

        while self.samples.len() > 2 {
            let second_ts = self.samples[1].0;
            if now.saturating_duration_since(second_ts) >= SPEED_WINDOW {
                self.samples.pop_front();
            } else {
                break;
            }
        }

        if self
            .last_increase_at
            .is_none_or(|t| now.saturating_duration_since(t) >= SPEED_IDLE_CUTOFF)
        {
            self.smoothed_bps = 0.0;
            return 0.0;
        }

        let Some(&(first_ts, first_bytes)) = self.samples.front() else {
            self.smoothed_bps = 0.0;
            return 0.0;
        };

        let delta_bytes = bytes.saturating_sub(first_bytes);
        let elapsed = now.saturating_duration_since(first_ts).as_secs_f64();
        let denom = elapsed.max(SPEED_MIN_WARMUP_SECS);
        let window_bps = delta_bytes as f64 / denom;

        self.smoothed_bps = if self.smoothed_bps <= 1.0 {
            window_bps
        } else {
            self.smoothed_bps * 0.65 + window_bps * 0.35
        };

        if self.smoothed_bps < 1.0 {
            self.smoothed_bps = 0.0;
        }
        self.smoothed_bps
    }
}

#[derive(Default)]
struct TorrentSpeedMeters {
    down: SpeedMeter,
    up: SpeedMeter,
}

impl TorrentSpeedMeters {
    fn reset(&mut self) {
        self.down.reset();
        self.up.reset();
    }
}

#[derive(Default)]
struct SnapshotTracker {
    completed_notified: HashSet<usize>,
    seen_downloading: HashSet<usize>,
    static_cache: HashMap<usize, CachedTorrentStatic>,
    speed_meters: HashMap<usize, TorrentSpeedMeters>,
    storage_registry: StorageHandleRegistry,
}

impl SnapshotTracker {
    fn clear(&mut self) {
        self.completed_notified.clear();
        self.seen_downloading.clear();
        self.static_cache.clear();
        self.speed_meters.clear();
    }
}

async fn engine_loop(
    settings_lock: Arc<RwLock<Settings>>,
    mut cmd_rx: mpsc::UnboundedReceiver<EngineCommand>,
    snapshot: Arc<RwLock<EngineSnapshot>>,
    api_slot: Arc<RwLock<Option<Api>>>,
    pending_toasts: Arc<Mutex<VecDeque<(String, String)>>>,
) {
    let initial_settings = settings_lock
        .read()
        .map(|s| s.clone())
        .unwrap_or_default();
    let mut current_dl_dir = initial_settings.download_dir.clone();

    update_disk_snapshot(&snapshot, &current_dl_dir);

    push_log_bi_locked(
        &snapshot,
        LogLevel::Info,
        concat!(
            "Запуск ядра MqTorrent ",
            env!("CARGO_PKG_VERSION"),
            " (librqbit 9.1)..."
        )
        .to_string(),
        concat!(
            "Starting MqTorrent core ",
            env!("CARGO_PKG_VERSION"),
            " (librqbit 9.1)..."
        )
        .to_string(),
    );

    let missing_hashes: Arc<RwLock<HashSet<String>>> = Arc::new(RwLock::new(HashSet::new()));
    let mut tracker = SnapshotTracker::default();

    let mut session_opt: Option<(Arc<Session>, Api)> = match create_session(
        &initial_settings,
        missing_hashes.clone(),
        tracker.storage_registry.clone(),
    )
    .await {
        Ok(session) => {
            let port = session.listen_addr().map(|a| a.port());
            let api = Api::new(session.clone(), None);
            if let Ok(mut g) = api_slot.write() {
                *g = Some(api.clone());
            }
            push_log_bi_locked(
                &snapshot,
                LogLevel::Success,
                format!(
                    "Сессия запущена • Порт: {} • DHT: {} • uTP: {} • UPnP: {}",
                    port.map(|p| p.to_string())
                        .unwrap_or_else(|| "авто".to_string()),
                    if initial_settings.enable_dht { "вкл" } else { "выкл" },
                    if initial_settings.enable_utp { "вкл" } else { "выкл" },
                    if initial_settings.enable_upnp { "вкл" } else { "выкл" },
                ),
                format!(
                    "Session started • Port: {} • DHT: {} • uTP: {} • UPnP: {}",
                    port.map(|p| p.to_string())
                        .unwrap_or_else(|| "auto".to_string()),
                    if initial_settings.enable_dht { "on" } else { "off" },
                    if initial_settings.enable_utp { "on" } else { "off" },
                    if initial_settings.enable_upnp { "on" } else { "off" },
                ),
            );
            let missing_count = missing_hashes.read().map(|m| m.len()).unwrap_or(0);
            if missing_count > 0 {
                push_log_bi_locked(
                    &snapshot,
                    LogLevel::Warn,
                    format!(
                        "Обнаружены торренты с утерянными файлами: {missing_count} (повторная загрузка отключена)"
                    ),
                    format!(
                        "Detected torrents with missing files: {missing_count} (auto re-download disabled)"
                    ),
                );
            }
            if let Ok(mut s) = snapshot.write() {
                s.ready = true;
                s.startup_error = None;
                s.dht_enabled = initial_settings.enable_dht;
                s.listen_port = port;
            }
            Some((session, api))
        }
        Err(e) => {
            let msg_ru = format!("Ошибка запуска сессии: {e:#}");
            let msg_en = format!("Failed to start session: {e:#}");
            push_log_bi_locked(&snapshot, LogLevel::Error, msg_ru.clone(), msg_en.clone());
            if let Ok(mut s) = snapshot.write() {
                s.ready = false;
                s.startup_error = Some(if is_en_settings(&settings_lock) {
                    msg_en
                } else {
                    msg_ru
                });
            }
            None
        }
    };

    let notify = Arc::new(Notify::new());
    let mut session_cancel = SessionCancel::new();
    if let Some((ref session, _)) = session_opt {
        let port = session.listen_addr().map(|a| a.port());
        let dht_port = session.get_dht().map(|d| d.listen_addr().port());
        spawn_port_forwarder(
            port,
            initial_settings.enable_upnp,
            initial_settings.enable_utp,
            dht_port,
            snapshot.clone(),
            session_cancel.clone(),
        );
    }
    let mut tick = tokio::time::interval(Duration::from_millis(650));
    tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    // Use Option<Instant> (never `Instant::now() - Duration`) so Windows autostart
    // within the first 20 seconds after boot never panics with underflow.
    let mut last_history_sample: Option<Instant> = None;
    let mut last_disk_check: Option<Instant> = None;
    let mut last_idle_refresh: Option<Instant> = None;
    let mut has_active_work = true;

    loop {
        tokio::select! {
            cmd = cmd_rx.recv() => {
                let Some(cmd) = cmd else {
                    session_cancel.cancel();
                    break;
                };
                match cmd {
                    EngineCommand::Shutdown(ack) => {
                        session_cancel.cancel();
                        if let Ok(mut g) = api_slot.write() {
                            *g = None;
                        }
                        if let Some((session, _)) = session_opt.take() {
                            session.stop().await;
                        }
                        if let Some(tx) = ack {
                            let _ = tx.send(());
                        }
                        break;
                    }
                    EngineCommand::ClearLogs => {
                        if let Ok(mut s) = snapshot.write() {
                            s.logs.clear();
                            s.log_seq = s.log_seq.wrapping_add(1);
                        }
                    }
                    EngineCommand::UpdateDownloadDir(new_dir) => {
                        current_dl_dir = new_dir;
                        let dir_c = current_dl_dir.clone();
                        let snap_c = snapshot.clone();
                        let _ = tokio::task::spawn_blocking(move || {
                            let _ = std::fs::create_dir_all(&dir_c);
                            update_disk_snapshot(&snap_c, &dir_c);
                        })
                        .await;
                        last_disk_check = Some(Instant::now());
                    }
                    EngineCommand::RestartSession(new_settings) => {
                        current_dl_dir = new_settings.download_dir.clone();
                        tracker.clear();
                        // Cancel all in-flight background add/resolve tasks bound to the old session
                        // so they cannot race with the new session or overwrite session.json.
                        session_cancel.cancel();
                        session_cancel = SessionCancel::new();
                        push_log_bi_locked(
                            &snapshot,
                            LogLevel::Info,
                            "Перезапуск сессии с новыми настройками...".to_string(),
                            "Restarting session with updated settings...".to_string(),
                        );
                        if let Ok(mut g) = api_slot.write() {
                            *g = None;
                        }
                        if let Some((old_session, _)) = session_opt.take() {
                            old_session.stop().await;
                        }
                        match create_session(
                            &new_settings,
                            missing_hashes.clone(),
                            tracker.storage_registry.clone(),
                        )
                        .await {
                            Ok(session) => {
                                let port = session.listen_addr().map(|a| a.port());
                                let api = Api::new(session.clone(), None);
                                if let Ok(mut g) = api_slot.write() {
                                    *g = Some(api.clone());
                                }
                                let port_str_ru = port
                                    .map(|p| p.to_string())
                                    .unwrap_or_else(|| "авто".to_string());
                                let port_str_en = port
                                    .map(|p| p.to_string())
                                    .unwrap_or_else(|| "auto".to_string());
                                push_log_bi_locked(
                                    &snapshot,
                                    LogLevel::Success,
                                    format!("Сессия перезапущена (порт: {port_str_ru})"),
                                    format!("Session restarted (port: {port_str_en})"),
                                );
                                if let Ok(mut s) = snapshot.write() {
                                    s.ready = true;
                                    s.startup_error = None;
                                    s.dht_enabled = new_settings.enable_dht;
                                    s.listen_port = port;
                                }
                                let dir_c = current_dl_dir.clone();
                                let snap_c = snapshot.clone();
                                let _ = tokio::task::spawn_blocking(move || {
                                    update_disk_snapshot(&snap_c, &dir_c);
                                })
                                .await;
                                last_disk_check = Some(Instant::now());
                                let dht_port = session.get_dht().map(|d| d.listen_addr().port());
                                spawn_port_forwarder(
                                    port,
                                    new_settings.enable_upnp,
                                    new_settings.enable_utp,
                                    dht_port,
                                    snapshot.clone(),
                                    session_cancel.clone(),
                                );
                                session_opt = Some((session, api));
                            }
                            Err(e) => {
                                let msg_ru = format!("Ошибка перезапуска сессии: {e:#}");
                                let msg_en = format!("Failed to restart session: {e:#}");
                                push_log_bi_locked(
                                    &snapshot,
                                    LogLevel::Error,
                                    msg_ru.clone(),
                                    msg_en.clone(),
                                );
                                if let Ok(mut s) = snapshot.write() {
                                    s.ready = false;
                                    s.startup_error = Some(if is_en_settings(&settings_lock) {
                                        msg_en
                                    } else {
                                        msg_ru
                                    });
                                    s.torrents.clear();
                                    s.total_download_bps = 0.0;
                                    s.total_upload_bps = 0.0;
                                    s.total_live_peers = 0;
                                    s.dht_nodes = 0;
                                    s.listen_port = None;
                                    s.port_forwarded = None;
                                    s.port_behind_cgnat = false;
                                    s.external_ip = None;
                                    s.port_forward_status.clear();
                                    s.port_forward_status_en.clear();
                                }
                            }
                        }
                        notify.notify_one();
                    }
                    other => {
                        let Some((ref session, ref api)) = session_opt else {
                            let err_ru = "Движок не запущен".to_string();
                            let err_en = "Engine is not running".to_string();
                            push_log_bi_locked(
                                &snapshot,
                                LogLevel::Error,
                                err_ru.clone(),
                                err_en.clone(),
                            );
                            let err = if is_en_settings(&settings_lock) {
                                err_en
                            } else {
                                err_ru
                            };
                            match other {
                                EngineCommand::AddTorrentBytes { reply: Some(tx), .. } => {
                                    let _ = tx.send(Err(err));
                                }
                                EngineCommand::UpdateOnlyFiles { reply: Some(tx), .. } => {
                                    let _ = tx.send(Err(err));
                                }
                                EngineCommand::PauseMany { reply: Some(tx), .. }
                                | EngineCommand::ResumeMany { reply: Some(tx), .. }
                                | EngineCommand::PauseAll { reply: Some(tx) }
                                | EngineCommand::ResumeAll { reply: Some(tx) }
                                | EngineCommand::ReannounceMany { reply: Some(tx), .. }
                                | EngineCommand::RedownloadMany { reply: Some(tx), .. }
                                | EngineCommand::DeleteMany { reply: Some(tx), .. } => {
                                    let _ = tx.send(Err(err));
                                }
                                EngineCommand::AddMagnetOrUrl { .. }
                                | EngineCommand::AddTorrentBytes { reply: None, .. } => {
                                    push_toast_locked(&pending_toasts, err, "err");
                                }
                                _ => {}
                            }
                            continue;
                        };
                        let cmd_ctx = SessionCmdCtx {
                            settings_lock: &settings_lock,
                            snapshot: &snapshot,
                            pending_toasts: &pending_toasts,
                            notify: &notify,
                            session_cancel: &session_cancel,
                            missing_hashes: &missing_hashes,
                            storage_registry: &tracker.storage_registry,
                        };
                        let sync_reply = handle_session_command(session, other, &cmd_ctx).await;
                        if let Some(reply) = sync_reply {
                            last_idle_refresh = Some(Instant::now());
                            has_active_work = refresh_snapshot(
                                session,
                                api,
                                &settings_lock,
                                &snapshot,
                                &missing_hashes,
                                false,
                                &mut tracker,
                            );
                            match reply {
                                SyncCommandReply::Files(tx, res) => {
                                    let _ = tx.send(res);
                                }
                                SyncCommandReply::Action(tx, res) => {
                                    let _ = tx.send(res);
                                }
                            }
                        }
                    }
                }
            }
            _ = tick.tick() => {
                if last_disk_check.is_none_or(|t| t.elapsed() >= Duration::from_secs(10)) {
                    last_disk_check = Some(Instant::now());
                    let dir_c = current_dl_dir.clone();
                    let snap_c = snapshot.clone();
                    tokio::task::spawn_blocking(move || {
                        update_disk_snapshot(&snap_c, &dir_c);
                    });

                    // Periodically detect if a completed torrent's files were deleted while
                    // the app is open (e.g. while paused), marking it "Missing" instead of re-downloading.
                    if let Some((ref session, _)) = session_opt {
                        let candidates: Vec<(usize, String, String, Arc<ManagedTorrent>)> = {
                            let completed_meta: HashSet<String> = settings_lock
                                .read()
                                .map(|s| {
                                    s.torrent_meta
                                        .iter()
                                        .filter(|(_, m)| m.completed)
                                        .map(|(h, _)| h.to_ascii_lowercase())
                                        .collect()
                                })
                                .unwrap_or_default();
                            let already_missing: HashSet<String> = missing_hashes
                                .read()
                                .map(|m| m.clone())
                                .unwrap_or_default();
                            session.with_torrents(|iter| {
                                iter.filter_map(|(id, h)| {
                                    let hash = h.info_hash().as_string().to_ascii_lowercase();
                                    if already_missing.contains(&hash) {
                                        return None;
                                    }
                                    let st = h.stats();
                                    // Never flag an actively downloading/initializing torrent as missing
                                    // (e.g. right after selecting additional files in UpdateOnlyFiles).
                                    let should_check = st.finished
                                        || (matches!(st.state, TorrentStatsState::Paused)
                                            && completed_meta.contains(&hash));
                                    if should_check {
                                        let name = h.name().unwrap_or_else(|| hash.clone());
                                        Some((id, hash, name, h.clone()))
                                    } else {
                                        None
                                    }
                                })
                                .collect()
                            })
                        };
                        if !candidates.is_empty() {
                            let sess_c = session.clone();
                            let miss_c = missing_hashes.clone();
                            let snap_c = snapshot.clone();
                            let notify_c = notify.clone();
                            tokio::spawn(async move {
                                let newly_missing = tokio::task::spawn_blocking(move || {
                                    candidates
                                        .into_iter()
                                        .filter(|(_, _, _, h)| {
                                            !handle_has_all_selected_files_on_disk(h)
                                        })
                                        .collect::<Vec<_>>()
                                })
                                .await
                                .unwrap_or_default();
                                if !newly_missing.is_empty() {
                                    for (id, hash, name, h) in newly_missing {
                                        if let Ok(mut m) = miss_c.write() {
                                            m.insert(hash);
                                        }
                                        let _ = sess_c.pause(&h).await;
                                        push_log_bi_locked(
                                            &snap_c,
                                            LogLevel::Warn,
                                            format!(
                                                "Файл утерян #{id}: {name} (отсутствует в папке загрузки)"
                                            ),
                                            format!(
                                                "Missing files #{id}: {name} (not found in download folder)"
                                            ),
                                        );
                                    }
                                    notify_c.notify_one();
                                }
                            });
                        }
                    }
                }
                if let Some((ref session, ref api)) = session_opt {
                    // When completely idle, throttle polling to once every ~2s to keep idle CPU near 0%
                    if !has_active_work
                        && last_idle_refresh.is_some_and(|t| t.elapsed() < Duration::from_millis(1900))
                    {
                        continue;
                    }
                    last_idle_refresh = Some(Instant::now());
                    let record_history = last_history_sample
                        .is_none_or(|t| t.elapsed() >= Duration::from_secs(1));
                    if record_history {
                        last_history_sample = Some(Instant::now());
                    }
                    has_active_work = refresh_snapshot(
                        session,
                        api,
                        &settings_lock,
                        &snapshot,
                        &missing_hashes,
                        record_history,
                        &mut tracker,
                    );
                }
            }
            _ = notify.notified() => {
                if let Some((ref session, ref api)) = session_opt {
                    last_idle_refresh = Some(Instant::now());
                    has_active_work = refresh_snapshot(
                        session,
                        api,
                        &settings_lock,
                        &snapshot,
                        &missing_hashes,
                        false,
                        &mut tracker,
                    );
                }
            }
        }
    }
}

enum SyncCommandReply {
    Files(oneshot::Sender<Result<usize, String>>, Result<usize, String>),
    Action(oneshot::Sender<Result<(), String>>, Result<(), String>),
}

struct SessionCmdCtx<'a> {
    settings_lock: &'a Arc<RwLock<Settings>>,
    snapshot: &'a Arc<RwLock<EngineSnapshot>>,
    pending_toasts: &'a Arc<Mutex<VecDeque<(String, String)>>>,
    notify: &'a Arc<Notify>,
    session_cancel: &'a SessionCancel,
    missing_hashes: &'a Arc<RwLock<HashSet<String>>>,
    storage_registry: &'a StorageHandleRegistry,
}

async fn handle_session_command(
    session: &Arc<Session>,
    cmd: EngineCommand,
    ctx: &SessionCmdCtx<'_>,
) -> Option<SyncCommandReply> {
    let settings_lock = ctx.settings_lock;
    let snapshot = ctx.snapshot;
    let pending_toasts = ctx.pending_toasts;
    let notify = ctx.notify;
    let session_cancel = ctx.session_cancel;
    let missing_hashes = ctx.missing_hashes;
    let storage_registry = ctx.storage_registry;
    match cmd {
        EngineCommand::AddTorrentBytes {
            bytes,
            output_folder,
            only_files,
            paused,
            overwrite,
            display_name,
            category,
            comment,
            created_by,
            recent_dir,
            is_private,
            reply,
        } => {
            let session = session.clone();
            let settings_lock = settings_lock.clone();
            let snapshot = snapshot.clone();
            let pending_toasts = pending_toasts.clone();
            let notify = notify.clone();
            let cancel = session_cancel.clone();
            let storage_registry = storage_registry.clone();
            tokio::spawn(async move {
                if cancel.is_cancelled() {
                    if let Some(tx) = reply {
                        let _ = tx.send(Err(if is_en_settings(&settings_lock) {
                            "Session was restarted".to_string()
                        } else {
                            "Сессия была перезапущена".to_string()
                        }));
                    }
                    return;
                }
                let (default_dir, auto_pub) = settings_lock
                    .read()
                    .map(|s| (s.download_dir.clone(), s.auto_public_trackers))
                    .unwrap_or_else(|_| (PathBuf::from("Downloads"), true));
                let registered_prev: Option<(String, Option<(PathBuf, bool)>)> =
                    crate::torrent_creator::parse_torrent_bytes(&bytes)
                        .ok()
                        .map(|parsed| {
                            let prev = storage_registry.get_folder(&parsed.info_hash);
                            let target_folder = output_folder
                                .as_deref()
                                .map(PathBuf::from)
                                .unwrap_or(default_dir);
                            storage_registry.register_folder(
                                parsed.info_hash.clone(),
                                target_folder,
                                overwrite,
                            );
                            (parsed.info_hash, prev)
                        });
                let restore_registered = || {
                    if let Some((ref hash, ref prev)) = registered_prev {
                        match prev {
                            Some((folder, allow_ov)) => storage_registry.register_folder(
                                hash.clone(),
                                folder.clone(),
                                *allow_ov,
                            ),
                            None => storage_registry.remove_folder(hash),
                        }
                    }
                };
                let opts = AddTorrentOptions {
                    paused,
                    only_files,
                    overwrite,
                    output_folder,
                    trackers: fallback_trackers_for(auto_pub, is_private),
                    ..Default::default()
                };
                let add_res = tokio::select! {
                    biased;
                    _ = cancel.cancelled() => {
                        restore_registered();
                        if let Some(tx) = reply {
                            let _ = tx.send(Err(if is_en_settings(&settings_lock) {
                                "Cancelled due to session restart".to_string()
                            } else {
                                "Добавление отменено из-за перезапуска сессии".to_string()
                            }));
                        }
                        return;
                    }
                    res = session.add_torrent(AddTorrent::from_bytes(bytes), Some(opts)) => res,
                };
                if cancel.is_cancelled() {
                    restore_registered();
                    if let Some(tx) = reply {
                        let _ = tx.send(Err(if is_en_settings(&settings_lock) {
                            "Cancelled due to session restart".to_string()
                        } else {
                            "Добавление отменено из-за перезапуска сессии".to_string()
                        }));
                    }
                    return;
                }
                let outcome = match add_res {
                    Ok(AddTorrentResponse::Added(id, handle)) => {
                        let name = handle.name().unwrap_or(display_name);
                        let info_hash = handle.info_hash().as_string();
                        let to_save = if let Ok(mut s) = settings_lock.write() {
                            s.torrent_meta.insert(
                                info_hash.clone(),
                                TorrentUserMeta {
                                    category,
                                    added_at: Utc::now(),
                                    comment,
                                    created_by,
                                    completed: false,
                                },
                            );
                            if let Some(ref f) = recent_dir {
                                s.record_recent_dir(f);
                            }
                            Some(s.clone())
                        } else {
                            None
                        };
                        if let Some(s) = to_save {
                            let _ = tokio::task::spawn_blocking(move || s.save()).await;
                        }
                        let msg_ru = format!("Добавлен торрент #{id}: {name}");
                        let msg_en = format!("Added torrent #{id}: {name}");
                        push_log_bi_locked(&snapshot, LogLevel::Success, msg_ru, msg_en);
                        Ok(AddTorrentOutcome::Added {
                            id,
                            name,
                            info_hash,
                        })
                    }
                    Ok(AddTorrentResponse::AlreadyManaged(id, handle)) => {
                        restore_registered();
                        let name = handle.name().unwrap_or(display_name);
                        let msg_ru = format!("Торрент уже в списке (#{id}): {name}");
                        let msg_en = format!("Torrent already in list (#{id}): {name}");
                        push_log_bi_locked(&snapshot, LogLevel::Warn, msg_ru.clone(), msg_en.clone());
                        if reply.is_none() {
                            push_toast_locked(
                                &pending_toasts,
                                if is_en_settings(&settings_lock) {
                                    msg_en
                                } else {
                                    msg_ru
                                },
                                "warn",
                            );
                        }
                        Ok(AddTorrentOutcome::AlreadyManaged { id, name })
                    }
                    Ok(AddTorrentResponse::ListOnly(_)) => {
                        restore_registered();
                        Err(if is_en_settings(&settings_lock) {
                            "Unexpected engine response (list_only)".to_string()
                        } else {
                            "Неожиданный ответ движка (list_only)".to_string()
                        })
                    }
                    Err(e) => {
                        restore_registered();
                        let msg_ru = format!("Ошибка добавления «{display_name}»: {e:#}");
                        let msg_en = format!("Failed to add \"{display_name}\": {e:#}");
                        push_log_bi_locked(
                            &snapshot,
                            LogLevel::Error,
                            msg_ru.clone(),
                            msg_en.clone(),
                        );
                        let msg = if is_en_settings(&settings_lock) {
                            msg_en
                        } else {
                            msg_ru
                        };
                        if reply.is_none() {
                            push_toast_locked(&pending_toasts, msg.clone(), "err");
                        }
                        Err(msg)
                    }
                };
                notify.notify_one();
                if let Some(tx) = reply {
                    // If HTTP caller timed out before completion, surface result as toast so user is notified.
                    if let Err(outcome) = tx.send(outcome) {
                        let is_en = is_en_settings(&settings_lock);
                        match outcome {
                            Ok(AddTorrentOutcome::Added { id, name, .. }) => {
                                push_toast_locked(
                                    &pending_toasts,
                                    if is_en {
                                        format!("Added torrent #{id}: {name}")
                                    } else {
                                        format!("Добавлен торрент #{id}: {name}")
                                    },
                                    "ok",
                                );
                            }
                            Ok(AddTorrentOutcome::AlreadyManaged { id, name }) => {
                                push_toast_locked(
                                    &pending_toasts,
                                    if is_en {
                                        format!("Torrent already in list (#{id}): {name}")
                                    } else {
                                        format!("Торрент уже в списке (#{id}): {name}")
                                    },
                                    "warn",
                                );
                            }
                            Err(err_msg) => {
                                push_toast_locked(&pending_toasts, err_msg, "err");
                            }
                        }
                    }
                }
            });
            None
        }
        EngineCommand::AddMagnetOrUrl {
            uri,
            base_folder,
            create_subfolder,
            paused,
            overwrite,
            category,
        } => {
            let session = session.clone();
            let settings_lock = settings_lock.clone();
            let snapshot = snapshot.clone();
            let pending_toasts = pending_toasts.clone();
            let notify = notify.clone();
            let cancel = session_cancel.clone();
            let storage_registry = storage_registry.clone();
            tokio::spawn(async move {
                if cancel.is_cancelled() {
                    return;
                }
                // Fast duplicate check before touching the network or disk.
                if let Some(hash) = crate::server::extract_info_hash(&uri)
                    && let Ok(id_or_hash) = TorrentIdOrHash::parse(&hash)
                    && let Some(existing) = session.get(id_or_hash)
                {
                    let name = existing
                        .name()
                        .unwrap_or_else(|| existing.info_hash().as_string());
                    let msg_ru = format!("Торрент уже в списке (#{}): {name}", existing.id());
                    let msg_en = format!("Torrent already in list (#{}): {name}", existing.id());
                    push_log_bi_locked(&snapshot, LogLevel::Warn, msg_ru.clone(), msg_en.clone());
                    push_toast_locked(
                        &pending_toasts,
                        if is_en_settings(&settings_lock) {
                            msg_en
                        } else {
                            msg_ru
                        },
                        "warn",
                    );
                    notify.notify_one();
                    return;
                }

                let short_uri = truncate_str(&uri, 90);
                push_log_bi_locked(
                    &snapshot,
                    LogLevel::Info,
                    format!("Добавление ссылки: {short_uri}"),
                    format!("Adding link: {short_uri}"),
                );

                // Resolve metadata first with timeout + session cancellation so dead magnet links
                // cannot leak background tasks or overwrite a restarted session's persistence file.
                let list_opts = AddTorrentOptions {
                    list_only: true,
                    ..Default::default()
                };
                let resolve_res = tokio::select! {
                    biased;
                    _ = cancel.cancelled() => return,
                    res = tokio::time::timeout(
                        MAGNET_RESOLVE_TIMEOUT,
                        session.add_torrent(AddTorrent::from_url(uri.clone()), Some(list_opts)),
                    ) => res,
                };
                if cancel.is_cancelled() {
                    return;
                }
                let resolved = match resolve_res {
                    Err(_) => {
                        let secs = MAGNET_RESOLVE_TIMEOUT.as_secs();
                        let short = truncate_str(&uri, 72);
                        let msg_ru = format!("Таймаут получения метаданных ({secs} с): {short}");
                        let msg_en = format!("Metadata lookup timed out ({secs}s): {short}");
                        push_log_bi_locked(
                            &snapshot,
                            LogLevel::Error,
                            msg_ru.clone(),
                            msg_en.clone(),
                        );
                        push_toast_locked(
                            &pending_toasts,
                            if is_en_settings(&settings_lock) {
                                msg_en
                            } else {
                                msg_ru
                            },
                            "err",
                        );
                        notify.notify_one();
                        return;
                    }
                    Ok(Ok(AddTorrentResponse::ListOnly(list))) => list,
                    Ok(Ok(AddTorrentResponse::AlreadyManaged(id, handle))) => {
                        let name = handle
                            .name()
                            .unwrap_or_else(|| handle.info_hash().as_string());
                        let msg_ru = format!("Торрент уже в списке (#{id}): {name}");
                        let msg_en = format!("Torrent already in list (#{id}): {name}");
                        push_log_bi_locked(
                            &snapshot,
                            LogLevel::Warn,
                            msg_ru.clone(),
                            msg_en.clone(),
                        );
                        push_toast_locked(
                            &pending_toasts,
                            if is_en_settings(&settings_lock) {
                                msg_en
                            } else {
                                msg_ru
                            },
                            "warn",
                        );
                        notify.notify_one();
                        return;
                    }
                    Ok(Ok(AddTorrentResponse::Added(id, handle))) => {
                        let name = handle
                            .name()
                            .unwrap_or_else(|| handle.info_hash().as_string());
                        let msg_ru = format!("Добавлен торрент #{id}: {name}");
                        let msg_en = format!("Added torrent #{id}: {name}");
                        push_log_bi_locked(
                            &snapshot,
                            LogLevel::Success,
                            msg_ru.clone(),
                            msg_en.clone(),
                        );
                        push_toast_locked(
                            &pending_toasts,
                            if is_en_settings(&settings_lock) {
                                msg_en
                            } else {
                                msg_ru
                            },
                            "ok",
                        );
                        notify.notify_one();
                        return;
                    }
                    Ok(Err(e)) => {
                        let msg_ru = format!("Ошибка добавления ссылки: {e:#}");
                        let msg_en = format!("Failed to add link: {e:#}");
                        push_log_bi_locked(
                            &snapshot,
                            LogLevel::Error,
                            msg_ru.clone(),
                            msg_en.clone(),
                        );
                        push_toast_locked(
                            &pending_toasts,
                            if is_en_settings(&settings_lock) {
                                msg_en
                            } else {
                                msg_ru
                            },
                            "err",
                        );
                        notify.notify_one();
                        return;
                    }
                };

                let (default_dir, auto_pub) = settings_lock
                    .read()
                    .map(|s| (s.download_dir.clone(), s.auto_public_trackers))
                    .unwrap_or_else(|_| (PathBuf::from("Downloads"), true));

                let info_hash_str = resolved.info_hash.as_string();
                let resolved_name = resolved
                    .info
                    .name()
                    .map(|n| n.into_owned())
                    .filter(|s| !s.trim().is_empty())
                    .or_else(|| crate::server::extract_magnet_dn(&uri))
                    .unwrap_or_else(|| info_hash_str.clone());
                // Check presence of `info.files` rather than count == 1 so a multi-file folder
                // containing a single file keeps its full folder name (e.g. "Movie.2026.1080p").
                let is_single_file = resolved.info.info().files.is_none();
                let is_private = resolved.info.info().private;

                let final_folder = crate::server::resolve_target_folder(
                    base_folder,
                    &default_dir,
                    &resolved_name,
                    is_single_file,
                    create_subfolder,
                );

                let (comment, created_by) =
                    crate::torrent_creator::parse_torrent_bytes(&resolved.torrent_bytes)
                        .map(|m| (m.comment, m.created_by))
                        .unwrap_or_default();

                let initial_peers = if resolved.seen_peers.is_empty() {
                    None
                } else {
                    Some(resolved.seen_peers)
                };

                let target_folder_path = final_folder
                    .as_deref()
                    .map(PathBuf::from)
                    .unwrap_or_else(|| default_dir.clone());
                let prev_folder = storage_registry.get_folder(&info_hash_str);
                storage_registry.register_folder(
                    info_hash_str.clone(),
                    target_folder_path,
                    overwrite,
                );
                let restore_registered = || match &prev_folder {
                    Some((folder, allow_ov)) => storage_registry.register_folder(
                        info_hash_str.clone(),
                        folder.clone(),
                        *allow_ov,
                    ),
                    None => storage_registry.remove_folder(&info_hash_str),
                };

                let add_opts = AddTorrentOptions {
                    paused,
                    overwrite,
                    output_folder: final_folder,
                    only_files: resolved.only_files,
                    initial_peers,
                    trackers: fallback_trackers_for(auto_pub, is_private),
                    ..Default::default()
                };

                let add_res = tokio::select! {
                    biased;
                    _ = cancel.cancelled() => {
                        restore_registered();
                        return;
                    }
                    res = session.add_torrent(AddTorrent::from_bytes(resolved.torrent_bytes), Some(add_opts)) => res,
                };
                if cancel.is_cancelled() {
                    restore_registered();
                    return;
                }

                match add_res {
                    Ok(AddTorrentResponse::Added(id, handle)) => {
                        let name = handle.name().unwrap_or(resolved_name);
                        let hash = handle.info_hash().as_string();
                        let to_save = if let Ok(mut s) = settings_lock.write() {
                            s.torrent_meta.insert(
                                hash,
                                TorrentUserMeta {
                                    category,
                                    added_at: Utc::now(),
                                    comment,
                                    created_by,
                                    completed: false,
                                },
                            );
                            Some(s.clone())
                        } else {
                            None
                        };
                        if let Some(s) = to_save {
                            let _ = tokio::task::spawn_blocking(move || s.save()).await;
                        }
                        let msg_ru = format!("Добавлен торрент #{id}: {name}");
                        let msg_en = format!("Added torrent #{id}: {name}");
                        push_log_bi_locked(
                            &snapshot,
                            LogLevel::Success,
                            msg_ru.clone(),
                            msg_en.clone(),
                        );
                        push_toast_locked(
                            &pending_toasts,
                            if is_en_settings(&settings_lock) {
                                msg_en
                            } else {
                                msg_ru
                            },
                            "ok",
                        );
                    }
                    Ok(AddTorrentResponse::AlreadyManaged(id, handle)) => {
                        restore_registered();
                        let name = handle.name().unwrap_or(resolved_name);
                        let msg_ru = format!("Торрент уже в списке (#{id}): {name}");
                        let msg_en = format!("Torrent already in list (#{id}): {name}");
                        push_log_bi_locked(
                            &snapshot,
                            LogLevel::Warn,
                            msg_ru.clone(),
                            msg_en.clone(),
                        );
                        push_toast_locked(
                            &pending_toasts,
                            if is_en_settings(&settings_lock) {
                                msg_en
                            } else {
                                msg_ru
                            },
                            "warn",
                        );
                    }
                    Ok(AddTorrentResponse::ListOnly(_)) => {
                        restore_registered();
                    }
                    Err(e) => {
                        restore_registered();
                        let msg_ru = format!("Ошибка добавления «{resolved_name}»: {e:#}");
                        let msg_en = format!("Failed to add \"{resolved_name}\": {e:#}");
                        push_log_bi_locked(
                            &snapshot,
                            LogLevel::Error,
                            msg_ru.clone(),
                            msg_en.clone(),
                        );
                        push_toast_locked(
                            &pending_toasts,
                            if is_en_settings(&settings_lock) {
                                msg_en
                            } else {
                                msg_ru
                            },
                            "err",
                        );
                    }
                }
                notify.notify_one();
            });
            None
        }
        EngineCommand::PauseMany { ids, reply } => {
            for id in ids {
                if let Some(h) = session.get(TorrentIdOrHash::Id(id)) {
                    let _ = session.pause(&h).await;
                }
            }
            if let Some(tx) = reply {
                return Some(SyncCommandReply::Action(tx, Ok(())));
            }
            notify.notify_one();
            None
        }
        EngineCommand::ResumeMany { ids, reply } => {
            let mut errors = Vec::new();
            for id in ids {
                if let Some(h) = session.get(TorrentIdOrHash::Id(id)) {
                    let hash = h.info_hash().as_string().to_ascii_lowercase();
                    let is_missing = missing_hashes
                        .read()
                        .is_ok_and(|m| m.contains(&hash));
                    if is_missing {
                        let h_chk = h.clone();
                        let restored = tokio::task::spawn_blocking(move || {
                            handle_has_all_selected_files_on_disk(&h_chk)
                        })
                        .await
                        .unwrap_or(false);
                        if !restored {
                            let name = h.name().unwrap_or(hash);
                            let is_en = settings_lock
                                .read()
                                .map(|s| s.language == crate::settings::Language::En)
                                .unwrap_or(false);
                            errors.push(if is_en {
                                format!(
                                    "Missing files: {name} (restore the files or choose 'Re-download')"
                                )
                            } else {
                                format!(
                                    "Файл утерян: {name} (верните файл в папку или выберите «Скачать заново»)"
                                )
                            });
                            continue;
                        }
                        if let Err(e) = reattach_torrent_from_handle(
                            session,
                            id,
                            &h,
                            false,
                            missing_hashes,
                            storage_registry,
                            is_en_settings(settings_lock),
                        )
                        .await
                        {
                            errors.push(e);
                        } else {
                            push_log_bi_locked(
                                snapshot,
                                LogLevel::Success,
                                format!("Файлы восстановлены #{id}, проверка и возобновление..."),
                                format!("Files restored #{id}, verifying and resuming..."),
                            );
                        }
                        continue;
                    }
                    let _ = session.unpause(&h).await;
                }
            }
            let res = if errors.is_empty() {
                Ok(())
            } else {
                Err(errors.join("; "))
            };
            if let Some(tx) = reply {
                return Some(SyncCommandReply::Action(tx, res));
            }
            notify.notify_one();
            None
        }
        EngineCommand::PauseAll { reply } => {
            let handles: Vec<_> = session.with_torrents(|it| it.map(|(_, h)| h.clone()).collect());
            for h in handles {
                let _ = session.pause(&h).await;
            }
            push_log_bi_locked(
                snapshot,
                LogLevel::Info,
                "Все торренты на паузе".to_string(),
                "All torrents paused".to_string(),
            );
            if let Some(tx) = reply {
                return Some(SyncCommandReply::Action(tx, Ok(())));
            }
            notify.notify_one();
            None
        }
        EngineCommand::ResumeAll { reply } => {
            let handles: Vec<_> = session.with_torrents(|it| it.map(|(_, h)| h.clone()).collect());
            let mut skipped_missing = 0usize;
            for h in handles {
                let hash = h.info_hash().as_string().to_ascii_lowercase();
                if missing_hashes.read().is_ok_and(|m| m.contains(&hash)) {
                    skipped_missing += 1;
                    continue;
                }
                let _ = session.unpause(&h).await;
            }
            let (log_ru, log_en) = if skipped_missing > 0 {
                (
                    format!(
                        "Все торренты возобновлены (пропущено с утерянными файлами: {skipped_missing})"
                    ),
                    format!(
                        "All torrents resumed (skipped with missing files: {skipped_missing})"
                    ),
                )
            } else {
                (
                    "Все торренты возобновлены".to_string(),
                    "All torrents resumed".to_string(),
                )
            };
            push_log_bi_locked(snapshot, LogLevel::Info, log_ru, log_en);
            if let Some(tx) = reply {
                return Some(SyncCommandReply::Action(tx, Ok(())));
            }
            notify.notify_one();
            None
        }
        EngineCommand::RedownloadMany { ids, reply } => {
            let mut restarted = 0usize;
            let mut errors = Vec::new();
            let mut cleared_hashes = Vec::new();
            for id in ids {
                if let Some(h) = session.get(TorrentIdOrHash::Id(id)) {
                    let hash = h.info_hash().as_string().to_ascii_lowercase();
                    match reattach_torrent_from_handle(
                        session,
                        id,
                        &h,
                        false,
                        missing_hashes,
                        storage_registry,
                        is_en_settings(settings_lock),
                    )
                    .await
                    {
                        Ok(()) => {
                            restarted += 1;
                            cleared_hashes.push(hash);
                        }
                        Err(e) => errors.push(e),
                    }
                }
            }
            if !cleared_hashes.is_empty() {
                let to_save = if let Ok(mut s) = settings_lock.write() {
                    for h in cleared_hashes {
                        for (k, meta) in s.torrent_meta.iter_mut() {
                            if k.eq_ignore_ascii_case(&h) {
                                meta.completed = false;
                            }
                        }
                    }
                    Some(s.clone())
                } else {
                    None
                };
                if let Some(s) = to_save {
                    let _ = tokio::task::spawn_blocking(move || s.save()).await;
                }
            }
            if restarted > 0 {
                push_log_bi_locked(
                    snapshot,
                    LogLevel::Info,
                    format!("Запущена повторная загрузка торрентов: {restarted}"),
                    format!("Started re-downloading torrents: {restarted}"),
                );
            }
            let res = if errors.is_empty() {
                Ok(())
            } else {
                Err(errors.join("; "))
            };
            if let Some(tx) = reply {
                return Some(SyncCommandReply::Action(tx, res));
            }
            notify.notify_one();
            None
        }
        EngineCommand::ReannounceMany { ids, reply } => {
            let mut refreshed = 0usize;
            let mut errors = Vec::new();
            for id in ids {
                if let Some(h) = session.get(TorrentIdOrHash::Id(id)) {
                    let is_live = matches!(h.stats().state, TorrentStatsState::Live);
                    if is_live {
                        if let Err(e) = session.pause(&h).await {
                            errors.push(format!("#{id}: {e:#}"));
                            continue;
                        }
                        if let Err(e) = session.unpause(&h).await {
                            errors.push(format!("#{id}: {e:#}"));
                            continue;
                        }
                        refreshed += 1;
                    }
                }
            }
            if refreshed > 0 {
                push_log_bi_locked(
                    snapshot,
                    LogLevel::Info,
                    format!("Обновлён анонс трекеров и DHT (торрентов: {refreshed})"),
                    format!("Reannounced trackers and DHT (torrents: {refreshed})"),
                );
            }
            let res = if errors.is_empty() {
                Ok(())
            } else {
                Err(errors.join("; "))
            };
            if let Some(tx) = reply {
                return Some(SyncCommandReply::Action(tx, res));
            }
            notify.notify_one();
            None
        }
        EngineCommand::DeleteMany {
            ids,
            delete_files,
            reply,
        } => {
            let mut deleted_hashes = Vec::new();
            let mut deleted_count = 0usize;
            let mut errors = Vec::new();
            for id in ids {
                let hash_opt = session
                    .get(TorrentIdOrHash::Id(id))
                    .map(|h| h.info_hash().as_string());
                match session.delete(TorrentIdOrHash::Id(id), delete_files).await {
                    Ok(()) => {
                        deleted_count += 1;
                        if let Some(h) = hash_opt {
                            deleted_hashes.push(h);
                        }
                    }
                    Err(e) => {
                        let msg_ru = format!("Ошибка удаления #{id}: {e:#}");
                        let msg_en = format!("Failed to delete #{id}: {e:#}");
                        push_log_bi_locked(
                            snapshot,
                            LogLevel::Error,
                            msg_ru.clone(),
                            msg_en.clone(),
                        );
                        errors.push(if is_en_settings(settings_lock) {
                            msg_en
                        } else {
                            msg_ru
                        });
                    }
                }
            }

            if !deleted_hashes.is_empty() {
                if let Ok(mut m) = missing_hashes.write() {
                    for h in &deleted_hashes {
                        m.remove(&h.to_ascii_lowercase());
                    }
                }
                for h in &deleted_hashes {
                    storage_registry.remove_folder(h);
                }
                let to_save = if let Ok(mut s) = settings_lock.write() {
                    for h in deleted_hashes {
                        s.torrent_meta.retain(|k, _| !k.eq_ignore_ascii_case(&h));
                    }
                    Some(s.clone())
                } else {
                    None
                };
                if let Some(s) = to_save {
                    let _ = tokio::task::spawn_blocking(move || s.save()).await;
                }
            }

            if deleted_count > 0 {
                let (log_ru, log_en) = if delete_files {
                    (
                        format!("Удалено торрентов с файлами: {deleted_count}"),
                        format!("Removed torrents and files: {deleted_count}"),
                    )
                } else {
                    (
                        format!("Удалено торрентов из списка: {deleted_count}"),
                        format!("Removed torrents from list: {deleted_count}"),
                    )
                };
                push_log_bi_locked(snapshot, LogLevel::Info, log_ru, log_en);
            }

            let res = if errors.is_empty() {
                Ok(())
            } else {
                Err(errors.join("; "))
            };
            if let Some(tx) = reply {
                return Some(SyncCommandReply::Action(tx, res));
            }
            notify.notify_one();
            None
        }
        EngineCommand::UpdateOnlyFiles {
            id,
            only_files,
            reply,
        } => {
            let res = if let Some(handle) = session.get(TorrentIdOrHash::Id(id)) {
                match session.update_only_files(&handle, &only_files).await {
                    Ok(()) => {
                        // If additional unselected files were enabled, the torrent is no longer
                        // completed; clear the persisted `completed` flag so the periodic
                        // missing-files detector never falsely marks it "Missing" while downloading.
                        if !handle.stats().finished {
                            let hash_str = handle.info_hash().as_string();
                            let to_save = if let Ok(mut s) = settings_lock.write() {
                                let mut changed = false;
                                if let Some(m) = s.torrent_meta.get_mut(&hash_str)
                                    && m.completed
                                {
                                    m.completed = false;
                                    changed = true;
                                }
                                let low = hash_str.to_ascii_lowercase();
                                if low != hash_str
                                    && let Some(m) = s.torrent_meta.get_mut(&low)
                                    && m.completed
                                {
                                    m.completed = false;
                                    changed = true;
                                }
                                if changed { Some(s.clone()) } else { None }
                            } else {
                                None
                            };
                            if let Some(s) = to_save {
                                let _ = tokio::task::spawn_blocking(move || s.save()).await;
                            }
                        }
                        push_log_bi_locked(
                            snapshot,
                            LogLevel::Success,
                            format!(
                                "Обновлён выбор файлов для #{id} (выбрано: {})",
                                only_files.len()
                            ),
                            format!(
                                "Updated file selection for #{id} (selected: {})",
                                only_files.len()
                            ),
                        );
                        Ok(only_files.len())
                    }
                    Err(e) => {
                        let msg_ru = format!("Ошибка выбора файлов #{id}: {e:#}");
                        let msg_en = format!("Failed to update files #{id}: {e:#}");
                        push_log_bi_locked(
                            snapshot,
                            LogLevel::Error,
                            msg_ru.clone(),
                            msg_en.clone(),
                        );
                        Err(if is_en_settings(settings_lock) {
                            msg_en
                        } else {
                            msg_ru
                        })
                    }
                }
            } else {
                Err(if is_en_settings(settings_lock) {
                    format!("Torrent #{id} not found")
                } else {
                    format!("Торрент #{id} не найден")
                })
            };
            if let Some(tx) = reply {
                return Some(SyncCommandReply::Files(tx, res));
            }
            notify.notify_one();
            None
        }
        EngineCommand::SetRateLimits {
            download_bps,
            upload_bps,
        } => {
            session
                .ratelimits
                .set_download_bps(download_bps.and_then(NonZeroU32::new));
            session
                .ratelimits
                .set_upload_bps(upload_bps.and_then(NonZeroU32::new));
            notify.notify_one();
            None
        }
        EngineCommand::RestartSession(_)
        | EngineCommand::UpdateDownloadDir(_)
        | EngineCommand::ClearLogs
        | EngineCommand::Shutdown(_) => None,
    }
}

fn refresh_snapshot(
    session: &Arc<Session>,
    api: &Api,
    settings_lock: &Arc<RwLock<Settings>>,
    snapshot: &Arc<RwLock<EngineSnapshot>>,
    missing_hashes: &Arc<RwLock<HashSet<String>>>,
    record_history: bool,
    tracker: &mut SnapshotTracker,
) -> bool {
    let completed_notified = &mut tracker.completed_notified;
    let seen_downloading = &mut tracker.seen_downloading;
    let static_cache = &mut tracker.static_cache;
    let speed_meters = &mut tracker.speed_meters;
    let now = Instant::now();
    let missing_set: HashSet<String> = missing_hashes
        .read()
        .map(|m| m.clone())
        .unwrap_or_default();
    let mut newly_completed: Vec<(usize, String)> = Vec::new();
    let mut newly_marked_completed_hashes: Vec<String> = Vec::new();
    let mut active_ids: HashSet<usize> = HashSet::new();
    let mut fetched_by_id: HashMap<usize, u64> = HashMap::new();
    let mut any_active = false;
    let mut total_dl_bps = 0.0f64;
    let mut total_ul_bps = 0.0f64;

    let handles: Vec<_> = session.with_torrents(|iter| {
        iter.map(|(id, handle)| (id, handle.clone())).collect()
    });

    let mut torrents: Vec<TorrentView> = Vec::with_capacity(handles.len());
    for (id, handle) in handles {
        active_ids.insert(id);
            let stats = handle.stats();
            let info_hash = handle.info_hash().as_string();
            let is_missing = missing_set.contains(&info_hash.to_ascii_lowercase());
            let name = handle
                .name()
                .unwrap_or_else(|| format!("Magnet {}", &info_hash[..8.min(info_hash.len())]));

            let meters = speed_meters.entry(id).or_default();
            let (dl_bps, ul_bps, peers_live, peers_seeders, peers_connecting, peers_seen) =
                if is_missing {
                    meters.reset();
                    (0.0, 0.0, 0, 0, 0, 0)
                } else if let Some(ref live) = stats.live {
                    let fetched = live.snapshot.fetched_bytes;
                    fetched_by_id.insert(id, fetched);
                    let dl = if stats.finished {
                        meters.down.reset();
                        0.0
                    } else {
                        meters.down.update(now, fetched)
                    };
                    let ul = meters.up.update(now, stats.uploaded_bytes);
                    (
                        dl,
                        ul,
                        live.snapshot.peer_stats.live,
                        live.snapshot.peer_stats.live_seeders,
                        live.snapshot.peer_stats.connecting,
                        live.snapshot.peer_stats.seen,
                    )
                } else {
                    meters.reset();
                    (0.0, 0.0, 0, 0, 0, 0)
                };
            total_dl_bps += dl_bps;
            total_ul_bps += ul_bps;

            let display_state = if is_missing {
                TorrentDisplayState::Missing
            } else {
                match stats.state {
                    TorrentStatsState::Initializing { paused } => {
                        if paused {
                            TorrentDisplayState::Paused
                        } else {
                            any_active = true;
                            TorrentDisplayState::Initializing
                        }
                    }
                    TorrentStatsState::Paused => {
                        if stats.finished {
                            TorrentDisplayState::Completed
                        } else {
                            TorrentDisplayState::Paused
                        }
                    }
                    TorrentStatsState::Error => TorrentDisplayState::Error,
                    TorrentStatsState::Live => {
                        any_active = true;
                        if stats.finished {
                            TorrentDisplayState::Seeding
                        } else {
                            TorrentDisplayState::Downloading
                        }
                    }
                }
            };

            let progress = if is_missing {
                0.0
            } else if stats.total_bytes > 0 {
                (stats.progress_bytes as f64 / stats.total_bytes as f64).clamp(0.0, 1.0) as f32
            } else if stats.finished {
                1.0
            } else {
                0.0
            };

            let eta_secs = if is_missing {
                None
            } else if stats.finished {
                Some(0)
            } else if dl_bps > 1.0 && stats.total_bytes > stats.progress_bytes {
                let remaining = (stats.total_bytes - stats.progress_bytes) as f64;
                Some((remaining / dl_bps) as u64)
            } else {
                None
            };

            let ratio_denom = if stats.progress_bytes > 0 {
                stats.progress_bytes
            } else if stats.finished {
                stats.total_bytes
            } else {
                0
            };
            let ratio = if ratio_denom > 0 {
                stats.uploaded_bytes as f64 / ratio_denom as f64
            } else {
                0.0
            };

            let meta_guard = handle.metadata.load();
            let meta_file_count = meta_guard.as_ref().map(|m| m.file_infos.len()).unwrap_or(0);
            let cache_valid = static_cache.get(&id).is_some_and(|c| {
                c.info_hash == info_hash && c.file_count == meta_file_count && c.name == name
            });

            if !cache_valid {
                let mut file_entries = Vec::new();
                let mut total_pieces = 0u32;
                if let Some(meta) = meta_guard.as_ref() {
                    total_pieces = meta.lengths().total_pieces();
                    for (fidx, fi) in meta.file_infos.iter().enumerate() {
                        if fi.attrs.padding {
                            continue;
                        }
                        let path = fi.relative_filename.to_string_lossy().into_owned();
                        let media = is_media_file(&path);
                        file_entries.push((fidx, path, fi.len, media));
                    }
                }

                let mut trackers: Vec<String> = handle
                    .shared()
                    .trackers
                    .iter()
                    .map(|u| u.to_string())
                    .collect();
                trackers.sort();

                let mut magnet_uri = format!(
                    "magnet:?xt=urn:btih:{}&dn={}",
                    info_hash,
                    urlencoding::encode(&name)
                );
                for tr in trackers.iter().take(8) {
                    magnet_uri.push_str("&tr=");
                    magnet_uri.push_str(&urlencoding::encode(tr));
                }

                static_cache.insert(
                    id,
                    CachedTorrentStatic {
                        info_hash: info_hash.clone(),
                        name: name.clone(),
                        file_count: meta_file_count,
                        total_pieces,
                        output_folder: handle.output_folder().to_string_lossy().into_owned(),
                        trackers,
                        magnet_uri,
                        file_entries,
                    },
                );
            }

            let cached = &static_cache[&id];
            let only_files = handle.only_files();
            let mut files = Vec::with_capacity(cached.file_entries.len());
            let mut primary_media: Option<(usize, String, u64)> = None;
            let hash_lower = info_hash.to_ascii_lowercase();

            for (fidx, path, len, media) in &cached.file_entries {
                let downloaded = stats.file_progress.get(*fidx).copied().unwrap_or(0);
                let included = only_files
                    .as_ref()
                    .map(|o| o.contains(fidx))
                    .unwrap_or(true);
                // As soon as an individual file finishes downloading, drop any GENERIC_WRITE
                // handle on it so Windows immediately lets the user run .exe or open archives.
                if !is_missing && *len > 0 && downloaded >= *len {
                    tracker.storage_registry.release_file_writable(&hash_lower, *fidx);
                }
                if *media
                    && included
                    && primary_media.as_ref().is_none_or(|(_, _, sz)| *len > *sz)
                {
                    primary_media = Some((*fidx, path.clone(), *len));
                }
                files.push(FileEntryView {
                    index: *fidx,
                    path: path.clone(),
                    size: *len,
                    downloaded: downloaded.min(*len),
                    included,
                    is_media: *media,
                });
            }

            // Release write handles on completed/seeding torrents, and release all handles
            // when paused, completed, missing, errored, or idle seeding (0 B/s upload).
            if is_missing
                || matches!(
                    display_state,
                    TorrentDisplayState::Paused
                        | TorrentDisplayState::Completed
                        | TorrentDisplayState::Error
                )
            {
                tracker.storage_registry.release_all(&hash_lower);
            } else if stats.finished {
                if ul_bps < 1.0 {
                    tracker.storage_registry.release_all(&hash_lower);
                } else {
                    tracker.storage_registry.release_writable(&hash_lower);
                }
            }

            let error_message = if is_missing {
                Some(if is_en_settings(settings_lock) {
                    "Missing files — not found in download folder".to_string()
                } else {
                    "Файл утерян — отсутствует в папке загрузки".to_string()
                })
            } else {
                stats.error
            };
            let finished = !is_missing && stats.finished;
            if finished {
                newly_marked_completed_hashes.push(info_hash.to_ascii_lowercase());
            }

        torrents.push(TorrentView {
                id,
                info_hash,
                name,
                state: display_state,
                error_message,
                total_bytes: stats.total_bytes,
                downloaded_bytes: if is_missing { 0 } else { stats.progress_bytes },
                uploaded_bytes: stats.uploaded_bytes,
                progress,
                finished,
                download_speed_bps: dl_bps,
                upload_speed_bps: ul_bps,
                eta_secs,
                ratio,
                peers_live,
                peers_seeders,
                peers_connecting,
                peers_seen,
                total_pieces: cached.total_pieces,
                output_folder: cached.output_folder.clone(),
                trackers: cached.trackers.clone(),
                files,
                magnet_uri: cached.magnet_uri.clone(),
                primary_media_file: primary_media.map(|(i, p, _)| (i, p)),
            });
    }

    static_cache.retain(|id, _| active_ids.contains(id));
    speed_meters.retain(|id, _| active_ids.contains(id));
    completed_notified.retain(|id| active_ids.contains(id));
    seen_downloading.retain(|id| active_ids.contains(id));

    if !newly_marked_completed_hashes.is_empty() {
        let needs_save = settings_lock.read().is_ok_and(|s| {
            newly_marked_completed_hashes
                .iter()
                .any(|h| s.torrent_meta.get(h).is_none_or(|m| !m.completed))
        });
        if needs_save
            && let Ok(mut s) = settings_lock.write()
        {
            let mut changed = false;
            for h in newly_marked_completed_hashes {
                let entry = s.torrent_meta.entry(h).or_default();
                if !entry.completed {
                    entry.completed = true;
                    changed = true;
                }
            }
            if changed {
                let to_save = s.clone();
                tokio::task::spawn_blocking(move || {
                    let _ = to_save.save();
                });
            }
        }
    }

    for t in &torrents {
        if !t.finished {
            completed_notified.remove(&t.id);
            if t.state == TorrentDisplayState::Downloading {
                seen_downloading.insert(t.id);
            }
        } else if !completed_notified.contains(&t.id) {
            let fetched = fetched_by_id.get(&t.id).copied().unwrap_or(0);
            completed_notified.insert(t.id);
            if seen_downloading.remove(&t.id) || fetched > 0 {
                newly_completed.push((t.id, t.name.clone()));
            }
        }
    }

    torrents.sort_by_key(|t| t.id);

    let sess_stats = api.api_session_stats();

    let dht_nodes = api
        .api_dht_stats()
        .map(|d| d.routing_table_size + d.routing_table_size_v6)
        .unwrap_or(0);

    if let Ok(mut s) = snapshot.write() {
        s.torrents = torrents;
        s.total_download_bps = total_dl_bps;
        s.total_upload_bps = total_ul_bps;
        s.session_downloaded = sess_stats.counters.fetched_bytes;
        s.session_uploaded = sess_stats.counters.uploaded_bytes;
        s.dht_nodes = dht_nodes;
        s.listen_port = session.listen_addr().map(|a| a.port());
        s.uptime_secs = sess_stats.uptime_seconds;
        s.total_live_peers = sess_stats.peers.live;

        if record_history {
            if s.speed_history.len() >= 180 {
                s.speed_history.pop_front();
            }
            s.speed_history.push_back((total_dl_bps, total_ul_bps));
        }

        for (id, name) in newly_completed {
            if s.logs.len() >= 500 {
                s.logs.pop_front();
            }
            let now: DateTime<Local> = Local::now();
            s.logs.push_back(LogEntry {
                timestamp: now.format("%H:%M:%S").to_string(),
                level: LogLevel::Success,
                message: format!("Загрузка завершена #{id}: {name}"),
                message_en: Some(format!("Download completed #{id}: {name}")),
            });
            s.log_seq = s.log_seq.wrapping_add(1);
        }
    }

    any_active
}

fn truncate_str(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.to_string()
    } else {
        let truncated: String = s.chars().take(max_chars).collect();
        format!("{truncated}...")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fallback_trackers_respects_bep27_private_flag() {
        assert!(fallback_trackers_for(true, true).is_none());
        assert!(fallback_trackers_for(false, true).is_none());
        assert!(fallback_trackers_for(false, false).is_none());
        let pub_list = fallback_trackers_for(true, false).expect("public trackers enabled");
        assert_eq!(pub_list.len(), PUBLIC_FALLBACK_TRACKERS.len());
    }

    #[test]
    fn test_is_port_bind_error_distinguishes_socket_vs_file_permission_denied() {
        let addr_in_use = anyhow::Error::new(std::io::Error::new(
            std::io::ErrorKind::AddrInUse,
            "address in use",
        ));
        assert!(is_port_bind_error(&addr_in_use));

        let file_perm = anyhow::Error::new(std::io::Error::new(
            std::io::ErrorKind::PermissionDenied,
            "access denied",
        ))
        .context("failed to open session.json");
        assert!(!is_port_bind_error(&file_perm));

        let port_perm = anyhow::Error::new(std::io::Error::new(
            std::io::ErrorKind::PermissionDenied,
            "access denied",
        ))
        .context("failed to bind TCP listener on port 6881");
        assert!(is_port_bind_error(&port_perm));
        assert!(!is_dht_bind_error(&port_perm));

        let dht_in_use = anyhow::Error::new(std::io::Error::new(
            std::io::ErrorKind::AddrInUse,
            "os error 10048",
        ))
        .context("error binding UDP socket")
        .context("error initializing persistent DHT");
        assert!(is_dht_bind_error(&dht_in_use));
    }

    #[tokio::test]
    async fn test_create_and_seed_torrent_uploads_to_ipv4_leecher() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let tmp = std::env::temp_dir().join(format!(
            "mqtorrent_seed_e2e_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();

        // Create a 100 KiB payload file (non-multiple of 16 KiB & 64 KiB to test spare bitfield bits)
        let payload: Vec<u8> = (0..(100 * 1024)).map(|i| (i % 251) as u8).collect();
        let src_file = tmp.join("sample.bin");
        std::fs::write(&src_file, &payload).unwrap();
        let torrent_path = tmp.join("sample.bin.torrent");

        let cfg = crate::torrent_creator::CreateTorrentConfig {
            source_path: src_file.clone(),
            output_torrent_path: torrent_path.clone(),
            trackers: vec![],
            piece_size: Some(64 * 1024),
            comment: "e2e".to_string(),
            private: true,
        };
        let prog = crate::torrent_creator::CreateTorrentProgress::new();
        let ih_hex = crate::torrent_creator::create_torrent_file(&cfg, &prog).unwrap();
        let torrent_bytes = std::fs::read(&torrent_path).unwrap();

        let opts = SessionOptions {
            dht: None,
            fastresume: false,
            persistence: None,
            disable_trackers: true,
            disable_local_service_discovery: true,
            listen: Some(ListenerOptions {
                mode: ListenerMode::TcpAndUtp,
                listen_addr: SocketAddr::from((Ipv6Addr::UNSPECIFIED, 0)),
                enable_upnp_port_forwarding: false,
                ipv4_only: false,
                ..Default::default()
            }),
            connect: Some(ConnectionOptions {
                enable_tcp: true,
                proxy_url: None,
                peer_opts: Some(PeerConnectionOptions {
                    connect_timeout: Some(Duration::from_secs(10)),
                    read_write_timeout: Some(Duration::from_secs(30)),
                    keep_alive_interval: Some(Duration::from_secs(15)),
                    max_request_window: None,
                }),
            }),
            ..Default::default()
        };
        let session = Session::new_with_opts(tmp.clone(), opts).await.unwrap();
        let port = session.listen_addr().expect("listen port").port();

        let add_resp = session
            .add_torrent(
                AddTorrent::from_bytes(torrent_bytes),
                Some(AddTorrentOptions {
                    paused: false,
                    overwrite: true,
                    output_folder: Some(tmp.to_string_lossy().into_owned()),
                    ..Default::default()
                }),
            )
            .await
            .unwrap();
        let handle = add_resp.into_handle().expect("torrent handle");
        handle.wait_until_initialized().await.unwrap();
        assert!(handle.stats().finished, "seeding torrent must initialize as 100% finished");

        // Connect over IPv4 loopback simulating a 0% qBittorrent leecher
        let mut stream = tokio::net::TcpStream::connect(("127.0.0.1", port))
            .await
            .expect("IPv4 TCP connect to dual-stack [::] listener");

        let ih_bytes = hex::decode(&ih_hex).unwrap();
        let mut hs = Vec::with_capacity(68);
        hs.push(19u8);
        hs.extend_from_slice(b"BitTorrent protocol");
        // qBittorrent reserved bytes (Extended + Fast + DHT)
        hs.extend_from_slice(&[0x00, 0x00, 0x00, 0x00, 0x00, 0x18, 0x00, 0x05]);
        hs.extend_from_slice(&ih_bytes);
        hs.extend_from_slice(b"-qB5100-123456789012");
        stream.write_all(&hs).await.unwrap();

        let mut peer_hs = [0u8; 68];
        stream.read_exact(&mut peer_hs).await.unwrap();
        assert_eq!(&peer_hs[28..48], ih_bytes.as_slice());

        // Send qBittorrent-style Extended Handshake
        let ext_payload = b"d1:md11:lt_donthavei7e12:ut_holepunchi4e11:ut_metadatai2e6:ut_pexi1ee1:pi51234e4:reqqi500e1:v17:qBittorrent/5.1.0e";
        let mut ext_msg = Vec::new();
        ext_msg.extend_from_slice(&((2 + ext_payload.len()) as u32).to_be_bytes());
        ext_msg.push(20u8); // extended
        ext_msg.push(0u8); // handshake
        ext_msg.extend_from_slice(ext_payload);
        stream.write_all(&ext_msg).await.unwrap();

        // Send Interested (without sending Bitfield, like a 0% leecher)
        stream.write_all(&[0, 0, 0, 1, 2]).await.unwrap();
        // Request first 16 KiB block of piece 0
        let mut req = Vec::with_capacity(17);
        req.extend_from_slice(&13u32.to_be_bytes());
        req.push(6u8); // Request
        req.extend_from_slice(&0u32.to_be_bytes()); // piece 0
        req.extend_from_slice(&0u32.to_be_bytes()); // begin 0
        req.extend_from_slice(&16384u32.to_be_bytes()); // len 16 KiB
        stream.write_all(&req).await.unwrap();

        let mut got_bitfield = false;
        let mut got_unchoke = false;
        let mut got_piece = false;

        let read_loop = async {
            while !got_piece {
                let mut len_buf = [0u8; 4];
                stream.read_exact(&mut len_buf).await.unwrap();
                let len = u32::from_be_bytes(len_buf) as usize;
                if len == 0 {
                    continue;
                }
                let mut body = vec![0u8; len];
                stream.read_exact(&mut body).await.unwrap();
                match body[0] {
                    5 => {
                        // Bitfield for 2 pieces (100 KiB / 64 KiB): must be 0xC0 (spare bits 0)
                        assert_eq!(&body[1..], &[0xC0]);
                        got_bitfield = true;
                    }
                    1 => got_unchoke = true,
                    7 => {
                        let idx = u32::from_be_bytes(body[1..5].try_into().unwrap());
                        let begin = u32::from_be_bytes(body[5..9].try_into().unwrap());
                        assert_eq!(idx, 0);
                        assert_eq!(begin, 0);
                        assert_eq!(&body[9..], &payload[..16384]);
                        got_piece = true;
                    }
                    _ => {}
                }
            }
        };

        tokio::time::timeout(Duration::from_secs(5), read_loop)
            .await
            .expect("must receive bitfield, unchoke, and piece within 5s");
        assert!(got_bitfield && got_unchoke && got_piece);

        session.stop().await;
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_speed_meter_suppresses_socket_burst_spikes_and_decays_to_zero() {
        const MIB: u64 = 1024 * 1024;
        let mut meter = SpeedMeter::default();
        let t0 = Instant::now();

        // Steady 12 MiB/s for 5 seconds
        let mut total = 0u64;
        let mut last_bps = 0.0;
        for step in 0..=10 {
            let ts = t0 + Duration::from_millis(step * 500);
            total = step * 6 * MIB; // 12 MiB/s
            last_bps = meter.update(ts, total);
        }
        let mib_s = last_bps / MIB as f64;
        assert!(
            (10.5..=12.6).contains(&mib_s),
            "steady 12 MiB/s should settle near 12 MiB/s, got {mib_s:.2}"
        );

        // Simulate a 0.5s disk stall (0 bytes), then a 0.5s OS socket buffer drain of 15 MiB
        // (instantaneous 30 MiB/s in a 0.5s window, but true average is still ~12 MiB/s).
        let t_stall = t0 + Duration::from_millis(5500);
        let _ = meter.update(t_stall, total);
        let t_burst = t0 + Duration::from_millis(6000);
        total += 15 * MIB;
        let burst_mib_s = meter.update(t_burst, total) / MIB as f64;
        assert!(
            burst_mib_s < 15.0,
            "5s window must suppress fake 30 MiB/s socket-buffer spikes, got {burst_mib_s:.2}"
        );

        // After 2.5s of no new bytes, speed must decay cleanly to 0
        let t_idle = t_burst + Duration::from_millis(2500);
        assert_eq!(meter.update(t_idle, total), 0.0);
    }

    #[tokio::test]
    async fn test_missing_files_preflight_detects_deleted_completed_torrent_and_prevents_redownload() {
        let tmp = std::env::temp_dir().join(format!(
            "mqtorrent_missing_files_test_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&tmp);
        let dl_dir = tmp.join("downloads");
        let persist_dir = tmp.join("session");
        std::fs::create_dir_all(&dl_dir).unwrap();
        std::fs::create_dir_all(&persist_dir).unwrap();

        let payload: Vec<u8> = (0..(96 * 1024)).map(|i| (i % 199) as u8).collect();
        let src_file = dl_dir.join("movie.bin");
        std::fs::write(&src_file, &payload).unwrap();
        let torrent_path = tmp.join("movie.bin.torrent");

        let cfg = crate::torrent_creator::CreateTorrentConfig {
            source_path: src_file.clone(),
            output_torrent_path: torrent_path.clone(),
            trackers: vec![],
            piece_size: Some(64 * 1024),
            comment: String::new(),
            private: true,
        };
        let prog = crate::torrent_creator::CreateTorrentProgress::new();
        let ih_hex = crate::torrent_creator::create_torrent_file(&cfg, &prog).unwrap();
        let torrent_bytes = std::fs::read(&torrent_path).unwrap();

        // 1. First session: add & verify completed file, persist session.json + .bitv
        let missing_hashes = Arc::new(RwLock::new(HashSet::new()));
        let registry = StorageHandleRegistry::default();
        registry.register_folder(ih_hex.clone(), dl_dir.clone(), true);
        let opts1 = SessionOptions {
            dht: None,
            fastresume: true,
            persistence: Some(SessionPersistenceConfig::Json {
                folder: Some(persist_dir.clone()),
            }),
            default_storage_factory: Some(
                MissingFilesGuardStorageFactory::new(
                    missing_hashes.clone(),
                    registry.clone(),
                    dl_dir.clone(),
                )
                .boxed(),
            ),
            disable_trackers: true,
            disable_local_service_discovery: true,
            listen: None,
            ..Default::default()
        };
        let session1 = Session::new_with_opts(dl_dir.clone(), opts1).await.unwrap();
        let handle1 = session1
            .add_torrent(
                AddTorrent::from_bytes(torrent_bytes),
                Some(AddTorrentOptions {
                    paused: false,
                    overwrite: true,
                    output_folder: Some(dl_dir.to_string_lossy().into_owned()),
                    ..Default::default()
                }),
            )
            .await
            .unwrap()
            .into_handle()
            .unwrap();
        handle1.wait_until_initialized().await.unwrap();
        assert!(handle1.stats().finished);
        session1.stop().await;
        drop(handle1);
        drop(session1);

        // 2. Delete the completed file while app is closed
        std::fs::remove_file(&src_file).unwrap();
        assert!(!src_file.exists());

        // 3. Pre-flight check must detect the missing file and pause it in session.json
        let mut settings = Settings::default();
        settings.torrent_meta.insert(
            ih_hex.clone(),
            TorrentUserMeta {
                completed: true,
                ..Default::default()
            },
        );
        let detected =
            detect_and_pause_missing_persisted_torrents(&persist_dir, &settings, &registry);
        assert!(
            detected.contains(&ih_hex),
            "deleted completed torrent must be flagged as missing"
        );
        *missing_hashes.write().unwrap() = detected;

        // 4. Restart session: torrent stays paused, and NO empty ghost file is recreated on disk
        let opts2 = SessionOptions {
            dht: None,
            fastresume: true,
            persistence: Some(SessionPersistenceConfig::Json {
                folder: Some(persist_dir.clone()),
            }),
            default_storage_factory: Some(
                MissingFilesGuardStorageFactory::new(
                    missing_hashes.clone(),
                    registry.clone(),
                    dl_dir.clone(),
                )
                .boxed(),
            ),
            disable_trackers: true,
            disable_local_service_discovery: true,
            listen: None,
            ..Default::default()
        };
        let session2 = Session::new_with_opts(dl_dir.clone(), opts2).await.unwrap();
        let restored = session2
            .get(TorrentIdOrHash::Id(0))
            .expect("missing torrent must remain in list");
        restored.wait_until_initialized().await.unwrap();
        assert!(
            matches!(restored.stats().state, TorrentStatsState::Paused),
            "missing torrent must stay paused and never auto-redownload"
        );
        assert!(
            !src_file.exists(),
            "missing torrent must NOT recreate empty ghost file on disk"
        );

        session2.stop().await;
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[tokio::test]
    async fn test_completed_seeding_file_allows_windows_exe_and_archive_access() {
        let tmp = std::env::temp_dir().join(format!(
            "mqtorrent_win_share_test_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();

        let payload: Vec<u8> = (0..(80 * 1024)).map(|i| (i % 233) as u8).collect();
        let exe_file = tmp.join("installer.exe");
        std::fs::write(&exe_file, &payload).unwrap();
        let torrent_path = tmp.join("installer.exe.torrent");

        let cfg = crate::torrent_creator::CreateTorrentConfig {
            source_path: exe_file.clone(),
            output_torrent_path: torrent_path.clone(),
            trackers: vec![],
            piece_size: Some(64 * 1024),
            comment: String::new(),
            private: true,
        };
        let prog = crate::torrent_creator::CreateTorrentProgress::new();
        let ih_hex = crate::torrent_creator::create_torrent_file(&cfg, &prog).unwrap();
        let torrent_bytes = std::fs::read(&torrent_path).unwrap();

        let missing_hashes = Arc::new(RwLock::new(HashSet::new()));
        let registry = StorageHandleRegistry::default();
        registry.register_folder(ih_hex.clone(), tmp.clone(), true);
        let opts = SessionOptions {
            dht: None,
            fastresume: false,
            persistence: None,
            default_storage_factory: Some(
                MissingFilesGuardStorageFactory::new(missing_hashes, registry.clone(), tmp.clone())
                    .boxed(),
            ),
            disable_trackers: true,
            disable_local_service_discovery: true,
            listen: None,
            ..Default::default()
        };
        let session = Session::new_with_opts(tmp.clone(), opts).await.unwrap();
        let handle = session
            .add_torrent(
                AddTorrent::from_bytes(torrent_bytes),
                Some(AddTorrentOptions {
                    paused: false,
                    overwrite: true,
                    output_folder: Some(tmp.to_string_lossy().into_owned()),
                    ..Default::default()
                }),
            )
            .await
            .unwrap()
            .into_handle()
            .unwrap();
        handle.wait_until_initialized().await.unwrap();
        assert!(handle.stats().finished);

        // 1. Even while seeding holds a read-only handle (from initial_check), opening with
        //    Windows CreateProcess-equivalent share flags (FILE_SHARE_READ | FILE_SHARE_DELETE,
        //    forbidding any concurrent GENERIC_WRITE) MUST succeed!
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            let proc_open = std::fs::OpenOptions::new()
                .read(true)
                .share_mode(0x1 | 0x4) // FILE_SHARE_READ | FILE_SHARE_DELETE (no FILE_SHARE_WRITE)
                .open(&exe_file);
            assert!(
                proc_open.is_ok(),
                "seeding file must NOT hold a GENERIC_WRITE handle (blocks .exe execution): {:?}",
                proc_open.err()
            );
        }

        // 2. After releasing idle handles (as refresh_snapshot does when idle seeding), even an
        //    exclusive read+write open (e.g. archiver / self-extractor / move) MUST succeed!
        registry.release_all(&ih_hex);
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            let excl_open = std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .share_mode(0)
                .open(&exe_file);
            assert!(
                excl_open.is_ok(),
                "idle seeding file must release OS handle so exclusive tools/archivers succeed: {:?}",
                excl_open.err()
            );
        }

        session.stop().await;
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn managed_storage_sparse_file_fast_random_write() {
        let tmp = std::env::temp_dir().join(format!(
            "mqtorrent_test_sparse_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&tmp).unwrap();
        let big_file = tmp.join("big.bin");

        let managed = ManagedStorageFile::new(big_file.clone(), false);
        let total_len: u64 = 256 * 1024 * 1024; // 256 MiB
        managed.ensure_len(total_len).unwrap();

        let payload = [0x5Au8; 4096];
        let write_offset: u64 = 250 * 1024 * 1024;
        managed.pwrite_all(write_offset, &payload).unwrap();

        let mut read_back = [0u8; 4096];
        managed.pread_exact(write_offset, &mut read_back).unwrap();
        assert_eq!(read_back, payload);

        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            const FILE_ATTRIBUTE_SPARSE_FILE: u32 = 0x200;
            let meta = std::fs::metadata(&big_file).unwrap();
            assert_eq!(meta.len(), total_len);
            assert_ne!(
                meta.file_attributes() & FILE_ATTRIBUTE_SPARSE_FILE,
                0,
                "expected FILE_ATTRIBUTE_SPARSE_FILE on NTFS to avoid synchronous zero-fill stalls"
            );
        }

        managed.close_any();
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn is_bitv_completed_respects_bep47_padding_file_offsets() {
        let tmp = std::env::temp_dir().join(format!(
            "mqtorrent_test_bitv_pad_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&tmp).unwrap();
        let bitv = tmp.join("test.bitv");

        // Piece length = 65536.
        // File 0: 1000 bytes at offset 0 (piece 0)
        // Padding file 1: 64536 bytes at offset 1000 (fills rest of piece 0)
        // File 2: 2000 bytes at offset 65536 (piece 1!)
        let meta = crate::torrent_creator::ParsedTorrentMeta {
            name: "hybrid".to_string(),
            info_hash: "0".repeat(40),
            total_size: 3000,
            padded_total_size: 67536,
            piece_length: 65536,
            comment: String::new(),
            created_by: String::new(),
            private: false,
            is_multi_file: true,
            trackers: Vec::new(),
            files: vec![
                crate::torrent_creator::ParsedTorrentFile {
                    index: 0,
                    path: "a.bin".to_string(),
                    size: 1000,
                    byte_offset: 0,
                    selected: true,
                },
                crate::torrent_creator::ParsedTorrentFile {
                    index: 2,
                    path: "b.bin".to_string(),
                    size: 2000,
                    byte_offset: 65536,
                    selected: true,
                },
            ],
        };

        // Only piece 0 is downloaded (bit 0 = 1, bit 1 = 0 -> 0b1000_0000).
        std::fs::write(&bitv, [0x80u8]).unwrap();
        assert!(is_bitv_completed(&bitv, &meta, Some(&[0])));
        assert!(
            !is_bitv_completed(&bitv, &meta, Some(&[2])),
            "file 2 starts at piece 1 because of BEP 47 padding, must NOT be marked completed"
        );
        assert!(!is_bitv_completed(&bitv, &meta, None));

        // Now piece 0 and piece 1 are both downloaded (0b1100_0000).
        std::fs::write(&bitv, [0xC0u8]).unwrap();
        assert!(is_bitv_completed(&bitv, &meta, Some(&[2])));
        assert!(is_bitv_completed(&bitv, &meta, None));

        let _ = std::fs::remove_dir_all(&tmp);
    }
}
