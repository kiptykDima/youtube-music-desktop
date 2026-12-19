// Youtube Music Desktop: a light YouTube Music shell on the system WebView2 (no Chrome).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent,
};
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

fn show(w: &WebviewWindow) {
    mem_level(w, false);
    let _ = w.show();
    let _ = w.unminimize();
    let _ = w.set_focus();
}

fn hide(w: &WebviewWindow) {
    let _ = w.hide();
    mem_level(w, true);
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

/// When hidden in the tray, ask WebView2 to keep as little memory as possible.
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
            Ok(())
        })
        // Close button hides to tray; music keeps playing.
        .on_window_event(|w, e| {
            if let WindowEvent::CloseRequested { api, .. } = e {
                api.prevent_close();
                if let Some(wv) = w.app_handle().get_webview_window(w.label()) {
                    hide(&wv);
                }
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
