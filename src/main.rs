// Youtube Music Desktop: a light YouTube Music shell on the system WebView2 (no Chrome).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Shortcut, ShortcutState};

const MAIN: &str = "main";
const URL: &str = "https://music.youtube.com/";

#[cfg(target_os = "macos")]
const SAFARI_UA: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.5 Safari/605.1.15";

// WebView2 flags: keep Tauri's defaults, turn off background services we don't need.
#[cfg(windows)]
const BROWSER_ARGS: &str = concat!(
    "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,",
    "Translate,MediaRouter,OptimizationHints,AutofillServerCommunication ",
    "--disable-background-networking ",
    "--disable-component-update ",
    "--disable-domain-reliability ",
    "--disable-sync ",
    "--no-pings ",
    "--renderer-process-limit=2"
);

#[derive(Clone, Copy)]
enum Player {
    PlayPause,
    Next,
    Prev,
}

fn player(app: &AppHandle, action: Player) {
    let sel = match action {
        Player::PlayPause => "#play-pause-button",
        Player::Next => ".next-button",
        Player::Prev => ".previous-button",
    };
    if let Some(w) = app.get_webview_window(MAIN) {
        let _ = w.eval(&format!(
            "(()=>{{const b=document.querySelector('ytmusic-player-bar {sel}');b&&b.click();}})()"
        ));
    }
}

/// True while the one-off memory trim after startup is running.
static TRIMMING: AtomicBool = AtomicBool::new(false);
/// The level last sent to WebView2, so repeated window events don't resend it.
static LOW: AtomicBool = AtomicBool::new(false);
/// Whether the window was minimized at the last window event.
static MINIMIZED: AtomicBool = AtomicBool::new(false);

fn show(w: &WebviewWindow) {
    set_low(w, TRIMMING.load(Ordering::SeqCst));
    #[cfg(windows)]
    let _ = w.set_skip_taskbar(false);
    let _ = w.show();
    let _ = w.unminimize();
    let _ = w.set_focus();
}

/// Send the window to the tray. On Windows it is minimized and taken off the
/// taskbar instead of hidden: a hidden window makes Task Manager list every
/// WebView2 process separately under "Background processes", while a minimized
/// one keeps them grouped under the app. Memory is freed the same way.
fn hide(w: &WebviewWindow) {
    #[cfg(windows)]
    {
        let _ = w.set_skip_taskbar(true);
        let _ = w.minimize();
    }
    #[cfg(not(windows))]
    let _ = w.hide();
    set_low(w, true);
}

/// Low memory mode while the window is hidden, minimized or being trimmed.
fn refresh(w: &WebviewWindow) {
    let minimized = w.is_minimized().unwrap_or(false);
    // WebView2 is not told about minimizing on its own, so the page still
    // counts as visible and keeps its memory. Report it as hidden; audio keeps playing.
    if MINIMIZED.swap(minimized, Ordering::SeqCst) != minimized {
        webview_visible(w, !minimized);
    }
    let away = !w.is_visible().unwrap_or(true) || minimized;
    set_low(w, away || TRIMMING.load(Ordering::SeqCst));
}

fn set_low(w: &WebviewWindow, low: bool) {
    if LOW.swap(low, Ordering::SeqCst) != low {
        mem_level(w, low);
    }
}

/// Startup leaves a lot of one-time data in RAM (scripts, caches, first render).
/// Once the page has settled, switch to low memory mode for a few seconds so
/// Windows moves that data out, then go back to normal.
fn trim_after_startup(app: AppHandle) {
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(30));
        let Some(w) = app.get_webview_window(MAIN) else { return };
        TRIMMING.store(true, Ordering::SeqCst);
        refresh(&w);
        std::thread::sleep(Duration::from_secs(5));
        TRIMMING.store(false, Ordering::SeqCst);
        refresh(&w);
    });
}

fn toggle(app: &AppHandle) {
    if let Some(w) = app.get_webview_window(MAIN) {
        if w.is_visible().unwrap_or(false) && !w.is_minimized().unwrap_or(false) {
            hide(&w);
        } else {
            show(&w);
        }
    }
}

/// Ask WebView2 to keep as little memory as possible (or go back to normal).
#[cfg(windows)]
fn mem_level(w: &WebviewWindow, low: bool) {
    let _ = w.with_webview(move |wv| unsafe {
        use webview2_com::Microsoft::Web::WebView2::Win32::*;
        use windows::core::Interface;
        if let Ok(core) = wv.controller().CoreWebView2() {
            if let Ok(c19) = core.cast::<ICoreWebView2_19>() {
                let level = if low {
                    COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
                } else {
                    COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL
                };
                let _ = c19.SetMemoryUsageTargetLevel(level);
            }
        }
    });
}

#[cfg(not(windows))]
fn mem_level(_w: &WebviewWindow, _low: bool) {}

/// Tell WebView2 whether its page is on screen (hidden pages render nothing).
#[cfg(windows)]
fn webview_visible(w: &WebviewWindow, visible: bool) {
    let _ = w.with_webview(move |wv| unsafe {
        let _ = wv.controller().SetIsVisible(visible);
    });
}

#[cfg(not(windows))]
fn webview_visible(_w: &WebviewWindow, _visible: bool) {}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(w) = app.get_webview_window(MAIN) {
                show(&w);
            }
        }))
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, sc, ev| {
                    if ev.state() != ShortcutState::Pressed {
                        return;
                    }
                    match sc.key {
                        Code::MediaPlayPause => player(app, Player::PlayPause),
                        Code::MediaTrackNext => player(app, Player::Next),
                        Code::MediaTrackPrevious => player(app, Player::Prev),
                        _ => {}
                    }
                })
                .build(),
        )
        .setup(|app| {
            let builder =
                WebviewWindowBuilder::new(app, MAIN, WebviewUrl::External(URL.parse().unwrap()))
                    .title("Youtube Music Desktop")
                    .inner_size(1200.0, 800.0)
                    .min_inner_size(420.0, 320.0);
            #[cfg(windows)]
            let builder = builder.additional_browser_args(BROWSER_ARGS);
            // Google refuses sign-in in WebViews it does not recognise as a real
            // browser; on macOS present the WKWebView as Safari.
            #[cfg(target_os = "macos")]
            let builder = builder.user_agent(SAFARI_UA);
            builder.build()?;

            // Media keys (ignored if another app already holds them). On macOS
            // WKWebView already reports playback to Now Playing and the media keys.
            #[cfg(not(target_os = "macos"))]
            {
                let gs = app.global_shortcut();
                for code in [Code::MediaPlayPause, Code::MediaTrackNext, Code::MediaTrackPrevious] {
                    let _ = gs.register(Shortcut::new(None, code));
                }
            }

            let toggle_i = MenuItem::with_id(app, "toggle", "Показати / сховати", true, None::<&str>)?;
            let play_i = MenuItem::with_id(app, "play", "Пауза / відтворення", true, None::<&str>)?;
            let next_i = MenuItem::with_id(app, "next", "Наступний трек", true, None::<&str>)?;
            let prev_i = MenuItem::with_id(app, "prev", "Попередній трек", true, None::<&str>)?;
            let sep = PredefinedMenuItem::separator(app)?;
            let quit_i = MenuItem::with_id(app, "quit", "Вийти", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&toggle_i, &play_i, &next_i, &prev_i, &sep, &quit_i])?;

            TrayIconBuilder::with_id("tray")
                .icon(app.default_window_icon().unwrap().clone())
                .tooltip("Youtube Music Desktop")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, e| match e.id.as_ref() {
                    "toggle" => toggle(app),
                    "play" => player(app, Player::PlayPause),
                    "next" => player(app, Player::Next),
                    "prev" => player(app, Player::Prev),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, e| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = e
                    {
                        toggle(tray.app_handle());
                    }
                })
                .build(app)?;

            trim_after_startup(app.handle().clone());
            Ok(())
        })
        // Close button hides to tray; music keeps playing.
        // Minimizing or restoring the window switches the memory mode.
        .on_window_event(|w, e| {
            let Some(wv) = w.app_handle().get_webview_window(w.label()) else { return };
            match e {
                WindowEvent::CloseRequested { api, .. } => {
                    api.prevent_close();
                    hide(&wv);
                }
                WindowEvent::Resized(_) | WindowEvent::Focused(_) => refresh(&wv),
                _ => {}
            }
        })
        .build(tauri::generate_context!())
        .expect("failed to start Youtube Music Desktop")
        .run(|_app, _event| {
            // macOS: clicking the Dock icon brings the hidden window back.
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Reopen { .. } = _event {
                if let Some(w) = _app.get_webview_window(MAIN) {
                    show(&w);
                }
            }
        });
}
