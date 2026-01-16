#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

use markview::commands::{files, search, watcher};

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            files::get_base_path,
            files::scan_directory,
            files::read_file,
            files::open_url,
            search::search_files,
            search::search_content,
            search::search_combined,
            watcher::start_watching,
            watcher::stop_watching,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
