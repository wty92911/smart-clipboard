use std::sync::{Arc, Mutex};

use arboard::Clipboard;
use tauri::Manager;

use crate::db::Database;
use crate::error::AppError;
use crate::models::ClipboardItem;

pub struct AppState {
    pub db: Arc<Mutex<Database>>,
}

fn lock_db<'a>(
    state: &'a tauri::State<'a, AppState>,
) -> Result<std::sync::MutexGuard<'a, Database>, AppError> {
    state
        .db
        .lock()
        .map_err(|e| AppError::General(format!("Lock error: {e}")))
}

#[tauri::command]
pub fn get_history(
    limit: u32,
    offset: u32,
    state: tauri::State<'_, AppState>,
) -> Result<Vec<ClipboardItem>, AppError> {
    let db = lock_db(&state)?;
    db.get_items(limit, offset)
}

#[tauri::command]
pub fn search_items(
    query: String,
    state: tauri::State<'_, AppState>,
) -> Result<Vec<ClipboardItem>, AppError> {
    let db = lock_db(&state)?;
    db.search_items(&query)
}

#[tauri::command]
pub fn paste_item(id: String, state: tauri::State<'_, AppState>) -> Result<(), AppError> {
    let db = lock_db(&state)?;

    let item = db
        .get_item_by_id(&id)?
        .ok_or_else(|| AppError::General("Item not found".to_string()))?;

    let mut clipboard =
        Clipboard::new().map_err(|e| AppError::Clipboard(format!("Clipboard error: {e}")))?;

    match &item.content_type {
        crate::models::ContentType::Text => {
            if let Some(text) = &item.content_text {
                clipboard
                    .set_text(text)
                    .map_err(|e| AppError::Clipboard(format!("Failed to set text: {e}")))?;
            }
        }
        crate::models::ContentType::Image => {
            log::warn!("Image paste-back not yet implemented for item {id}");
        }
    }

    Ok(())
}

#[tauri::command]
pub fn delete_item(id: String, state: tauri::State<'_, AppState>) -> Result<(), AppError> {
    let db = lock_db(&state)?;

    if let Some(image_path) = db.delete_item(&id)? {
        let path = std::path::Path::new(&image_path);
        if path.exists() {
            std::fs::remove_file(path)?;
        }
    }

    Ok(())
}

#[tauri::command]
pub fn toggle_pin(id: String, state: tauri::State<'_, AppState>) -> Result<bool, AppError> {
    let db = lock_db(&state)?;
    db.toggle_pin(&id)
}

#[tauri::command]
pub fn clear_history(state: tauri::State<'_, AppState>) -> Result<(), AppError> {
    let image_paths = {
        let db = lock_db(&state)?;
        db.clear_unpinned()?
    };

    for path in &image_paths {
        let file_path = std::path::Path::new(path);
        if file_path.exists() {
            if let Err(e) = std::fs::remove_file(file_path) {
                log::error!("Failed to delete image {path}: {e}");
            }
        }
    }

    Ok(())
}

#[tauri::command]
pub fn set_theme(theme: String, app: tauri::AppHandle) -> Result<(), AppError> {
    #[cfg(target_os = "macos")]
    {
        use window_vibrancy::{
            apply_vibrancy, clear_vibrancy, NSVisualEffectMaterial, NSVisualEffectState,
        };

        if let Some(window) = app.get_webview_window("main") {
            // Must clear the old vibrancy view first — apply_vibrancy always
            // creates a NEW subview, so without clearing we'd stack them.
            let _ = clear_vibrancy(&window);

            let material = if theme == "light" {
                NSVisualEffectMaterial::UnderWindowBackground
            } else {
                NSVisualEffectMaterial::HudWindow
            };
            apply_vibrancy(
                &window,
                material,
                Some(NSVisualEffectState::Active),
                Some(16.0),
            )
            .map_err(|e| AppError::General(format!("Failed to apply vibrancy: {e}")))?;
        }
    }
    Ok(())
}
