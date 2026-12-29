pub mod atomic_json;
#[cfg(feature = "autostart")]
pub mod autostart;
pub mod config;
pub mod dpapi;
pub mod error;
pub mod file_log;
pub mod open_files;
#[cfg(desktop)]
pub mod taskbar_theme;
#[cfg(desktop)]
pub mod tray;
#[cfg(feature = "update-check")]
pub mod update_check;
pub mod window_geometry;
