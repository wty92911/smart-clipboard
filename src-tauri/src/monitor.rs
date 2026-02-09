use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use arboard::Clipboard;
use sha2::{Digest, Sha256};
use tauri::Emitter;

use crate::db::Database;
use crate::models::{ClipboardItem, ContentType};

pub struct ClipboardMonitor {
    clipboard: Clipboard,
    last_hash: Option<String>,
    db: Arc<Mutex<Database>>,
    images_dir: PathBuf,
}

impl ClipboardMonitor {
    pub fn new(db: Arc<Mutex<Database>>, images_dir: PathBuf) -> Result<Self, String> {
        let clipboard =
            Clipboard::new().map_err(|e| format!("Failed to initialize clipboard: {e}"))?;

        Ok(Self {
            clipboard,
            last_hash: None,
            db,
            images_dir,
        })
    }

    pub fn start(mut self, app_handle: tauri::AppHandle) {
        std::thread::spawn(move || loop {
            self.poll(&app_handle);
            std::thread::sleep(std::time::Duration::from_millis(500));
        });
    }

    fn compute_hash(data: &[u8]) -> String {
        let mut hasher = Sha256::new();
        hasher.update(data);
        format!("{:x}", hasher.finalize())
    }

    fn is_sensitive(text: &str) -> bool {
        if text.starts_with("op://") {
            return true;
        }
        text.contains("\"password\"") || text.contains("\"secret\"") || text.contains("\"token\"")
    }

    fn poll(&mut self, app_handle: &tauri::AppHandle) {
        if let Ok(text) = self.clipboard.get_text() {
            if text.trim().is_empty() {
                return;
            }

            let hash = Self::compute_hash(text.as_bytes());
            if self.last_hash.as_deref() == Some(&hash) {
                return;
            }
            self.last_hash = Some(hash.clone());

            if Self::is_sensitive(&text) {
                return;
            }

            let db = self.db.lock().unwrap();
            if db.get_item_by_hash(&hash).unwrap_or(None).is_some() {
                return;
            }

            let item = ClipboardItem {
                id: uuid::Uuid::new_v4().to_string(),
                content_type: ContentType::Text,
                content_text: Some(text),
                content_hash: hash,
                image_path: None,
                is_pinned: false,
                created_at: chrono::Utc::now().to_rfc3339(),
            };

            if let Err(e) = db.insert_item(&item) {
                log::error!("Failed to insert clipboard item: {e}");
                return;
            }

            drop(db);

            if let Err(e) = app_handle.emit("clipboard-changed", ()) {
                log::error!("Failed to emit clipboard-changed event: {e}");
            }

            return;
        }

        if let Ok(image) = self.clipboard.get_image() {
            let image_bytes = image.bytes.as_ref();
            let hash = Self::compute_hash(image_bytes);

            if self.last_hash.as_deref() == Some(&hash) {
                return;
            }
            self.last_hash = Some(hash.clone());

            let db = self.db.lock().unwrap();
            if db.get_item_by_hash(&hash).unwrap_or(None).is_some() {
                return;
            }

            let file_name = format!("{}.png", uuid::Uuid::new_v4());
            let file_path = self.images_dir.join(&file_name);

            if let Err(e) = Self::save_image_rgba(&image, &file_path) {
                log::error!("Failed to save clipboard image: {e}");
                return;
            }

            let item = ClipboardItem {
                id: uuid::Uuid::new_v4().to_string(),
                content_type: ContentType::Image,
                content_text: None,
                content_hash: hash,
                image_path: Some(file_path.to_string_lossy().to_string()),
                is_pinned: false,
                created_at: chrono::Utc::now().to_rfc3339(),
            };

            if let Err(e) = db.insert_item(&item) {
                log::error!("Failed to insert clipboard image item: {e}");
                return;
            }

            drop(db);

            if let Err(e) = app_handle.emit("clipboard-changed", ()) {
                log::error!("Failed to emit clipboard-changed event: {e}");
            }
        }
    }

    fn save_image_rgba(image: &arboard::ImageData, path: &std::path::Path) -> Result<(), String> {
        use std::io::BufWriter;

        let file = std::fs::File::create(path).map_err(|e| e.to_string())?;
        let writer = BufWriter::new(file);

        let mut encoder = png::Encoder::new(writer, image.width as u32, image.height as u32);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);

        let mut png_writer = encoder.write_header().map_err(|e| e.to_string())?;
        png_writer
            .write_image_data(&image.bytes)
            .map_err(|e| e.to_string())?;

        Ok(())
    }
}
