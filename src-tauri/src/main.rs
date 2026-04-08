#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    env_logger::init();
    log::info!("Starting TikTok Downloader Pro v1.0.0");
    tiktok_downloader_lib::run()
}