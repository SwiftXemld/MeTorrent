#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod engine;
mod port_forward;
mod server;
mod settings;
mod system;
mod torrent_creator;

use engine::{EngineCommand, LogLevel, TorrentDisplayState, TorrentEngine, TorrentView};
use server::{AppState, WindowSignal, start_http_server};
use settings::{Settings, ThemePreset};
use system::TaskbarProgressState;
use std::sync::{Arc, RwLock, mpsc};
use std::time::{Duration, Instant};
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
#[cfg(windows)]
use tao::platform::windows::WindowExtWindows;
use tao::window::{Icon, Theme, Window, WindowBuilder};
#[cfg(windows)]
use wry::WebViewExtWindows;
use wry::{DragDropEvent, WebView, WebViewBuilder};

fn main() -> anyhow::Result<()> {
    let _ = tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("warn")),
        )
        .try_init();

    // Atomically claim single-instance mutex + ephemeral authenticated IPC before slow init,
    // or forward resolved CLI args (.torrent / magnet:) to the already-running instance.
    let cli_args: Vec<String> = std::env::args()
        .skip(1)
        .map(|a| system::resolve_cli_arg(&a))
        .filter(|a| !a.is_empty())
        .collect();
    let (ipc_listener, ipc_token, ipc_guard) = match system::acquire_single_instance(&cli_args) {
        system::SingleInstance::Forwarded | system::SingleInstance::AlreadyRunning => return Ok(()),
        system::SingleInstance::Primary {
            listener,
            token,
            _guard,
        } => (listener, token, _guard),
    };
    let mut ipc_guard = Some(ipc_guard);

    // Start accepting IPC connections immediately so rapid multi-file launches never race.
    let (ipc_tx, ipc_rx) = mpsc::channel::<String>();
    system::start_ipc_listener(ipc_listener, ipc_token, ipc_tx);

    let initial_settings = Settings::load();
    let initial_preset = initial_settings.theme;
    let initial_theme = if initial_preset.is_dark() {
        Theme::Dark
    } else {
        Theme::Light
    };
    let bg_rgba = theme_canvas_rgba(initial_preset);

    let initial_w = if initial_settings.window_width >= 940 {
        initial_settings.window_width.min(3840) as f64
    } else {
        1340.0
    };
    let initial_h = if initial_settings.window_height >= 580 {
        initial_settings.window_height.min(2160) as f64
    } else {
        840.0
    };

    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .worker_threads(4)
        .thread_name("mqtorrent-rt")
        .build()?;

    let event_loop = EventLoopBuilder::<WindowSignal>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let settings_arc = Arc::new(RwLock::new(initial_settings));
    let engine = TorrentEngine::spawn_on(rt.handle(), settings_arc.clone());
    let app_state = AppState::new(engine.clone(), settings_arc, proxy.clone());

    for arg in &cli_args {
        app_state.push_incoming_arg(arg);
    }

    // Drain incoming single-instance IPC messages into AppState
    let ipc_state = app_state.clone();
    std::thread::Builder::new()
        .name("mqtorrent-ipc-dispatch".to_string())
        .spawn(move || {
            while let Ok(arg) = ipc_rx.recv() {
                ipc_state.push_incoming_arg(&arg);
            }
        })
        .ok();

    let http_port = rt.block_on(start_http_server(app_state.clone()))?;
    let app_url = format!("http://127.0.0.1:{http_port}/");

    let icon = build_window_icon();

    let window = WindowBuilder::new()
        .with_title("MqTorrent")
        .with_inner_size(LogicalSize::new(initial_w, initial_h))
        .with_min_inner_size(LogicalSize::new(940.0, 580.0))
        .with_theme(Some(initial_theme))
        .with_background_color(bg_rgba)
        .with_window_icon(icon)
        .with_visible(false)
        .build(&event_loop)?;

    #[cfg(windows)]
    app_state.set_window_hwnd(window.hwnd());

    apply_window_theme(&window, None, initial_preset);

    let mut webview: Option<WebView> = Some(build_webview(
        &window,
        &app_url,
        bg_rgba,
        &app_state,
        &proxy,
    )?);

    // Reveal the window only after DWM titlebar colors and WebView2 background are applied
    // to prevent a white frame / light titlebar flash on startup.
    if let Some(ref wv) = webview {
        let _ = wv.set_visible(true);
    }
    window.set_visible(true);

    let tray_proxy = proxy.clone();
    let tray_engine = engine.clone();
    let tray_handle = system::start_tray_icon(app_state.settings.clone(), move |action| match action {
        system::TrayAction::Show => {
            let _ = tray_proxy.send_event(WindowSignal::Focus);
        }
        system::TrayAction::ResumeAll => {
            tray_engine.send(EngineCommand::ResumeAll { reply: None });
        }
        system::TrayAction::PauseAll => {
            tray_engine.send(EngineCommand::PauseAll { reply: None });
        }
        system::TrayAction::Quit => {
            let _ = tray_proxy.send_event(WindowSignal::Quit);
        }
    });

    let save_window_size = |win: &Window, settings: &Arc<RwLock<Settings>>, sync: bool| {
        if win.is_visible() && !win.is_minimized() && !win.is_maximized() {
            let scale = win.scale_factor().max(0.5);
            let size = win.inner_size();
            let lw = (size.width as f64 / scale).round() as u32;
            let lh = (size.height as f64 / scale).round() as u32;
            if lw >= 940
                && lh >= 580
                && let Ok(mut s) = settings.write()
                && (s.window_width != lw || s.window_height != lh)
            {
                s.window_width = lw;
                s.window_height = lh;
                let snap = s.clone();
                if sync {
                    let _ = snap.save();
                } else {
                    std::thread::spawn(move || {
                        let _ = snap.save();
                    });
                }
            }
        }
    };

    // Lightweight background monitor for Windows taskbar progress (works even while minimized).
    let tb_snapshot = engine.snapshot.clone();
    let tb_proxy = proxy.clone();
    rt.spawn(async move {
        let mut ticker = tokio::time::interval(Duration::from_millis(1200));
        let mut last = TaskbarProgressState::None;
        loop {
            ticker.tick().await;
            let next = tb_snapshot
                .read()
                .map(|s| compute_taskbar_progress(&s.torrents))
                .unwrap_or(TaskbarProgressState::None);
            if next != last {
                last = next;
                if tb_proxy
                    .send_event(WindowSignal::TaskbarProgress(next))
                    .is_err()
                {
                    break;
                }
            }
        }
    });

    let shutdown_state = app_state.clone();
    let rebuild_proxy = proxy.clone();
    let mut recovery_guard = WebViewRecoveryGuard::new();
    let mut taskbar = system::TaskbarProgress::new();
    let mut exiting = false;
    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        let mut perform_exit = |win: &Window, wv_slot: &mut Option<WebView>, cf: &mut ControlFlow| {
            if exiting {
                return;
            }
            exiting = true;
            save_window_size(win, &shutdown_state.settings, true);
            if let Some(ref mut tb) = taskbar {
                #[cfg(windows)]
                tb.set(win.hwnd(), TaskbarProgressState::None);
            }
            // Hide the window and remove the tray icon immediately so exiting feels instantaneous
            // while librqbit flushes session.json cleanly in the background.
            win.set_visible(false);
            *wv_slot = None;
            if let Some(ref th) = tray_handle {
                th.remove();
            }
            let (ack_tx, ack_rx) = tokio::sync::oneshot::channel();
            engine.send(EngineCommand::Shutdown(Some(ack_tx)));
            rt.block_on(async {
                let _ = tokio::time::timeout(Duration::from_millis(600), ack_rx).await;
            });
            // tao's EventLoop::run exits via process::exit(0) without unwinding main() locals,
            // so explicitly drop the single-instance guard here to delete ipc.json and release the mutex.
            drop(ipc_guard.take());
            *cf = ControlFlow::Exit;
        };

        match event {
            Event::UserEvent(WindowSignal::Focus) => {
                if let Some(ref wv) = webview {
                    let _ = wv.set_visible(true);
                }
                window.set_visible(true);
                window.set_minimized(false);
                window.set_focus();
                #[cfg(windows)]
                {
                    system::bring_window_to_front(window.hwnd());
                    if let Some(ref mut tb) = taskbar {
                        tb.reapply(window.hwnd());
                    }
                }
                if webview.is_none() && !exiting && !recovery_guard.is_in_progress() {
                    recovery_guard.reset();
                    let _ = rebuild_proxy.send_event(WindowSignal::RebuildWebView {
                        reason_ru: "ручное восстановление",
                        reason_en: "manual recovery",
                        attempt: 1,
                    });
                }
            }
            Event::UserEvent(WindowSignal::SetTheme(preset)) => {
                apply_window_theme(&window, webview.as_ref(), preset);
            }
            Event::UserEvent(WindowSignal::TaskbarProgress(tb_state)) => {
                if !exiting
                    && let Some(ref mut tb) = taskbar
                {
                    #[cfg(windows)]
                    tb.set(window.hwnd(), tb_state);
                }
            }
            Event::UserEvent(WindowSignal::DndOverlay(show)) => {
                if let Some(ref wv) = webview {
                    let script = if show {
                        "window.__setDndOverlay && window.__setDndOverlay(true);"
                    } else {
                        "window.__setDndOverlay && window.__setDndOverlay(false);"
                    };
                    let _ = wv.evaluate_script(script);
                }
            }
            Event::UserEvent(WindowSignal::PollNow) => {
                if let Some(ref wv) = webview {
                    let _ = wv.evaluate_script("window.__pollNow && window.__pollNow();");
                }
            }
            Event::UserEvent(WindowSignal::WebViewProcessFailed {
                reason_ru,
                reason_en,
            }) => {
                if exiting {
                    return;
                }
                match recovery_guard.try_begin(Instant::now()) {
                    RecoveryDecision::Ignored => {}
                    RecoveryDecision::LimitReached => {
                        webview = None;
                        engine.push_log_bi(
                            LogLevel::Error,
                            format!(
                                "WebView2 завершился слишком много раз подряд ({reason_ru}). \
                                 Автовосстановление приостановлено — откройте окно из трея для повторной попытки."
                            ),
                            format!(
                                "WebView2 exited too many times in a row ({reason_en}). \
                                 Auto-recovery paused — open the window from the tray to retry."
                            ),
                        );
                    }
                    RecoveryDecision::Proceed { .. } => {
                        // Drop the dead controller and detach wry's parent subclass first,
                        // then give WebView2 child processes a brief moment to exit cleanly.
                        webview = None;
                        engine.push_log_bi(
                            LogLevel::Warn,
                            format!(
                                "Процесс WebView2 завершился ({reason_ru}). Перезапуск интерфейса..."
                            ),
                            format!(
                                "WebView2 process exited ({reason_en}). Restarting interface..."
                            ),
                        );
                        schedule_webview_rebuild(
                            rebuild_proxy.clone(),
                            Duration::from_millis(250),
                            reason_ru,
                            reason_en,
                            1,
                        );
                    }
                }
            }
            Event::UserEvent(WindowSignal::RebuildWebView {
                reason_ru,
                reason_en,
                attempt,
            }) => {
                if exiting {
                    return;
                }
                if webview.is_some() {
                    recovery_guard.mark_succeeded();
                    return;
                }
                let preset = shutdown_state
                    .settings
                    .read()
                    .map(|s| s.theme)
                    .unwrap_or(ThemePreset::Midnight);
                let rgba = theme_canvas_rgba(preset);
                match build_webview(&window, &app_url, rgba, &shutdown_state, &rebuild_proxy) {
                    Ok(new_wv) => {
                        apply_window_theme(&window, Some(&new_wv), preset);
                        webview = Some(new_wv);
                        recovery_guard.mark_succeeded();
                        engine.push_log_bi(
                            LogLevel::Info,
                            format!("Интерфейс WebView2 восстановлен ({reason_ru})"),
                            format!("WebView2 interface recovered ({reason_en})"),
                        );
                        let is_en = shutdown_state.is_english();
                        shutdown_state.push_toast(
                            if is_en {
                                "Interface recovered after WebView2 restart"
                            } else {
                                "Интерфейс восстановлен после перезапуска WebView2"
                            },
                            "info",
                        );
                    }
                    Err(err) => {
                        if attempt < WEBVIEW_REBUILD_MAX_ATTEMPTS {
                            engine.push_log_bi(
                                LogLevel::Warn,
                                format!(
                                    "Попытка {attempt} восстановления WebView2 не удалась: {err}. Повтор..."
                                ),
                                format!(
                                    "WebView2 recovery attempt {attempt} failed: {err}. Retrying..."
                                ),
                            );
                            let delay = Duration::from_millis(500 * u64::from(attempt));
                            schedule_webview_rebuild(
                                rebuild_proxy.clone(),
                                delay,
                                reason_ru,
                                reason_en,
                                attempt + 1,
                            );
                        } else {
                            recovery_guard.mark_failed_permanently();
                            engine.push_log_bi(
                                LogLevel::Error,
                                format!(
                                    "Не удалось восстановить WebView2 после {attempt} попыток: {err}"
                                ),
                                format!(
                                    "Failed to recover WebView2 after {attempt} attempts: {err}"
                                ),
                            );
                        }
                    }
                }
            }
            Event::UserEvent(WindowSignal::Quit) => {
                perform_exit(&window, &mut webview, control_flow);
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                let to_tray = tray_handle.is_some()
                    && shutdown_state
                        .settings
                        .read()
                        .map(|s| s.minimize_to_tray)
                        .unwrap_or(true);
                if to_tray {
                    save_window_size(&window, &shutdown_state.settings, false);
                    if let Some(ref wv) = webview {
                        let _ = wv.set_visible(false);
                    }
                    window.set_visible(false);
                } else {
                    perform_exit(&window, &mut webview, control_flow);
                }
            }
            _ => {}
        }
    });
}

const WEBVIEW_REBUILD_MAX_ATTEMPTS: u8 = 4;

fn build_webview(
    window: &Window,
    app_url: &str,
    bg_rgba: (u8, u8, u8, u8),
    app_state: &Arc<AppState>,
    proxy: &EventLoopProxy<WindowSignal>,
) -> anyhow::Result<WebView> {
    let dnd_state = Arc::clone(app_state);
    let dnd_proxy = proxy.clone();
    let webview = WebViewBuilder::new()
        .with_url(app_url)
        .with_background_color(bg_rgba)
        .with_devtools(cfg!(debug_assertions))
        .with_drag_drop_handler(move |event| {
            match event {
                DragDropEvent::Enter { paths, .. } => {
                    let has_torrent = paths.is_empty()
                        || paths.iter().any(|p| {
                            p.extension()
                                .and_then(|e| e.to_str())
                                .is_some_and(|e| e.eq_ignore_ascii_case("torrent"))
                        });
                    if has_torrent {
                        let _ = dnd_proxy.send_event(WindowSignal::DndOverlay(true));
                    }
                }
                DragDropEvent::Leave => {
                    let _ = dnd_proxy.send_event(WindowSignal::DndOverlay(false));
                }
                DragDropEvent::Drop { paths, .. } => {
                    let _ = dnd_proxy.send_event(WindowSignal::DndOverlay(false));
                    let mut accepted = 0usize;
                    for p in &paths {
                        if p.extension()
                            .and_then(|e| e.to_str())
                            .is_some_and(|e| e.eq_ignore_ascii_case("torrent"))
                        {
                            dnd_state.push_incoming_arg(&p.to_string_lossy());
                            accepted += 1;
                        }
                    }
                    if accepted == 0 && !paths.is_empty() {
                        let is_en = dnd_state.is_english();
                        dnd_state.push_toast(
                            if is_en {
                                "Only .torrent files can be dropped here"
                            } else {
                                "Поддерживается перетаскивание только .torrent-файлов"
                            },
                            "err",
                        );
                    }
                    if !paths.is_empty() {
                        let _ = dnd_proxy.send_event(WindowSignal::PollNow);
                    }
                }
                _ => {}
            }
            false
        })
        .build(window)?;

    #[cfg(windows)]
    attach_webview_process_failed_handler(&webview, proxy.clone());

    Ok(webview)
}

fn schedule_webview_rebuild(
    proxy: EventLoopProxy<WindowSignal>,
    delay: Duration,
    reason_ru: &'static str,
    reason_en: &'static str,
    attempt: u8,
) {
    let _ = std::thread::Builder::new()
        .name("mqtorrent-wv-recover".to_string())
        .spawn(move || {
            std::thread::sleep(delay);
            let _ = proxy.send_event(WindowSignal::RebuildWebView {
                reason_ru,
                reason_en,
                attempt,
            });
        });
}

#[cfg(windows)]
fn fatal_process_failed_reason(
    kind: webview2_com::Microsoft::Web::WebView2::Win32::COREWEBVIEW2_PROCESS_FAILED_KIND,
) -> Option<(&'static str, &'static str)> {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED,
        COREWEBVIEW2_PROCESS_FAILED_KIND_FRAME_RENDER_PROCESS_EXITED,
        COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED,
        COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_UNRESPONSIVE,
    };

    if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED {
        Some(("процесс браузера завершён", "browser process exited"))
    } else if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED {
        Some(("процесс рендеринга завершён", "render process exited"))
    } else if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_UNRESPONSIVE {
        Some((
            "процесс рендеринга не отвечает",
            "render process unresponsive",
        ))
    } else if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_FRAME_RENDER_PROCESS_EXITED {
        Some(("процесс фрейма завершён", "frame render process exited"))
    } else {
        // GPU / utility / sandbox helper processes are restarted automatically by WebView2.
        None
    }
}

#[cfg(windows)]
fn attach_webview_process_failed_handler(webview: &WebView, proxy: EventLoopProxy<WindowSignal>) {
    use std::sync::atomic::{AtomicBool, Ordering};
    use webview2_com::Microsoft::Web::WebView2::Win32::COREWEBVIEW2_PROCESS_FAILED_KIND;
    use webview2_com::ProcessFailedEventHandler;

    let core = webview.webview();
    let triggered = Arc::new(AtomicBool::new(false));
    let handler = ProcessFailedEventHandler::create(Box::new(move |_sender, args| {
        let Some(args) = args else {
            return Ok(());
        };
        let mut kind = COREWEBVIEW2_PROCESS_FAILED_KIND::default();
        if unsafe { args.ProcessFailedKind(&mut kind) }.is_err() {
            return Ok(());
        }
        let Some((reason_ru, reason_en)) = fatal_process_failed_reason(kind) else {
            return Ok(());
        };
        if triggered
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
        {
            // Defer WebView teardown/recreation out of the COM callback onto the tao event loop.
            let _ = proxy.send_event(WindowSignal::WebViewProcessFailed {
                reason_ru,
                reason_en,
            });
        }
        Ok(())
    }));

    let mut token: i64 = 0;
    if let Err(err) = unsafe { core.add_ProcessFailed(&handler, &mut token) } {
        tracing::warn!("Failed to attach WebView2 ProcessFailed handler: {err}");
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RecoveryDecision {
    Proceed { attempt_in_streak: u32 },
    Ignored,
    LimitReached,
}

#[derive(Debug, Default)]
struct WebViewRecoveryGuard {
    last_started: Option<Instant>,
    streak: u32,
    in_progress: bool,
}

impl WebViewRecoveryGuard {
    const MIN_INTERVAL: Duration = Duration::from_millis(1200);
    const STABILITY_WINDOW: Duration = Duration::from_secs(30);
    const MAX_CONSECUTIVE_CRASHES: u32 = 6;

    fn new() -> Self {
        Self::default()
    }

    fn is_in_progress(&self) -> bool {
        self.in_progress
    }

    fn try_begin(&mut self, now: Instant) -> RecoveryDecision {
        if self.in_progress {
            return RecoveryDecision::Ignored;
        }
        if let Some(last) = self.last_started {
            let elapsed = now.saturating_duration_since(last);
            if elapsed < Self::MIN_INTERVAL {
                return RecoveryDecision::Ignored;
            }
            if elapsed >= Self::STABILITY_WINDOW {
                self.streak = 0;
            }
        }
        if self.streak >= Self::MAX_CONSECUTIVE_CRASHES {
            return RecoveryDecision::LimitReached;
        }
        self.streak += 1;
        self.last_started = Some(now);
        self.in_progress = true;
        RecoveryDecision::Proceed {
            attempt_in_streak: self.streak,
        }
    }

    fn mark_succeeded(&mut self) {
        self.in_progress = false;
    }

    fn mark_failed_permanently(&mut self) {
        self.in_progress = false;
    }

    fn reset(&mut self) {
        self.last_started = None;
        self.streak = 0;
        self.in_progress = false;
    }
}

fn compute_taskbar_progress(torrents: &[TorrentView]) -> TaskbarProgressState {
    let mut dl_done: u64 = 0;
    let mut dl_total: u64 = 0;
    let mut has_downloading = false;
    let mut has_initializing = false;

    let mut paused_done: u64 = 0;
    let mut paused_total: u64 = 0;
    let mut has_paused = false;

    let mut has_error = false;

    for t in torrents {
        match t.state {
            TorrentDisplayState::Downloading if !t.finished => {
                has_downloading = true;
                dl_done = dl_done.saturating_add(t.downloaded_bytes.min(t.total_bytes));
                dl_total = dl_total.saturating_add(t.total_bytes);
            }
            TorrentDisplayState::Initializing if !t.finished => {
                has_initializing = true;
            }
            TorrentDisplayState::Paused if !t.finished => {
                has_paused = true;
                paused_done = paused_done.saturating_add(t.downloaded_bytes.min(t.total_bytes));
                paused_total = paused_total.saturating_add(t.total_bytes);
            }
            TorrentDisplayState::Error | TorrentDisplayState::Missing => {
                has_error = true;
            }
            _ => {}
        }
    }

    if has_downloading {
        if dl_total > 0 {
            TaskbarProgressState::Normal(dl_done, dl_total)
        } else {
            TaskbarProgressState::Indeterminate
        }
    } else if has_initializing {
        TaskbarProgressState::Indeterminate
    } else if has_paused {
        if paused_total > 0 {
            TaskbarProgressState::Paused(paused_done, paused_total)
        } else {
            TaskbarProgressState::Indeterminate
        }
    } else if has_error {
        TaskbarProgressState::Error(1, 1)
    } else {
        TaskbarProgressState::None
    }
}

fn theme_canvas_rgba(preset: ThemePreset) -> (u8, u8, u8, u8) {
    // Exact `--bg-canvas` RGB values from web/app.css so rapid window resize
    // never reveals white flashes behind WebView2.
    match preset {
        ThemePreset::Midnight => (0x1c, 0x1c, 0x1c, 255),
        ThemePreset::Carbon => (0x12, 0x12, 0x12, 255),
        ThemePreset::Nord => (0x20, 0x24, 0x2c, 255),
        ThemePreset::Light => (0xf8, 0xf9, 0xfa, 255),
    }
}

fn apply_window_theme(window: &Window, webview: Option<&wry::WebView>, preset: ThemePreset) {
    let is_dark = preset.is_dark();
    let t = if is_dark { Theme::Dark } else { Theme::Light };
    let canvas_rgba = theme_canvas_rgba(preset);
    window.set_theme(Some(t));
    window.set_background_color(Some(canvas_rgba));
    if let Some(wv) = webview {
        let _ = wv.set_background_color(canvas_rgba);
    }

    #[cfg(windows)]
    {
        // Exact `--bg-chrome` and `--text-primary` RGB values from web/app.css
        let (bg, text) = match preset {
            ThemePreset::Midnight => ((0x20, 0x20, 0x20), (0xec, 0xec, 0xec)),
            ThemePreset::Carbon => ((0x16, 0x16, 0x16), (0xf2, 0xf2, 0xf2)),
            ThemePreset::Nord => ((0x25, 0x2a, 0x33), (0xe6, 0xeb, 0xf2)),
            ThemePreset::Light => ((0xf1, 0xf3, 0xf5), (0x1a, 0x1a, 0x1a)),
        };
        system::apply_windows_titlebar_color(window.hwnd(), is_dark, bg, text);
    }
}

fn build_window_icon() -> Option<Icon> {
    const ICON_RGBA: &[u8] = include_bytes!("../assets/icon_64.rgba");
    Icon::from_rgba(ICON_RGBA.to_vec(), 64, 64).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_webview_recovery_guard_rate_limits_and_resets_after_stability() {
        let mut guard = WebViewRecoveryGuard::new();
        let t0 = Instant::now();

        assert_eq!(
            guard.try_begin(t0),
            RecoveryDecision::Proceed {
                attempt_in_streak: 1
            }
        );
        // Duplicate crash while rebuild is still in progress is ignored.
        assert_eq!(
            guard.try_begin(t0 + Duration::from_secs(5)),
            RecoveryDecision::Ignored
        );
        guard.mark_succeeded();

        // Too soon after previous recovery (< 1200ms) is ignored.
        assert_eq!(
            guard.try_begin(t0 + Duration::from_millis(500)),
            RecoveryDecision::Ignored
        );

        // Consecutive rapid crashes up to MAX_CONSECUTIVE_CRASHES.
        let mut t = t0;
        for expected in 2..=WebViewRecoveryGuard::MAX_CONSECUTIVE_CRASHES {
            t += Duration::from_secs(2);
            assert_eq!(
                guard.try_begin(t),
                RecoveryDecision::Proceed {
                    attempt_in_streak: expected
                }
            );
            guard.mark_succeeded();
        }

        // Next rapid crash hits the circuit breaker.
        t += Duration::from_secs(2);
        assert_eq!(guard.try_begin(t), RecoveryDecision::LimitReached);

        // After stability window (>= 30s), streak resets cleanly.
        let t_stable = t + WebViewRecoveryGuard::STABILITY_WINDOW;
        assert_eq!(
            guard.try_begin(t_stable),
            RecoveryDecision::Proceed {
                attempt_in_streak: 1
            }
        );
        guard.mark_succeeded();

        // Manual reset clears state immediately.
        guard.reset();
        assert!(!guard.is_in_progress());
        assert_eq!(
            guard.try_begin(t_stable),
            RecoveryDecision::Proceed {
                attempt_in_streak: 1
            }
        );
    }

    #[test]
    fn test_compute_taskbar_progress_priorities() {
        let mk = |state: TorrentDisplayState, dl: u64, tot: u64, fin: bool| TorrentView {
            id: 1,
            info_hash: String::new(),
            name: String::new(),
            state,
            error_message: None,
            total_bytes: tot,
            downloaded_bytes: dl,
            uploaded_bytes: 0,
            progress: 0.0,
            finished: fin,
            download_speed_bps: 0.0,
            upload_speed_bps: 0.0,
            eta_secs: None,
            ratio: 0.0,
            peers_live: 0,
            peers_seeders: 0,
            peers_connecting: 0,
            peers_seen: 0,
            total_pieces: 0,
            output_folder: String::new(),
            trackers: Vec::new(),
            files: Vec::new(),
            magnet_uri: String::new(),
            primary_media_file: None,
        };

        assert_eq!(compute_taskbar_progress(&[]), TaskbarProgressState::None);
        assert_eq!(
            compute_taskbar_progress(&[mk(TorrentDisplayState::Seeding, 100, 100, true)]),
            TaskbarProgressState::None
        );
        assert_eq!(
            compute_taskbar_progress(&[
                mk(TorrentDisplayState::Downloading, 30, 100, false),
                mk(TorrentDisplayState::Paused, 50, 200, false),
            ]),
            TaskbarProgressState::Normal(30, 100)
        );
        assert_eq!(
            compute_taskbar_progress(&[mk(TorrentDisplayState::Paused, 40, 100, false)]),
            TaskbarProgressState::Paused(40, 100)
        );
        assert_eq!(
            compute_taskbar_progress(&[mk(TorrentDisplayState::Missing, 100, 100, true)]),
            TaskbarProgressState::Error(1, 1)
        );
    }

    #[cfg(windows)]
    #[test]
    fn test_fatal_process_failed_reason_filters_benign_child_processes() {
        use webview2_com::Microsoft::Web::WebView2::Win32::{
            COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED,
            COREWEBVIEW2_PROCESS_FAILED_KIND_FRAME_RENDER_PROCESS_EXITED,
            COREWEBVIEW2_PROCESS_FAILED_KIND_GPU_PROCESS_EXITED,
            COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED,
            COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_UNRESPONSIVE,
            COREWEBVIEW2_PROCESS_FAILED_KIND_SANDBOX_HELPER_PROCESS_EXITED,
            COREWEBVIEW2_PROCESS_FAILED_KIND_UTILITY_PROCESS_EXITED,
        };

        assert!(
            fatal_process_failed_reason(COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED)
                .is_some()
        );
        assert!(
            fatal_process_failed_reason(COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED)
                .is_some()
        );
        assert!(
            fatal_process_failed_reason(
                COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_UNRESPONSIVE
            )
            .is_some()
        );
        assert!(
            fatal_process_failed_reason(
                COREWEBVIEW2_PROCESS_FAILED_KIND_FRAME_RENDER_PROCESS_EXITED
            )
            .is_some()
        );

        // WebView2 auto-restarts these child processes internally without blanking the page.
        assert!(
            fatal_process_failed_reason(COREWEBVIEW2_PROCESS_FAILED_KIND_GPU_PROCESS_EXITED)
                .is_none()
        );
        assert!(
            fatal_process_failed_reason(COREWEBVIEW2_PROCESS_FAILED_KIND_UTILITY_PROCESS_EXITED)
                .is_none()
        );
        assert!(
            fatal_process_failed_reason(
                COREWEBVIEW2_PROCESS_FAILED_KIND_SANDBOX_HELPER_PROCESS_EXITED
            )
            .is_none()
        );
    }
}
