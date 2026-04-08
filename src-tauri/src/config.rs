use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AppConfig {
    pub proxy_type: String,        // none, http, socks5, system
    pub proxy_url: String,
    pub proxy_username: Option<String>,
    pub proxy_password: Option<String>,
    pub save_path: String,
    pub video_quality: String,     // original, 720p, 480p
    pub max_downloads: u32,
    pub max_recordings: u32,
    pub auto_stop_idle: u32,       // 分钟，0 表示不停止
}

impl Default for AppConfig {
    fn default() -> Self {
        let save_path = dirs::video_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("TikTokDownloads")
            .to_string_lossy()
            .to_string();

        Self {
            proxy_type: "none".to_string(),
            proxy_url: String::new(),
            proxy_username: None,
            proxy_password: None,
            save_path,
            video_quality: "original".to_string(),
            max_downloads: 5,
            max_recordings: 5,
            auto_stop_idle: 30,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct MonitorUser {
    pub id: String,
    pub user_id: String,
    pub username: String,
    pub avatar: Option<String>,
    pub record_duration: u32,  // 0 表示不限
    pub add_time: u64,
}

fn get_config_dir() -> Result<PathBuf, String> {
    let dir = dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("tiktok-downloader");
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create config directory: {}", e))?;
    Ok(dir)
}

#[tauri::command]
pub fn get_config() -> Result<AppConfig, String> {
    let path = get_config_dir()?.join("config.json");

    if path.exists() {
        let content = fs::read_to_string(&path).map_err(|e| e.to_string())?;
        let config: AppConfig = serde_json::from_str(&content).map_err(|e| e.to_string())?;
        Ok(config)
    } else {
        Ok(AppConfig::default())
    }
}

#[tauri::command]
pub fn save_config(config: AppConfig) -> Result<(), String> {
    let path = get_config_dir()?.join("config.json");
    let json = serde_json::to_string_pretty(&config).map_err(|e| e.to_string())?;
    fs::write(path, json).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn get_monitor_list() -> Result<Vec<MonitorUser>, String> {
    let path = get_config_dir()?.join("monitor_list.json");

    if path.exists() {
        let content = fs::read_to_string(&path).map_err(|e| e.to_string())?;
        let list: Vec<MonitorUser> = serde_json::from_str(&content).map_err(|e| e.to_string())?;
        Ok(list)
    } else {
        Ok(Vec::new())
    }
}

#[tauri::command]
pub fn save_monitor_list(list: Vec<MonitorUser>) -> Result<(), String> {
    let path = get_config_dir()?.join("monitor_list.json");
    let json = serde_json::to_string_pretty(&list).map_err(|e| e.to_string())?;
    fs::write(path, json).map_err(|e| e.to_string())?;
    Ok(())
}