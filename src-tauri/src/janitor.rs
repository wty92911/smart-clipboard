use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use crate::db::Database;

pub fn start_janitor(db: Arc<Mutex<Database>>, images_dir: PathBuf) {
    std::thread::spawn(move || {
        prune_and_cleanup(&db, &images_dir);

        loop {
            std::thread::sleep(std::time::Duration::from_secs(3600));
            prune_and_cleanup(&db, &images_dir);
        }
    });
}

fn prune_and_cleanup(db: &Arc<Mutex<Database>>, _images_dir: &Path) {
    let image_paths = {
        let db = db.lock().unwrap();
        match db.prune_old_items(72) {
            Ok(paths) => paths,
            Err(e) => {
                log::error!("Janitor: failed to prune old items: {e}");
                return;
            }
        }
    };

    delete_image_files(&image_paths);
    log::info!("Janitor: pruned {} old items", image_paths.len());
}

fn delete_image_files(paths: &[String]) {
    for path in paths {
        let file_path = Path::new(path);
        if file_path.exists() {
            if let Err(e) = std::fs::remove_file(file_path) {
                log::error!("Janitor: failed to delete image {path}: {e}");
            }
        }
    }
}
