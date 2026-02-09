use std::sync::{Arc, Mutex};

use tauri::Manager;

mod commands;
mod db;
mod error;
mod janitor;
mod models;
mod monitor;

use commands::AppState;
use db::Database;
use monitor::ClipboardMonitor;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_fs::init())
        .setup(|app| {
            let app_data_dir = app
                .handle()
                .path()
                .app_data_dir()
                .expect("Failed to resolve app data directory");

            let images_dir = app_data_dir.join("ghost-clip").join("images");
            std::fs::create_dir_all(&images_dir).expect("Failed to create images directory");

            let db = Database::new(&app_data_dir).expect("Failed to initialize database");
            let db = Arc::new(Mutex::new(db));

            // Start clipboard monitor
            let monitor = ClipboardMonitor::new(Arc::clone(&db), images_dir.clone())
                .expect("Failed to create clipboard monitor");
            monitor.start(app.handle().clone());

            // Start janitor for auto-pruning
            janitor::start_janitor(Arc::clone(&db), images_dir.clone());

            // Register global shortcut
            use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
            let handle = app.handle().clone();
            app.global_shortcut().on_shortcut(
                "CommandOrControl+Shift+V",
                move |_app, _shortcut, event| {
                    // Only toggle on key press, not release
                    if event.state == ShortcutState::Pressed {
                        if let Some(window) = handle.get_webview_window("main") {
                            if window.is_visible().unwrap_or(false) {
                                let _ = window.hide();
                            } else {
                                let _ = window.show();
                                let _ = window.set_focus();
                            }
                        }
                    }
                },
            )?;

            // Show window on startup during development
            if let Some(window) = app.get_webview_window("main") {
                // Detect system dark mode and apply matching vibrancy material
                // BEFORE showing the window, so there's no flash of wrong theme.
                #[cfg(target_os = "macos")]
                {
                    use window_vibrancy::{
                        apply_vibrancy, NSVisualEffectMaterial, NSVisualEffectState,
                    };

                    let is_dark = std::process::Command::new("defaults")
                        .args(["read", "-g", "AppleInterfaceStyle"])
                        .output()
                        .map(|o| String::from_utf8_lossy(&o.stdout).contains("Dark"))
                        .unwrap_or(false);

                    let material = if is_dark {
                        NSVisualEffectMaterial::HudWindow
                    } else {
                        NSVisualEffectMaterial::UnderWindowBackground
                    };

                    apply_vibrancy(
                        &window,
                        material,
                        Some(NSVisualEffectState::Active),
                        Some(16.0),
                    )
                    .expect("Failed to apply vibrancy");
                }

                #[cfg(target_os = "windows")]
                {
                    use window_vibrancy::apply_acrylic;
                    apply_acrylic(&window, Some((0, 0, 0, 128)))
                        .expect("Failed to apply acrylic");
                }

                let _ = window.show();
                let _ = window.set_focus();
            }

            // Manage app state
            app.manage(AppState { db });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_history,
            commands::search_items,
            commands::paste_item,
            commands::delete_item,
            commands::toggle_pin,
            commands::clear_history,
            commands::set_theme,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
