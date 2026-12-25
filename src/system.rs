use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
pub const IPC_FOCUS_SENTINEL: &str = "__MQTORRENT_FOCUS__";
const IPC_HANDSHAKE_PREFIX: &str = "__MQTORRENT_IPC_V2__ ";
const IPC_ACK_PREFIX: &str = "__MQTORRENT_IPC_ACK_V2__ ";
const IPC_IO_TIMEOUT: Duration = Duration::from_millis(800);
const IPC_FORWARD_IO_TIMEOUT: Duration = Duration::from_millis(350);
const IPC_FORWARD_MAX_WAIT: Duration = Duration::from_millis(2500);
const IPC_MAX_LINE_BYTES: u64 = 8192;
const IPC_MAX_LINES_PER_CONN: usize = 256;
const IPC_WORKER_THREADS: usize = 4;
const IPC_QUEUE_CAPACITY: usize = 256;

// ---------------------------------------------------------------------------
// Disk free space (Windows native GetDiskFreeSpaceExW — zero extra crates)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy)]
pub struct DiskSpaceInfo {
    pub free_bytes: u64,
    pub total_bytes: u64,
}

#[cfg(windows)]
unsafe extern "system" {
    fn GetDiskFreeSpaceExW(
        lpDirectoryName: *const u16,
        lpFreeBytesAvailableToCaller: *mut u64,
        lpTotalNumberOfBytes: *mut u64,
        lpTotalNumberOfFreeBytes: *mut u64,
    ) -> i32;
    fn GetClipboardSequenceNumber() -> u32;
}

#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateMutexW(
        lp_mutex_attributes: *const std::ffi::c_void,
        b_initial_owner: i32,
        lp_name: *const u16,
    ) -> isize;
    fn OpenProcess(dw_desired_access: u32, b_inherit_handle: i32, dw_process_id: u32) -> isize;
    fn GetExitCodeProcess(h_process: isize, lp_exit_code: *mut u32) -> i32;
    fn GetLastError() -> u32;
    fn CloseHandle(h_object: isize) -> i32;
    fn GetModuleHandleW(lp_module_name: *const u16) -> isize;
}

#[cfg(windows)]
#[link(name = "advapi32")]
unsafe extern "system" {
    #[link_name = "SystemFunction036"]
    fn rtl_gen_random(random_buffer: *mut u8, random_buffer_length: u32) -> u8;
}

pub fn generate_session_token() -> String {
    let mut buf = [0u8; 32];
    #[cfg(windows)]
    {
        let ok = unsafe { rtl_gen_random(buf.as_mut_ptr(), buf.len() as u32) };
        if ok != 0 {
            return hex::encode(buf);
        }
    }
    // Fallback mixing time + PID + RandomState if OS RNG ever fails
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let pid = std::process::id();
    for chunk in buf.chunks_mut(8) {
        let mut h = RandomState::new().build_hasher();
        h.write_u128(nanos);
        h.write_u32(pid);
        let bytes = h.finish().to_le_bytes();
        chunk.copy_from_slice(&bytes[..chunk.len()]);
    }
    hex::encode(buf)
}

pub fn resolve_cli_arg(arg: &str) -> String {
    let trimmed = arg.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("magnet:")
        || lower.starts_with("http://")
        || lower.starts_with("https://")
    {
        return trimmed.to_string();
    }
    let p = Path::new(trimmed);
    if !p.exists() && crate::server::extract_info_hash(trimmed).is_some() {
        return trimmed.to_string();
    }
    let abs = if p.is_absolute() {
        p.to_path_buf()
    } else if let Ok(cwd) = std::env::current_dir() {
        cwd.join(p)
    } else {
        p.to_path_buf()
    };
    abs.to_string_lossy().into_owned()
}

pub fn get_disk_space(path: &Path) -> Option<DiskSpaceInfo> {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        use std::path::Component;

        let has_explicit_root = matches!(
            path.components().next(),
            Some(Component::Prefix(_) | Component::RootDir)
        );

        // Walk up until an existing ancestor directory is found (handles file paths and missing subfolders).
        let mut cur = path.to_path_buf();
        while !cur.is_dir() {
            if !cur.pop() {
                break;
            }
        }
        let target = if !cur.as_os_str().is_empty() && cur.is_dir() {
            cur
        } else if has_explicit_root {
            // Do NOT fall back to C:\ when user entered a non-existent drive (e.g. Z:\Downloads)
            return None;
        } else {
            std::env::current_dir().ok()?
        };

        // GetDiskFreeSpaceExW requires a trailing backslash on UNC share roots (e.g. \\server\share\).
        let mut target_os = target.into_os_string();
        let needs_slash = target_os
            .to_string_lossy()
            .chars()
            .last()
            .is_some_and(|c| c != '\\' && c != '/');
        if needs_slash {
            target_os.push("\\");
        }

        let wide: Vec<u16> = target_os
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();

        let mut free_avail = 0u64;
        let mut total_bytes = 0u64;
        let mut total_free = 0u64;

        let ok = unsafe {
            GetDiskFreeSpaceExW(
                wide.as_ptr(),
                &mut free_avail,
                &mut total_bytes,
                &mut total_free,
            )
        };
        if ok != 0 && total_bytes > 0 {
            return Some(DiskSpaceInfo {
                free_bytes: free_avail,
                total_bytes,
            });
        }
    }
    None
}

pub fn drive_label(path: &Path) -> String {
    let s = path.to_string_lossy();
    let bytes = s.as_bytes();
    if bytes.len() >= 2 && bytes[1] == b':' {
        format!("{}:", (bytes[0] as char).to_ascii_uppercase())
    } else {
        "Disk".to_string()
    }
}

// ---------------------------------------------------------------------------
// Clipboard Magnet detection (zero-lock Win32 sequence-number fast path)
// ---------------------------------------------------------------------------

static CLIPBOARD_CACHE: Mutex<(u32, Option<String>)> = Mutex::new((u32::MAX, None));

fn parse_clipboard_torrent_link(text: &str) -> Option<String> {
    let trimmed = text.trim();
    if trimmed.len() > 8192 || trimmed.contains('\n') || trimmed.contains('\r') {
        return None;
    }
    let lower = trimmed.to_ascii_lowercase();
    // Validate an actual BTv1 hex/base32 hash (supports both xt= and hybrid xt.1=urn:btih:).
    if lower.starts_with("magnet:?") && crate::server::extract_info_hash(trimmed).is_some() {
        return Some(trimmed.to_string());
    }
    None
}

pub fn read_clipboard_magnet() -> Option<String> {
    #[cfg(windows)]
    {
        let seq = unsafe { GetClipboardSequenceNumber() };
        if seq != 0
            && let Ok(cache) = CLIPBOARD_CACHE.lock()
            && cache.0 == seq
        {
            return cache.1.clone();
        }
        let mut cb = arboard::Clipboard::new().ok()?;
        let (found, cacheable) = match cb.get_text() {
            Ok(t) => (parse_clipboard_torrent_link(&t), true),
            Err(arboard::Error::ContentNotAvailable) => (None, true),
            // Transient lock (e.g. ClipboardOccupied): do not cache None for this seq
            Err(_) => (None, false),
        };
        if cacheable
            && seq != 0
            && let Ok(mut cache) = CLIPBOARD_CACHE.lock()
        {
            *cache = (seq, found.clone());
        }
        found
    }
    #[cfg(not(windows))]
    {
        let mut cb = arboard::Clipboard::new().ok()?;
        let text = cb.get_text().ok()?;
        parse_clipboard_torrent_link(&text)
    }
}

fn is_clipboard_paste_line(line: &str) -> bool {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return false;
    }
    crate::server::normalize_torrent_uri(trimmed).is_some()
}

fn parse_clipboard_paste_text(text: &str) -> Option<String> {
    let trimmed = text.trim();
    if trimmed.is_empty() || trimmed.len() > 16384 {
        return None;
    }
    let valid_lines: Vec<&str> = trimmed
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .take(100)
        .collect();
    if valid_lines.is_empty() {
        return None;
    }
    if valid_lines.iter().all(|l| is_clipboard_paste_line(l)) {
        Some(valid_lines.join("\n"))
    } else {
        None
    }
}

/// Reads any torrent link(s) (magnet including hybrid xt.1=, torrent HTTP URL, or bare
/// 40-char hex / 32-char base32 info-hash, single or multi-line) when the user presses Ctrl+V or Paste.
pub fn read_clipboard_paste_candidate() -> Option<String> {
    for attempt in 0..2 {
        if let Ok(mut cb) = arboard::Clipboard::new()
            && let Ok(text) = cb.get_text()
        {
            return parse_clipboard_paste_text(&text);
        }
        if attempt == 0 {
            std::thread::sleep(Duration::from_millis(25));
        }
    }
    None
}

// ---------------------------------------------------------------------------
// Single-instance IPC (per-user mutex + ephemeral port + random secret token)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
struct IpcEndpointFile {
    port: u16,
    token: String,
    pid: u32,
}

pub struct SingleInstanceGuard {
    #[cfg(windows)]
    mutex_handle: isize,
    endpoint_path: PathBuf,
    token: String,
}

impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        // Remove ipc.json only if it still points to our own session token.
        if let Ok(raw) = std::fs::read_to_string(&self.endpoint_path)
            && let Ok(ep) = serde_json::from_str::<IpcEndpointFile>(&raw)
            && ep.token == self.token
        {
            let _ = std::fs::remove_file(&self.endpoint_path);
        }
        #[cfg(windows)]
        if self.mutex_handle != 0 {
            unsafe {
                CloseHandle(self.mutex_handle);
            }
        }
    }
}

pub enum SingleInstance {
    Primary {
        listener: TcpListener,
        token: String,
        _guard: SingleInstanceGuard,
    },
    Forwarded,
    AlreadyRunning,
}

fn ipc_endpoint_path() -> PathBuf {
    crate::settings::Settings::data_dir().join("ipc.json")
}

fn write_ipc_endpoint(path: &Path, ep: &IpcEndpointFile) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string(ep)?;
    let tmp = path.with_extension(format!("json.{}.tmp", std::process::id()));
    {
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(json.as_bytes())?;
        let _ = f.sync_all();
    }
    if let Err(e) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(e.into());
    }
    Ok(())
}

fn read_ipc_endpoint(path: &Path) -> Option<IpcEndpointFile> {
    let raw = std::fs::read_to_string(path).ok()?;
    let ep: IpcEndpointFile = serde_json::from_str(&raw).ok()?;
    if ep.port == 0 || ep.token.len() < 32 {
        return None;
    }
    Some(ep)
}

fn constant_time_str_eq(a: &str, b: &str) -> bool {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    if ab.len() != bb.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in ab.iter().zip(bb.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

#[cfg(windows)]
fn is_process_alive(pid: u32) -> bool {
    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    const STILL_ACTIVE: u32 = 259;
    const ERROR_ACCESS_DENIED: u32 = 5;

    if pid == 0 {
        return false;
    }
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if handle == 0 {
        return unsafe { GetLastError() } == ERROR_ACCESS_DENIED;
    }
    let mut exit_code: u32 = 0;
    let ok = unsafe { GetExitCodeProcess(handle, &mut exit_code) };
    unsafe {
        CloseHandle(handle);
    }
    ok != 0 && exit_code == STILL_ACTIVE
}

#[cfg(not(windows))]
fn is_process_alive(pid: u32) -> bool {
    pid != 0
}

#[cfg(windows)]
#[link(name = "user32")]
unsafe extern "system" {
    fn MessageBoxW(
        h_wnd: isize,
        lp_text: *const u16,
        lp_caption: *const u16,
        u_type: u32,
    ) -> i32;
}

#[cfg(windows)]
fn read_language_hint_is_en() -> bool {
    #[derive(Deserialize)]
    struct LangHint {
        #[serde(default)]
        language: crate::settings::Language,
    }
    let path = crate::settings::Settings::config_path();
    std::fs::read_to_string(path)
        .ok()
        .and_then(|raw| serde_json::from_str::<LangHint>(&raw).ok())
        .is_some_and(|h| h.language == crate::settings::Language::En)
}

#[cfg(windows)]
fn confirm_takeover_unresponsive_instance(stale_pid: Option<u32>) -> bool {
    use std::os::windows::ffi::OsStrExt;

    const ERROR_ALREADY_EXISTS: u32 = 183;
    const MB_YESNO: u32 = 0x0000_0004;
    const MB_ICONWARNING: u32 = 0x0000_0030;
    const MB_SETFOREGROUND: u32 = 0x0001_0000;
    const IDYES: i32 = 6;

    // Ensure parallel launches (e.g. opening multiple .torrent files) don't pop duplicate dialogs.
    let prompt_mutex_name: Vec<u16> = std::ffi::OsStr::new("Local\\MqTorrent_RecoveryPrompt_v1")
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let prompt_mutex = unsafe { CreateMutexW(std::ptr::null(), 0, prompt_mutex_name.as_ptr()) };
    let prompt_exists = prompt_mutex != 0 && unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
    if prompt_exists {
        unsafe {
            CloseHandle(prompt_mutex);
        }
        return false;
    }

    let is_en = read_language_hint_is_en();
    let body = match (is_en, stale_pid) {
        (true, Some(pid)) => format!(
            "A previous MqTorrent process (PID {pid}) is not responding.\n\n\
             It may be stuck shutting down in Windows. Launch a new MqTorrent window anyway?"
        ),
        (true, None) => "A previous MqTorrent process is not responding.\n\n\
             It may be stuck shutting down in Windows. Launch a new MqTorrent window anyway?"
            .to_string(),
        (false, Some(pid)) => format!(
            "Предыдущий процесс MqTorrent (PID {pid}) не отвечает.\n\n\
             Возможно, он завис при завершении в Windows. Запустить новую копию MqTorrent?"
        ),
        (false, None) => "Предыдущий процесс MqTorrent не отвечает.\n\n\
             Возможно, он завис при завершении в Windows. Запустить новую копию MqTorrent?"
            .to_string(),
    };

    let title_w: Vec<u16> = std::ffi::OsStr::new("MqTorrent")
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let body_w: Vec<u16> = std::ffi::OsStr::new(&body)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    let res = unsafe {
        MessageBoxW(
            0,
            body_w.as_ptr(),
            title_w.as_ptr(),
            MB_YESNO | MB_ICONWARNING | MB_SETFOREGROUND,
        )
    };

    if prompt_mutex != 0 {
        unsafe {
            CloseHandle(prompt_mutex);
        }
    }
    res == IDYES
}

pub fn acquire_single_instance(args: &[String]) -> SingleInstance {
    let ep_path = ipc_endpoint_path();

    #[cfg(windows)]
    let (mutex_handle, already_exists) = {
        use std::os::windows::ffi::OsStrExt;
        const ERROR_ALREADY_EXISTS: u32 = 183;
        let name: Vec<u16> = std::ffi::OsStr::new("Local\\MqTorrent_SingleInstance_v2")
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let h = unsafe { CreateMutexW(std::ptr::null(), 0, name.as_ptr()) };
        let err = unsafe { GetLastError() };
        (h, h != 0 && err == ERROR_ALREADY_EXISTS)
    };
    #[cfg(not(windows))]
    let already_exists = false;

    if already_exists {
        // Primary instance is running (or still writing ipc.json during rapid multi-file launches).
        // Retry up to a bounded wall-clock deadline so rapid multi-file launches forward cleanly
        // without hanging if the previous process is frozen or stuck in kernel teardown.
        let started = Instant::now();
        let stale_deadline = started + Duration::from_millis(600);
        let deadline = started + IPC_FORWARD_MAX_WAIT;
        let mut forwarded = false;
        let mut last_live_pid: Option<u32> = None;
        loop {
            let mut ep_live = false;
            if let Some(ep) = read_ipc_endpoint(&ep_path) {
                let alive = is_process_alive(ep.pid);
                if alive {
                    ep_live = true;
                    last_live_pid = Some(ep.pid);
                    let addr = SocketAddr::from(([127, 0, 0, 1], ep.port));
                    if forward_to_running_instance_on(addr, &ep.token, args) {
                        forwarded = true;
                        break;
                    }
                }
            }
            let now = Instant::now();
            if now >= deadline || (!ep_live && now >= stale_deadline) {
                break;
            }
            let cap = if ep_live { deadline } else { stale_deadline };
            let remaining = cap.saturating_duration_since(now);
            std::thread::sleep(remaining.min(Duration::from_millis(80)));
        }

        if forwarded {
            #[cfg(windows)]
            if mutex_handle != 0 {
                unsafe {
                    CloseHandle(mutex_handle);
                }
            }
            return SingleInstance::Forwarded;
        }

        // If no live process owns ipc.json (either absent after clean exit or pointing to an
        // already-exited PID while an old kernel zombie holds the mutex), take over Primary silently.
        let has_live_unresponsive_ipc = last_live_pid.is_some_and(is_process_alive);

        #[cfg(windows)]
        let should_take_over = !has_live_unresponsive_ipc
            || confirm_takeover_unresponsive_instance(last_live_pid);
        #[cfg(not(windows))]
        let should_take_over = !has_live_unresponsive_ipc;

        if !should_take_over {
            #[cfg(windows)]
            if mutex_handle != 0 {
                unsafe {
                    CloseHandle(mutex_handle);
                }
            }
            return SingleInstance::AlreadyRunning;
        }
    }

    let listener = match TcpListener::bind("127.0.0.1:0") {
        Ok(l) => l,
        Err(_) => {
            #[cfg(windows)]
            if mutex_handle != 0 {
                unsafe {
                    CloseHandle(mutex_handle);
                }
            }
            return SingleInstance::AlreadyRunning;
        }
    };
    let port = listener.local_addr().map(|a| a.port()).unwrap_or(0);
    let token = generate_session_token();
    let _ = write_ipc_endpoint(
        &ep_path,
        &IpcEndpointFile {
            port,
            token: token.clone(),
            pid: std::process::id(),
        },
    );

    SingleInstance::Primary {
        listener,
        token: token.clone(),
        _guard: SingleInstanceGuard {
            #[cfg(windows)]
            mutex_handle,
            endpoint_path: ep_path,
            token,
        },
    }
}

fn forward_to_running_instance_on(addr: SocketAddr, token: &str, args: &[String]) -> bool {
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, IPC_FORWARD_IO_TIMEOUT) else {
        return false;
    };
    let _ = stream.set_read_timeout(Some(IPC_FORWARD_IO_TIMEOUT));
    let _ = stream.set_write_timeout(Some(IPC_FORWARD_IO_TIMEOUT));

    if writeln!(stream, "{IPC_HANDSHAKE_PREFIX}{token}").is_err() || stream.flush().is_err() {
        return false;
    }

    let Ok(reader_stream) = stream.try_clone() else {
        return false;
    };
    let mut reader = BufReader::new(reader_stream.take(IPC_MAX_LINE_BYTES));
    let mut ack = String::new();
    let expected_ack = format!("{IPC_ACK_PREFIX}{token}");
    match reader.read_line(&mut ack) {
        Ok(n) if n > 0 && constant_time_str_eq(ack.trim(), &expected_ack) => {}
        _ => return false,
    }

    if writeln!(stream, "{IPC_FOCUS_SENTINEL}").is_err() {
        return false;
    }
    for arg in args {
        let sanitized = arg.replace(['\r', '\n'], "");
        if !sanitized.trim().is_empty() && writeln!(stream, "{sanitized}").is_err() {
            return false;
        }
    }
    if stream.flush().is_err() {
        return false;
    }
    let _ = stream.shutdown(Shutdown::Write);
    true
}

fn handle_ipc_connection(
    mut stream: TcpStream,
    token: &str,
    tx: &std::sync::mpsc::Sender<String>,
) {
    let _ = stream.set_read_timeout(Some(IPC_IO_TIMEOUT));
    let _ = stream.set_write_timeout(Some(IPC_IO_TIMEOUT));

    let Ok(read_clone) = stream.try_clone() else {
        return;
    };
    let mut reader = BufReader::new(read_clone);

    // Read authenticated handshake line with bounded length so a malicious peer cannot OOM us.
    let mut hello = String::new();
    let expected_hello = format!("{IPC_HANDSHAKE_PREFIX}{token}");
    let read_res = (&mut reader).take(IPC_MAX_LINE_BYTES).read_line(&mut hello);
    match read_res {
        Ok(n) if n > 0 && constant_time_str_eq(hello.trim(), &expected_hello) => {}
        _ => return,
    }

    if writeln!(stream, "{IPC_ACK_PREFIX}{token}").is_err() || stream.flush().is_err() {
        return;
    }

    let mut line = String::new();
    for _ in 0..IPC_MAX_LINES_PER_CONN {
        line.clear();
        let read_res = (&mut reader)
            .take(IPC_MAX_LINE_BYTES + 1)
            .read_line(&mut line);
        match read_res {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                // Reject oversized or unterminated chunk at the byte cap to prevent OOM & truncation.
                if (n as u64) > IPC_MAX_LINE_BYTES
                    || ((n as u64) == IPC_MAX_LINE_BYTES && !line.ends_with('\n'))
                {
                    break;
                }
                let trimmed = line.trim();
                if !trimmed.is_empty() {
                    let _ = tx.send(trimmed.to_string());
                }
            }
        }
    }
}

pub fn start_ipc_listener(
    listener: TcpListener,
    token: String,
    tx: std::sync::mpsc::Sender<String>,
) {
    let (conn_tx, conn_rx) = std::sync::mpsc::sync_channel::<TcpStream>(IPC_QUEUE_CAPACITY);
    let conn_rx = Arc::new(Mutex::new(conn_rx));
    let token = Arc::new(token);

    for idx in 0..IPC_WORKER_THREADS {
        let rx_c = conn_rx.clone();
        let tx_c = tx.clone();
        let tok_c = token.clone();
        let _ = std::thread::Builder::new()
            .name(format!("mqtorrent-ipc-w{idx}"))
            .spawn(move || {
                loop {
                    let stream = match rx_c.lock() {
                        Ok(guard) => match guard.recv() {
                            Ok(s) => s,
                            Err(_) => break,
                        },
                        Err(_) => break,
                    };
                    handle_ipc_connection(stream, &tok_c, &tx_c);
                }
            });
    }

    std::thread::Builder::new()
        .name("mqtorrent-ipc".to_string())
        .spawn(move || {
            for stream in listener.incoming().flatten() {
                if conn_tx.try_send(stream).is_err() {
                    // Queue saturated (>256 concurrent local connections); drop excess safely.
                }
            }
        })
        .ok();
}

// ---------------------------------------------------------------------------
// Windows HKCU Integration: magnet: protocol, .torrent association, AutoStart
// ---------------------------------------------------------------------------

fn run_reg(args: &[&str]) -> Result<()> {
    let status = Command::new("reg")
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .context("Failed to execute reg.exe")?;
    if !status.success() {
        anyhow::bail!("reg.exe exited with status {:?}", status.code());
    }
    Ok(())
}

#[cfg(windows)]
#[link(name = "shell32")]
unsafe extern "system" {
    fn SHChangeNotify(
        w_event_id: i32,
        u_flags: u32,
        dw_item1: *const std::ffi::c_void,
        dw_item2: *const std::ffi::c_void,
    );
}

fn notify_shell_associations_changed() {
    #[cfg(windows)]
    {
        const SHCNE_ASSOCCHANGED: i32 = 0x0800_0000;
        const SHCNF_IDLIST: u32 = 0x0000;
        unsafe {
            SHChangeNotify(
                SHCNE_ASSOCCHANGED,
                SHCNF_IDLIST,
                std::ptr::null(),
                std::ptr::null(),
            );
        }
    }
}

fn reg_query_output(args: &[&str]) -> Option<String> {
    let out = Command::new("reg")
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

pub fn register_windows_associations() -> Result<()> {
    let exe = std::env::current_exe().context("Cannot determine executable path")?;
    let exe_str = exe.to_string_lossy().into_owned();
    let open_cmd = format!("\"{}\" \"%1\"", exe_str);
    let icon_val = format!("\"{}\",0", exe_str);

    // magnet: URL handler
    run_reg(&[
        "add",
        r"HKCU\Software\Classes\magnet",
        "/ve",
        "/d",
        "URL:Magnet Protocol (MqTorrent)",
        "/f",
    ])?;
    run_reg(&[
        "add",
        r"HKCU\Software\Classes\magnet",
        "/v",
        "URL Protocol",
        "/d",
        "",
        "/f",
    ])?;
    run_reg(&[
        "add",
        r"HKCU\Software\Classes\magnet\DefaultIcon",
        "/ve",
        "/d",
        &icon_val,
        "/f",
    ])?;
    run_reg(&[
        "add",
        r"HKCU\Software\Classes\magnet\shell\open\command",
        "/ve",
        "/d",
        &open_cmd,
        "/f",
    ])?;

    // .torrent file association
    run_reg(&[
        "add",
        r"HKCU\Software\Classes\.torrent",
        "/ve",
        "/d",
        "MqTorrent.Torrent",
        "/f",
    ])?;
    run_reg(&[
        "add",
        r"HKCU\Software\Classes\MqTorrent.Torrent",
        "/ve",
        "/d",
        "BitTorrent File (MqTorrent)",
        "/f",
    ])?;
    run_reg(&[
        "add",
        r"HKCU\Software\Classes\MqTorrent.Torrent\DefaultIcon",
        "/ve",
        "/d",
        &icon_val,
        "/f",
    ])?;
    run_reg(&[
        "add",
        r"HKCU\Software\Classes\MqTorrent.Torrent\shell\open\command",
        "/ve",
        "/d",
        &open_cmd,
        "/f",
    ])?;

    notify_shell_associations_changed();
    Ok(())
}

pub fn unregister_windows_associations() -> Result<()> {
    // Only delete shared magnet: / .torrent keys if they currently point to MqTorrent
    // so we never clobber another torrent client's associations.
    if let Some(out) = reg_query_output(&[
        "query",
        r"HKCU\Software\Classes\magnet\shell\open\command",
        "/ve",
    ]) && out.to_ascii_lowercase().contains("mqtorrent")
    {
        let _ = run_reg(&["delete", r"HKCU\Software\Classes\magnet", "/f"]);
    }
    if let Some(out) = reg_query_output(&["query", r"HKCU\Software\Classes\.torrent", "/ve"])
        && out.contains("MqTorrent.Torrent")
    {
        // Delete ONLY the default value so OpenWithProgids / OpenWithList of other apps stay intact.
        let _ = run_reg(&["delete", r"HKCU\Software\Classes\.torrent", "/ve", "/f"]);
    }
    let _ = run_reg(&["delete", r"HKCU\Software\Classes\MqTorrent.Torrent", "/f"]);
    notify_shell_associations_changed();
    Ok(())
}

pub fn is_windows_autostart_enabled() -> bool {
    #[cfg(windows)]
    {
        reg_query_output(&[
            "query",
            r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
            "/v",
            "MqTorrent",
        ])
        .is_some()
    }
    #[cfg(not(windows))]
    {
        false
    }
}

pub fn set_windows_autostart(enabled: bool) -> Result<()> {
    if enabled {
        let exe = std::env::current_exe().context("Cannot determine executable path")?;
        let val = format!("\"{}\"", exe.to_string_lossy());
        run_reg(&[
            "add",
            r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
            "/v",
            "MqTorrent",
            "/t",
            "REG_SZ",
            "/d",
            &val,
            "/f",
        ])?;
    } else if is_windows_autostart_enabled() {
        run_reg(&[
            "delete",
            r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
            "/v",
            "MqTorrent",
            "/f",
        ])?;
    }
    Ok(())
}

#[cfg(windows)]
#[link(name = "dwmapi")]
unsafe extern "system" {
    fn DwmSetWindowAttribute(
        hwnd: isize,
        dw_attribute: u32,
        pv_attribute: *const std::ffi::c_void,
        cb_attribute: u32,
    ) -> i32;
}

/// Paints the native Windows 11 titlebar to match the exact `--bg-chrome` color of the active theme
/// so there is zero visible seam between the window chrome and the app menu bar.
pub fn apply_windows_titlebar_color(hwnd: isize, dark: bool, bg_rgb: (u8, u8, u8), text_rgb: (u8, u8, u8)) {
    #[cfg(windows)]
    {
        const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;
        const DWMWA_CAPTION_COLOR: u32 = 35;
        const DWMWA_TEXT_COLOR: u32 = 36;

        let dark_val: i32 = if dark { 1 } else { 0 };
        // Win32 COLORREF is 0x00BBGGRR
        let caption_color: u32 =
            (bg_rgb.0 as u32) | ((bg_rgb.1 as u32) << 8) | ((bg_rgb.2 as u32) << 16);
        let text_color: u32 =
            (text_rgb.0 as u32) | ((text_rgb.1 as u32) << 8) | ((text_rgb.2 as u32) << 16);

        unsafe {
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_USE_IMMERSIVE_DARK_MODE,
                (&dark_val as *const i32).cast(),
                std::mem::size_of::<i32>() as u32,
            );
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_CAPTION_COLOR,
                (&caption_color as *const u32).cast(),
                std::mem::size_of::<u32>() as u32,
            );
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_TEXT_COLOR,
                (&text_color as *const u32).cast(),
                std::mem::size_of::<u32>() as u32,
            );
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (hwnd, dark, bg_rgb, text_rgb);
    }
}

pub fn is_media_file(path: &str) -> bool {
    let lower = path.to_lowercase();
    [
        ".mp4", ".mkv", ".avi", ".webm", ".mov", ".m4v", ".ts", ".wmv", ".mp3", ".flac", ".wav",
        ".ogg", ".m4a", ".aac", ".opus",
    ]
    .iter()
    .any(|ext| lower.ends_with(ext))
}

// ---------------------------------------------------------------------------
// Native Windows System Tray Icon (Shell_NotifyIconW + native popup menu)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayAction {
    Show,
    ResumeAll,
    PauseAll,
    Quit,
}

#[cfg(windows)]
mod win_tray {
    use super::{GetModuleHandleW, TrayAction};
    use crate::settings::{Language, Settings};
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::sync::atomic::{AtomicIsize, Ordering};
    use std::sync::{Arc, RwLock};

    const WM_NULL: u32 = 0x0000;
    const WM_CLOSE: u32 = 0x0010;
    const WM_DESTROY: u32 = 0x0002;
    const WM_NCDESTROY: u32 = 0x0082;
    const WM_APP: u32 = 0x8000;
    const WM_TRAY_CALLBACK: u32 = WM_APP + 1;
    const WM_LBUTTONUP: u32 = 0x0202;
    const WM_LBUTTONDBLCLK: u32 = 0x0203;
    const WM_RBUTTONUP: u32 = 0x0205;
    const WM_CONTEXTMENU: u32 = 0x007B;

    const NIM_ADD: u32 = 0x0000_0000;
    const NIM_DELETE: u32 = 0x0000_0002;
    const NIF_MESSAGE: u32 = 0x0000_0001;
    const NIF_ICON: u32 = 0x0000_0002;
    const NIF_TIP: u32 = 0x0000_0004;

    const IMAGE_ICON: u32 = 1;
    const LR_DEFAULTCOLOR: u32 = 0x0000;
    const SM_CXSMICON: i32 = 49;
    const SM_CYSMICON: i32 = 50;

    const MF_STRING: u32 = 0x0000;
    const MF_SEPARATOR: u32 = 0x0800;
    const TPM_RIGHTBUTTON: u32 = 0x0002;
    const TPM_BOTTOMALIGN: u32 = 0x0020;
    const TPM_NONOTIFY: u32 = 0x0080;
    const TPM_RETURNCMD: u32 = 0x0100;

    const GWLP_USERDATA: i32 = -21;
    const SW_SHOW: i32 = 5;
    const SW_RESTORE: i32 = 9;

    const CMD_SHOW: usize = 1001;
    const CMD_RESUME_ALL: usize = 1002;
    const CMD_PAUSE_ALL: usize = 1003;
    const CMD_QUIT: usize = 1004;

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct Guid {
        d1: u32,
        d2: u16,
        d3: u16,
        d4: [u8; 8],
    }

    #[repr(C)]
    pub(super) struct NotifyIconDataW {
        cb_size: u32,
        hwnd: isize,
        u_id: u32,
        u_flags: u32,
        u_callback_message: u32,
        h_icon: isize,
        sz_tip: [u16; 128],
        dw_state: u32,
        dw_state_mask: u32,
        sz_info: [u16; 256],
        u_timeout_or_version: u32,
        sz_info_title: [u16; 64],
        dw_info_flags: u32,
        guid_item: Guid,
        h_balloon_icon: isize,
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct Point {
        x: i32,
        y: i32,
    }

    #[repr(C)]
    #[derive(Default)]
    struct Msg {
        hwnd: isize,
        message: u32,
        w_param: usize,
        l_param: isize,
        time: u32,
        pt: Point,
    }

    #[repr(C)]
    struct WndClassExW {
        cb_size: u32,
        style: u32,
        lpfn_wnd_proc: unsafe extern "system" fn(isize, u32, usize, isize) -> isize,
        cb_cls_extra: i32,
        cb_wnd_extra: i32,
        h_instance: isize,
        h_icon: isize,
        h_cursor: isize,
        hbr_background: isize,
        lpsz_menu_name: *const u16,
        lpsz_class_name: *const u16,
        h_icon_sm: isize,
    }

    #[link(name = "shell32")]
    unsafe extern "system" {
        fn Shell_NotifyIconW(dw_message: u32, lp_data: *const NotifyIconDataW) -> i32;
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn RegisterClassExW(wc: *const WndClassExW) -> u16;
        fn CreateWindowExW(
            dw_ex_style: u32,
            lp_class_name: *const u16,
            lp_window_name: *const u16,
            dw_style: u32,
            x: i32,
            y: i32,
            n_width: i32,
            n_height: i32,
            hwnd_parent: isize,
            h_menu: isize,
            h_instance: isize,
            lp_param: *const std::ffi::c_void,
        ) -> isize;
        fn DefWindowProcW(hwnd: isize, msg: u32, w_param: usize, l_param: isize) -> isize;
        fn DestroyWindow(hwnd: isize) -> i32;
        fn PostQuitMessage(exit_code: i32);
        fn PostMessageW(hwnd: isize, msg: u32, w_param: usize, l_param: isize) -> i32;
        fn GetMessageW(lp_msg: *mut Msg, hwnd: isize, min: u32, max: u32) -> i32;
        fn TranslateMessage(lp_msg: *const Msg) -> i32;
        fn DispatchMessageW(lp_msg: *const Msg) -> isize;
        fn RegisterWindowMessageW(lp_string: *const u16) -> u32;
        fn LoadImageW(
            h_inst: isize,
            name: *const u16,
            r#type: u32,
            cx: i32,
            cy: i32,
            fu_load: u32,
        ) -> isize;
        fn LoadIconW(h_inst: isize, name: *const u16) -> isize;
        fn DestroyIcon(h_icon: isize) -> i32;
        fn GetSystemMetrics(n_index: i32) -> i32;
        fn CreatePopupMenu() -> isize;
        fn AppendMenuW(h_menu: isize, u_flags: u32, u_id_new_item: usize, lp_new_item: *const u16) -> i32;
        fn SetMenuDefaultItem(h_menu: isize, u_item: u32, f_by_pos: u32) -> i32;
        fn TrackPopupMenu(
            h_menu: isize,
            u_flags: u32,
            x: i32,
            y: i32,
            n_reserved: i32,
            hwnd: isize,
            prc_rect: *const std::ffi::c_void,
        ) -> i32;
        fn DestroyMenu(h_menu: isize) -> i32;
        fn GetCursorPos(lp_point: *mut Point) -> i32;
        fn SetForegroundWindow(hwnd: isize) -> i32;
        fn ShowWindow(hwnd: isize, n_cmd_show: i32) -> i32;
        fn IsIconic(hwnd: isize) -> i32;
        fn SetWindowLongPtrW(hwnd: isize, n_index: i32, dw_new_long: isize) -> isize;
        fn GetWindowLongPtrW(hwnd: isize, n_index: i32) -> isize;
    }

    fn to_wide_null(s: &str) -> Vec<u16> {
        OsStr::new(s)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }

    fn build_nid(hwnd: isize, h_icon: isize) -> NotifyIconDataW {
        let mut tip = [0u16; 128];
        for (dst, src) in tip.iter_mut().zip(OsStr::new("MqTorrent").encode_wide()) {
            *dst = src;
        }
        NotifyIconDataW {
            cb_size: std::mem::size_of::<NotifyIconDataW>() as u32,
            hwnd,
            u_id: 1,
            u_flags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
            u_callback_message: WM_TRAY_CALLBACK,
            h_icon,
            sz_tip: tip,
            dw_state: 0,
            dw_state_mask: 0,
            sz_info: [0u16; 256],
            u_timeout_or_version: 0,
            sz_info_title: [0u16; 64],
            dw_info_flags: 0,
            guid_item: Guid::default(),
            h_balloon_icon: 0,
        }
    }

    struct TrayState {
        settings: Arc<RwLock<Settings>>,
        on_action: Box<dyn Fn(TrayAction) + Send + Sync>,
        h_icon: isize,
        owns_icon: bool,
        taskbar_created_msg: u32,
    }

    unsafe fn show_context_menu(hwnd: isize, st: &TrayState) {
        let is_en = st
            .settings
            .read()
            .map(|s| s.language == Language::En)
            .unwrap_or(false);

        let hmenu = unsafe { CreatePopupMenu() };
        if hmenu == 0 {
            return;
        }

        let lbl_open = to_wide_null(if is_en { "Open MqTorrent" } else { "Открыть MqTorrent" });
        let lbl_resume = to_wide_null(if is_en { "Resume all" } else { "Возобновить все" });
        let lbl_pause = to_wide_null(if is_en { "Pause all" } else { "Приостановить все" });
        let lbl_quit = to_wide_null(if is_en { "Exit" } else { "Выход" });

        unsafe {
            AppendMenuW(hmenu, MF_STRING, CMD_SHOW, lbl_open.as_ptr());
            SetMenuDefaultItem(hmenu, CMD_SHOW as u32, 0);
            AppendMenuW(hmenu, MF_SEPARATOR, 0, std::ptr::null());
            AppendMenuW(hmenu, MF_STRING, CMD_RESUME_ALL, lbl_resume.as_ptr());
            AppendMenuW(hmenu, MF_STRING, CMD_PAUSE_ALL, lbl_pause.as_ptr());
            AppendMenuW(hmenu, MF_SEPARATOR, 0, std::ptr::null());
            AppendMenuW(hmenu, MF_STRING, CMD_QUIT, lbl_quit.as_ptr());

            let mut pt = Point::default();
            GetCursorPos(&mut pt);
            SetForegroundWindow(hwnd);
            let cmd = TrackPopupMenu(
                hmenu,
                TPM_RIGHTBUTTON | TPM_BOTTOMALIGN | TPM_RETURNCMD | TPM_NONOTIFY,
                pt.x,
                pt.y,
                0,
                hwnd,
                std::ptr::null(),
            ) as usize;
            DestroyMenu(hmenu);
            PostMessageW(hwnd, WM_NULL, 0, 0);

            match cmd {
                CMD_SHOW => (st.on_action)(TrayAction::Show),
                CMD_RESUME_ALL => (st.on_action)(TrayAction::ResumeAll),
                CMD_PAUSE_ALL => (st.on_action)(TrayAction::PauseAll),
                CMD_QUIT => (st.on_action)(TrayAction::Quit),
                _ => {}
            }
        }
    }

    unsafe extern "system" fn tray_wnd_proc(
        hwnd: isize,
        msg: u32,
        w_param: usize,
        l_param: isize,
    ) -> isize {
        let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *mut TrayState;
        if !ptr.is_null() {
            // Handle teardown messages BEFORE creating `&TrayState` so `DestroyWindow` / `Box::from_raw`
            // never violate Rust's aliasing rules on the same call stack.
            if msg == WM_NCDESTROY {
                unsafe {
                    SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                    let boxed = Box::from_raw(ptr);
                    if boxed.owns_icon && boxed.h_icon != 0 {
                        DestroyIcon(boxed.h_icon);
                    }
                }
                return 0;
            }
            if msg == WM_CLOSE {
                let h_icon = unsafe { (*ptr).h_icon };
                let nid = build_nid(hwnd, h_icon);
                unsafe {
                    Shell_NotifyIconW(NIM_DELETE, &nid);
                    DestroyWindow(hwnd);
                }
                return 0;
            }
            if msg == WM_DESTROY {
                unsafe { PostQuitMessage(0) };
                return 0;
            }

            let st = unsafe { &*ptr };
            if msg == WM_TRAY_CALLBACK {
                let ev = (l_param as u32) & 0xFFFF;
                match ev {
                    WM_LBUTTONUP | WM_LBUTTONDBLCLK => {
                        (st.on_action)(TrayAction::Show);
                        return 0;
                    }
                    WM_RBUTTONUP | WM_CONTEXTMENU => {
                        unsafe { show_context_menu(hwnd, st) };
                        return 0;
                    }
                    _ => {}
                }
            } else if st.taskbar_created_msg != 0 && msg == st.taskbar_created_msg {
                let nid = build_nid(hwnd, st.h_icon);
                unsafe {
                    Shell_NotifyIconW(NIM_ADD, &nid);
                }
                return 0;
            }
        }
        unsafe { DefWindowProcW(hwnd, msg, w_param, l_param) }
    }

    pub struct TrayIconHandle {
        hwnd: Arc<AtomicIsize>,
    }

    impl TrayIconHandle {
        pub fn remove(&self) {
            let h = self.hwnd.swap(0, Ordering::AcqRel);
            if h != 0 {
                unsafe {
                    PostMessageW(h, WM_CLOSE, 0, 0);
                }
            }
        }
    }

    impl Drop for TrayIconHandle {
        fn drop(&mut self) {
            self.remove();
        }
    }

    pub fn start_tray_icon<F>(settings: Arc<RwLock<Settings>>, on_action: F) -> Option<TrayIconHandle>
    where
        F: Fn(TrayAction) + Send + Sync + 'static,
    {
        let hwnd_slot = Arc::new(AtomicIsize::new(0));
        let hwnd_slot_bg = hwnd_slot.clone();
        let (ready_tx, ready_rx) = std::sync::mpsc::sync_channel::<bool>(1);

        let spawn_res = std::thread::Builder::new()
            .name("mqtorrent-tray".to_string())
            .spawn(move || unsafe {
                let h_instance = GetModuleHandleW(std::ptr::null());
                let class_name = to_wide_null("MqTorrentTrayWndClass_v1");

                let wc = WndClassExW {
                    cb_size: std::mem::size_of::<WndClassExW>() as u32,
                    style: 0,
                    lpfn_wnd_proc: tray_wnd_proc,
                    cb_cls_extra: 0,
                    cb_wnd_extra: 0,
                    h_instance,
                    h_icon: 0,
                    h_cursor: 0,
                    hbr_background: 0,
                    lpsz_menu_name: std::ptr::null(),
                    lpsz_class_name: class_name.as_ptr(),
                    h_icon_sm: 0,
                };
                RegisterClassExW(&wc);

                let hwnd = CreateWindowExW(
                    0,
                    class_name.as_ptr(),
                    class_name.as_ptr(),
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                    h_instance,
                    std::ptr::null(),
                );
                if hwnd == 0 {
                    let _ = ready_tx.send(false);
                    return;
                }

                let cx = GetSystemMetrics(SM_CXSMICON).max(16);
                let cy = GetSystemMetrics(SM_CYSMICON).max(16);
                let mut owns_icon = true;
                let icon_res_id = std::ptr::without_provenance::<u16>(1);
                let mut h_icon = LoadImageW(
                    h_instance,
                    icon_res_id,
                    IMAGE_ICON,
                    cx,
                    cy,
                    LR_DEFAULTCOLOR,
                );
                if h_icon == 0 {
                    owns_icon = false;
                    h_icon = LoadIconW(h_instance, icon_res_id);
                }
                if h_icon == 0 {
                    owns_icon = false;
                    // IDI_APPLICATION = 32512
                    h_icon = LoadIconW(0, std::ptr::without_provenance::<u16>(32512));
                }

                let taskbar_msg_name = to_wide_null("TaskbarCreated");
                let taskbar_created_msg = RegisterWindowMessageW(taskbar_msg_name.as_ptr());

                let state = Box::new(TrayState {
                    settings,
                    on_action: Box::new(on_action),
                    h_icon,
                    owns_icon,
                    taskbar_created_msg,
                });
                let state_ptr = Box::into_raw(state);
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);

                let nid = build_nid(hwnd, h_icon);
                let added = Shell_NotifyIconW(NIM_ADD, &nid) != 0;
                if !added {
                    DestroyWindow(hwnd);
                    let _ = ready_tx.send(false);
                    return;
                }

                hwnd_slot_bg.store(hwnd, Ordering::Release);
                let _ = ready_tx.send(true);

                let mut msg = Msg::default();
                while GetMessageW(&mut msg, 0, 0, 0) > 0 {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
                hwnd_slot_bg.store(0, Ordering::Release);
            });

        if spawn_res.is_err() {
            return None;
        }
        match ready_rx.recv_timeout(std::time::Duration::from_secs(2)) {
            Ok(true) => Some(TrayIconHandle { hwnd: hwnd_slot }),
            _ => None,
        }
    }

    pub fn bring_window_to_front(hwnd: isize) {
        if hwnd == 0 {
            return;
        }
        unsafe {
            if IsIconic(hwnd) != 0 {
                ShowWindow(hwnd, SW_RESTORE);
            } else {
                ShowWindow(hwnd, SW_SHOW);
            }
            SetForegroundWindow(hwnd);
        }
    }
}

#[cfg(windows)]
pub use win_tray::{bring_window_to_front, start_tray_icon};

// ---------------------------------------------------------------------------
// Native Windows Taskbar Progress Bar (COM ITaskbarList3 — zero extra crates)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TaskbarProgressState {
    #[default]
    None,
    Indeterminate,
    Normal(u64, u64),
    Paused(u64, u64),
    Error(u64, u64),
}

#[cfg(windows)]
mod win_taskbar {
    use super::TaskbarProgressState;
    use std::ffi::c_void;

    const CLSCTX_INPROC_SERVER: u32 = 0x1;
    const TBPF_NOPROGRESS: u32 = 0x0;
    const TBPF_INDETERMINATE: u32 = 0x1;
    const TBPF_NORMAL: u32 = 0x2;
    const TBPF_ERROR: u32 = 0x4;
    const TBPF_PAUSED: u32 = 0x8;

    #[repr(C)]
    struct Guid {
        data1: u32,
        data2: u16,
        data3: u16,
        data4: [u8; 8],
    }

    // CLSID_TaskbarList = {56FDF344-FD6D-11d0-958A-006097C9A090}
    const CLSID_TASKBAR_LIST: Guid = Guid {
        data1: 0x56FD_F344,
        data2: 0xFD6D,
        data3: 0x11d0,
        data4: [0x95, 0x8A, 0x00, 0x60, 0x97, 0xC9, 0xA0, 0x90],
    };

    // IID_ITaskbarList3 = {EA1AFB91-9E28-4B86-90E9-9E9F8A5EEFAF}
    const IID_ITASKBAR_LIST3: Guid = Guid {
        data1: 0xEA1A_FB91,
        data2: 0x9E28,
        data3: 0x4B86,
        data4: [0x90, 0xE9, 0x9E, 0x9F, 0x8A, 0x5E, 0xEF, 0xAF],
    };

    #[repr(C)]
    struct ITaskbarList3Vtbl {
        // IUnknown
        query_interface: unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32,
        add_ref: unsafe extern "system" fn(*mut c_void) -> u32,
        release: unsafe extern "system" fn(*mut c_void) -> u32,
        // ITaskbarList
        hr_init: unsafe extern "system" fn(*mut c_void) -> i32,
        add_tab: unsafe extern "system" fn(*mut c_void, isize) -> i32,
        delete_tab: unsafe extern "system" fn(*mut c_void, isize) -> i32,
        activate_tab: unsafe extern "system" fn(*mut c_void, isize) -> i32,
        set_active_alt: unsafe extern "system" fn(*mut c_void, isize) -> i32,
        // ITaskbarList2
        mark_fullscreen_window: unsafe extern "system" fn(*mut c_void, isize, i32) -> i32,
        // ITaskbarList3
        set_progress_value: unsafe extern "system" fn(*mut c_void, isize, u64, u64) -> i32,
        set_progress_state: unsafe extern "system" fn(*mut c_void, isize, u32) -> i32,
    }

    #[repr(C)]
    struct ITaskbarList3 {
        vtbl: *const ITaskbarList3Vtbl,
    }

    #[link(name = "ole32")]
    unsafe extern "system" {
        fn CoCreateInstance(
            rclsid: *const Guid,
            p_unk_outer: *mut c_void,
            dw_cls_context: u32,
            riid: *const Guid,
            ppv: *mut *mut c_void,
        ) -> i32;
    }

    pub struct TaskbarProgress {
        ptr: *mut ITaskbarList3,
        last: TaskbarProgressState,
    }

    impl TaskbarProgress {
        pub fn new() -> Option<Self> {
            let mut raw: *mut c_void = std::ptr::null_mut();
            let hr = unsafe {
                CoCreateInstance(
                    &CLSID_TASKBAR_LIST,
                    std::ptr::null_mut(),
                    CLSCTX_INPROC_SERVER,
                    &IID_ITASKBAR_LIST3,
                    &mut raw,
                )
            };
            if hr < 0 || raw.is_null() {
                return None;
            }
            let ptr = raw as *mut ITaskbarList3;
            let init_hr = unsafe { ((*(*ptr).vtbl).hr_init)(raw) };
            if init_hr < 0 {
                unsafe {
                    ((*(*ptr).vtbl).release)(raw);
                }
                return None;
            }
            Some(Self {
                ptr,
                last: TaskbarProgressState::None,
            })
        }

        pub fn set(&mut self, hwnd: isize, state: TaskbarProgressState) {
            if hwnd == 0 || self.ptr.is_null() || self.last == state {
                return;
            }
            self.last = state;
            self.apply(hwnd, state);
        }

        /// Re-applies the last known progress state (needed after SW_HIDE -> SW_SHOW from tray,
        /// because Windows Explorer resets a window's taskbar button state when recreated).
        pub fn reapply(&mut self, hwnd: isize) {
            if hwnd == 0 || self.ptr.is_null() || self.last == TaskbarProgressState::None {
                return;
            }
            self.apply(hwnd, self.last);
        }

        fn apply(&self, hwnd: isize, state: TaskbarProgressState) {
            let raw = self.ptr as *mut c_void;
            unsafe {
                let vtbl = &*(*self.ptr).vtbl;
                match state {
                    TaskbarProgressState::None => {
                        let _ = (vtbl.set_progress_state)(raw, hwnd, TBPF_NOPROGRESS);
                    }
                    TaskbarProgressState::Indeterminate => {
                        let _ = (vtbl.set_progress_state)(raw, hwnd, TBPF_INDETERMINATE);
                    }
                    TaskbarProgressState::Normal(done, total) => {
                        let _ = (vtbl.set_progress_state)(raw, hwnd, TBPF_NORMAL);
                        let _ = (vtbl.set_progress_value)(raw, hwnd, done, total.max(1));
                    }
                    TaskbarProgressState::Paused(done, total) => {
                        let _ = (vtbl.set_progress_state)(raw, hwnd, TBPF_PAUSED);
                        let _ = (vtbl.set_progress_value)(raw, hwnd, done, total.max(1));
                    }
                    TaskbarProgressState::Error(done, total) => {
                        let _ = (vtbl.set_progress_state)(raw, hwnd, TBPF_ERROR);
                        let _ = (vtbl.set_progress_value)(raw, hwnd, done, total.max(1));
                    }
                }
            }
        }
    }

    impl Drop for TaskbarProgress {
        fn drop(&mut self) {
            if !self.ptr.is_null() {
                let raw = self.ptr as *mut c_void;
                unsafe {
                    ((*(*self.ptr).vtbl).release)(raw);
                }
                self.ptr = std::ptr::null_mut();
            }
        }
    }
}

#[cfg(windows)]
pub use win_taskbar::TaskbarProgress;

#[cfg(not(windows))]
pub struct TaskbarProgress;

#[cfg(not(windows))]
impl TaskbarProgress {
    pub fn new() -> Option<Self> {
        None
    }
    pub fn set(&mut self, _hwnd: isize, _state: TaskbarProgressState) {}
    pub fn reapply(&mut self, _hwnd: isize) {}
}

#[cfg(not(windows))]
pub struct TrayIconHandle;

#[cfg(not(windows))]
impl TrayIconHandle {
    pub fn remove(&self) {}
}

#[cfg(not(windows))]
pub fn start_tray_icon<F>(
    _settings: Arc<std::sync::RwLock<crate::settings::Settings>>,
    _on_action: F,
) -> Option<TrayIconHandle>
where
    F: Fn(TrayAction) + Send + Sync + 'static,
{
    None
}

#[cfg(not(windows))]
pub fn bring_window_to_front(_hwnd: isize) {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    #[test]
    fn test_ipc_handshake_auth_concurrency_and_foreign_server_rejection() {
        let token = generate_session_token();
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind test listener");
        let addr = listener.local_addr().unwrap();
        let (tx, rx) = mpsc::channel::<String>();
        start_ipc_listener(listener, token.clone(), tx);

        // 1. Valid authenticated IPC client forwards args
        let args = vec![
            "magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567".to_string(),
            "C:\\Test\\sample.torrent".to_string(),
        ];
        assert!(forward_to_running_instance_on(addr, &token, &args));
        assert_eq!(
            rx.recv_timeout(Duration::from_secs(2)).unwrap(),
            IPC_FOCUS_SENTINEL
        );
        assert_eq!(rx.recv_timeout(Duration::from_secs(2)).unwrap(), args[0]);
        assert_eq!(rx.recv_timeout(Duration::from_secs(2)).unwrap(), args[1]);

        // 2. Wrong token must be rejected
        assert!(!forward_to_running_instance_on(
            addr,
            "0000000000000000000000000000000000000000000000000000000000000000",
            &["evil.torrent".to_string()]
        ));

        // 3. Invalid UTF-8 after valid handshake must NOT spin or hang listener
        {
            let mut bad = TcpStream::connect(addr).unwrap();
            let _ = bad.set_read_timeout(Some(Duration::from_millis(500)));
            writeln!(bad, "{IPC_HANDSHAKE_PREFIX}{token}").unwrap();
            bad.flush().unwrap();
            let mut r = BufReader::new(bad.try_clone().unwrap());
            let mut ack = String::new();
            r.read_line(&mut ack).unwrap();
            assert_eq!(ack.trim(), format!("{IPC_ACK_PREFIX}{token}"));
            bad.write_all(&[0xff, 0xfe, b'\n']).unwrap();
            bad.flush().unwrap();
        }

        // 4. 16 concurrent clients (> old limit of 8) must ALL succeed without dropping args
        let handles: Vec<_> = (0..16)
            .map(|i| {
                let tok = token.clone();
                std::thread::spawn(move || {
                    forward_to_running_instance_on(addr, &tok, &[format!("batch_{i}.torrent")])
                })
            })
            .collect();
        for h in handles {
            assert!(h.join().unwrap(), "concurrent IPC client failed");
        }
        let mut received = std::collections::HashSet::new();
        while received.len() < 16 {
            let msg = rx.recv_timeout(Duration::from_secs(3)).unwrap();
            if msg.starts_with("batch_") {
                received.insert(msg);
            }
        }
        assert_eq!(received.len(), 16);

        // 5. Foreign TCP server without matching token ACK must NOT be mistaken for MqTorrent
        let foreign = TcpListener::bind("127.0.0.1:0").unwrap();
        let foreign_addr = foreign.local_addr().unwrap();
        std::thread::spawn(move || {
            if let Ok((mut s, _)) = foreign.accept() {
                let _ = writeln!(s, "HTTP/1.1 400 Bad Request");
                let _ = s.flush();
            }
        });
        assert!(!forward_to_running_instance_on(foreign_addr, &token, &[]));
    }

    #[test]
    fn test_ipc_forward_times_out_fast_on_unresponsive_socket() {
        // Simulate a hung/zombie process whose listening socket stays open in the OS backlog
        // without accepting or replying.
        let zombie = TcpListener::bind("127.0.0.1:0").expect("bind silent listener");
        let zombie_addr = zombie.local_addr().unwrap();
        let token = generate_session_token();

        let started = Instant::now();
        let ok = forward_to_running_instance_on(zombie_addr, &token, &[]);
        let elapsed = started.elapsed();

        drop(zombie);
        assert!(!ok);
        assert!(
            elapsed < Duration::from_millis(1500),
            "expected fast timeout on unresponsive socket, took {:?}",
            elapsed
        );
    }

    #[test]
    fn test_is_process_alive_distinguishes_self_vs_invalid_pid() {
        assert!(is_process_alive(std::process::id()));
        assert!(!is_process_alive(0));
    }

    #[test]
    fn test_ipc_rejects_oversized_line_without_oom() {
        let token = generate_session_token();
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind test listener");
        let addr = listener.local_addr().unwrap();
        let (tx, rx) = mpsc::channel::<String>();
        start_ipc_listener(listener, token.clone(), tx);

        // Send a huge payload with no newline after valid handshake
        {
            let mut flood = TcpStream::connect(addr).unwrap();
            let _ = flood.set_read_timeout(Some(Duration::from_millis(500)));
            let _ = flood.set_write_timeout(Some(Duration::from_millis(500)));
            writeln!(flood, "{IPC_HANDSHAKE_PREFIX}{token}").unwrap();
            flood.flush().unwrap();
            let mut r = BufReader::new(flood.try_clone().unwrap());
            let mut ack = String::new();
            r.read_line(&mut ack).unwrap();
            assert_eq!(ack.trim(), format!("{IPC_ACK_PREFIX}{token}"));

            let huge = vec![b'A'; (IPC_MAX_LINE_BYTES as usize) * 4];
            let _ = flood.write_all(&huge);
            let _ = flood.flush();
        }

        // Listener must stay healthy and serve a valid client next
        assert!(forward_to_running_instance_on(
            addr,
            &token,
            &["ok.torrent".to_string()]
        ));
        let mut got_ok = false;
        for _ in 0..4 {
            if let Ok(msg) = rx.recv_timeout(Duration::from_secs(2))
                && msg == "ok.torrent"
            {
                got_ok = true;
                break;
            }
        }
        assert!(got_ok, "expected ok.torrent after oversized IPC client");
    }

    #[test]
    fn test_resolve_cli_arg_resolves_relative_and_preserves_urls() {
        let mag = "magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567";
        assert_eq!(resolve_cli_arg(mag), mag);
        let url = "https://example.org/file.torrent";
        assert_eq!(resolve_cli_arg(url), url);

        let rel = resolve_cli_arg("sample.torrent");
        assert!(Path::new(&rel).is_absolute());
        assert!(rel.ends_with("sample.torrent"));
    }

    #[test]
    fn test_get_disk_space_returns_none_for_nonexistent_drive() {
        // Pick a drive letter that does not exist on this system
        let missing_drive = ('Z'..='A')
            .rev()
            .map(|c| format!("{c}:\\"))
            .find(|root| !Path::new(root).exists());
        if let Some(root) = missing_drive {
            let p = Path::new(&root).join("MqTorrentNonExistentDir");
            assert!(
                get_disk_space(&p).is_none(),
                "must not fall back to C:\\ for missing drive {root}"
            );
        }
    }

    #[test]
    fn test_clipboard_parsing_consistency() {
        let h1 = "0123456789abcdef0123456789abcdef01234567";
        let h2 = "fedcba9876543210fedcba9876543210fedcba98";
        let hybrid = format!("magnet:?xt.1=urn:btih:{h1}&xt.2=urn:btmh:1220deadbeef");
        let broken = "magnet:?xt=urn:btih:not_a_real_hash_value_but_long_enough_for_45";

        // Auto-watch banner accepts hybrid magnet and rejects broken magnet
        assert_eq!(parse_clipboard_torrent_link(&hybrid).as_deref(), Some(hybrid.as_str()));
        assert_eq!(parse_clipboard_torrent_link(broken), None);

        // Paste parser accepts multi-line hashes, hybrid magnets, and HTTP URLs without .torrent suffix
        assert!(parse_clipboard_paste_text(&format!("{h1}\n{h2}")).is_some());
        assert!(parse_clipboard_paste_text(&hybrid).is_some());
        assert!(parse_clipboard_paste_text("https://tracker.example.org/dl.php?id=42").is_some());
        assert!(parse_clipboard_paste_text(broken).is_none());
        assert!(parse_clipboard_paste_text("hello world").is_none());
    }

    #[cfg(all(windows, target_pointer_width = "64"))]
    #[test]
    fn test_notify_icon_data_w_abi_size_x64() {
        assert_eq!(std::mem::size_of::<win_tray::NotifyIconDataW>(), 976);
    }
}
