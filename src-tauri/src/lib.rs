use tauri::Manager;

mod auth;
mod config;
mod download;
mod tiktok;
mod recorder;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            auth::get_machine_code,
            auth::activate,
            auth::check_activation,
            config::get_config,
            config::save_config,
            config::get_monitor_list,
            config::save_monitor_list,
            tiktok::parse_video,
            tiktok::get_user_info,
            tiktok::check_live_status,
            download::download_video,
            download::batch_download,
            recorder::start_recording,
            recorder::stop_recording,
            recorder::get_recording_status
        ])
        .setup(|app| {
            log::info!("Application setup complete");
            if let Some(window) = app.get_webview_window("main") {
                window.set_title("TikTok Downloader Pro").ok();
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}