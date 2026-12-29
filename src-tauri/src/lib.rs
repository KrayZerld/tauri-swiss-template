pub mod commands;
pub mod domain;
pub mod shell;

use std::sync::Arc;
#[cfg(desktop)]
use std::sync::Mutex;

use tauri::Manager;
#[cfg(desktop)]
use tauri::RunEvent;
use tracing_subscriber::EnvFilter;

use crate::commands::AppState;
#[cfg(desktop)]
use crate::shell::config::sanitize_ui_scale;
use crate::shell::config::ConfigStore;
#[cfg(desktop)]
use crate::shell::tray::{
    attach_headless_close_handler, ensure_main_window, main_window_min_size,
    persist_window_geometry, setup_tray, TaskbarThemeWatcher, TrayLifecycle, TraySpec,
    MAIN_WINDOW_LABEL,
};
#[cfg(desktop)]
use crate::shell::window_geometry::restore_window_geometry;

#[cfg(desktop)]
fn has_silent_flag_os<I, S>(args: I) -> bool
where
    I: IntoIterator<Item = S>,
    S: AsRef<std::ffi::OsStr>,
{
    args.into_iter().any(|arg| arg.as_ref() == "--silent")
}

#[cfg(desktop)]
const TRAY_SPEC: TraySpec = TraySpec {
    tray_id: "demo00-tray",
    tooltip: "Demo00 — 后台运行中",
    open_label: "打开主窗口",
    quit_label: "彻底退出",
    theme_thread_name: "demo00-tray-theme-watch",
};

#[cfg(desktop)]
struct TrayWatcherState(Mutex<Option<TaskbarThemeWatcher>>);

fn startup_failed(err: impl std::fmt::Display) -> ! {
    tracing::error!(%err, "应用启动失败");
    #[cfg(target_os = "windows")]
    {
        #[link(name = "user32")]
        extern "system" {
            fn MessageBoxW(
                owner: *mut std::ffi::c_void,
                text: *const u16,
                title: *const u16,
                flags: u32,
            ) -> i32;
        }
        let title: Vec<_> = "Demo00 启动失败\0".encode_utf16().collect();
        let message: Vec<_> = format!("{err}\0").encode_utf16().collect();
        // SAFETY: both UTF-16 buffers are NUL-terminated and live until the dialog closes.
        unsafe {
            MessageBoxW(std::ptr::null_mut(), message.as_ptr(), title.as_ptr(), 0x10);
        }
    }
    std::process::exit(1)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let _ = tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .try_init();

    #[cfg(desktop)]
    let lifecycle = Arc::new(TrayLifecycle::new());
    #[cfg(desktop)]
    let lifecycle_for_run = lifecycle.clone();
    #[cfg(desktop)]
    let lifecycle_for_setup = lifecycle.clone();
    #[cfg(desktop)]
    let lifecycle_for_single_instance = lifecycle.clone();

    #[cfg(desktop)]
    let silent_launch = has_silent_flag_os(std::env::args_os());

    #[cfg(desktop)]
    let builder = tauri::Builder::default().plugin(tauri_plugin_single_instance::init(
        move |app, args, _cwd| {
            // Do not steal focus or pop up the window when a secondary launch carries `--silent`.
            if has_silent_flag_os(args) {
                return;
            }
            let app_for_main = app.clone();
            let lifecycle = lifecycle_for_single_instance.clone();
            let _ = app.run_on_main_thread(move || {
                if let Some(state) = app_for_main.try_state::<AppState>() {
                    ensure_main_window(&app_for_main, lifecycle, state.config.clone(), None);
                }
            });
        },
    ));

    #[cfg(not(desktop))]
    let builder = tauri::Builder::default();

    let app = builder
        .setup(move |app| {
            let app_data_dir = app.path().app_data_dir().unwrap_or_else(|err| {
                let fallback = std::env::temp_dir().join("demo00");
                tracing::warn!(
                    %err,
                    fallback = %fallback.display(),
                    "app_data_dir unavailable; using temp dir"
                );
                fallback
            });
            let config = Arc::new(ConfigStore::load_from_dir(app_data_dir));

            app.manage(AppState {
                config: config.clone(),
            });

            #[cfg(desktop)]
            {
                if let Err(err) = lifecycle_for_setup.start_writer(config.clone()) {
                    startup_failed(err);
                }
                let (min_width, min_height) = main_window_min_size(app.handle());
                if let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) {
                    let initial_cfg = config.get();
                    if let Some(geom) = initial_cfg.window_geometry {
                        restore_window_geometry(&window, &geom, min_width, min_height);
                    }
                    let zoom = sanitize_ui_scale(initial_cfg.ui_scale);
                    if (zoom - 1.0).abs() > f64::EPSILON {
                        if let Err(err) = window.set_zoom(zoom) {
                            tracing::warn!(%err, zoom, "failed to restore UI scale");
                        }
                    }
                    attach_headless_close_handler(
                        &window,
                        lifecycle_for_setup.clone(),
                        config.clone(),
                        min_width,
                        min_height,
                    );
                    if !silent_launch {
                        let _ = window.show();
                        let _ = window.set_focus();
                    }
                }

                let watcher = setup_tray(
                    app.handle(),
                    TRAY_SPEC.clone(),
                    lifecycle_for_setup.clone(),
                    config,
                    None,
                )
                .unwrap_or_else(|err| {
                    lifecycle_for_setup.finish_writes();
                    startup_failed(err)
                });
                app.manage(TrayWatcherState(Mutex::new(Some(watcher))));
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_app_config,
            commands::set_theme,
            commands::set_ui_scale,
            commands::get_runtime_summary,
            commands::ping_demo,
        ])
        .build(tauri::generate_context!())
        .unwrap_or_else(|err| startup_failed(err));
    app.run(move |_app_handle, _event| {
        #[cfg(desktop)]
        match _event {
            #[cfg(target_os = "macos")]
            RunEvent::Reopen {
                has_visible_windows: false,
                ..
            } => {
                if let Some(state) = _app_handle.try_state::<AppState>() {
                    ensure_main_window(
                        _app_handle,
                        lifecycle_for_run.clone(),
                        state.config.clone(),
                        None,
                    );
                }
            }
            RunEvent::ExitRequested { code, api, .. } => {
                if lifecycle_for_run.should_prevent_exit(code) {
                    api.prevent_exit();
                } else {
                    lifecycle_for_run.mark_quitting();
                    if let (Some(state), Some(win)) = (
                        _app_handle.try_state::<AppState>(),
                        _app_handle.get_webview_window(MAIN_WINDOW_LABEL),
                    ) {
                        let (min_width, min_height) = main_window_min_size(_app_handle);
                        persist_window_geometry(
                            &win,
                            &state.config,
                            &lifecycle_for_run,
                            min_width,
                            min_height,
                        );
                    }
                }
            }
            RunEvent::Exit => {
                lifecycle_for_run.finish_writes();
                if let Some(state) = _app_handle.try_state::<TrayWatcherState>() {
                    let watcher = state
                        .0
                        .lock()
                        .unwrap_or_else(|poisoned| poisoned.into_inner())
                        .take();
                    if let Some(mut watcher) = watcher {
                        watcher.stop();
                    }
                }
            }
            _ => {}
        }
    });
}
