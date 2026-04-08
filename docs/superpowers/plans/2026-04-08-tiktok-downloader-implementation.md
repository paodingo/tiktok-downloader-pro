# TikTok Downloader Pro Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 构建一个支持 TikTok 直播录制和视频下载的 Windows 桌面应用

**Architecture:** Tauri 2.x + Node.js 后端，前端使用原生 HTML/CSS/JS。核心模块包括 TikTok 解析器、直播录制器、下载管理器、授权系统和配置存储。

**Tech Stack:** Tauri 2.x, Node.js, HTML/CSS/JS, Windows WebView2

---

## 项目结构

```
tiktok-downloader/
├── src/                      # 前端源代码
│   ├── index.html           # 主页面
│   ├── styles.css          # 样式
│   ├── app.js              # 前端逻辑
│   └── components/         # UI 组件
├── src-tauri/               # Tauri 后端
│   ├── src/
│   │   ├── main.rs         # 入口
│   │   ├── tiktok.rs       # TikTok 解析模块
│   │   ├── recorder.rs     # 直播录制模块
│   │   ├── download.rs    # 下载模块
│   │   ├── auth.rs         # 授权模块
│   │   └── config.rs       # 配置模块
│   ├── Cargo.toml
│   └── tauri.conf.json
├── docs/
│   └── specs/              # 设计文档
└── SPEC.md                  # 项目规范
```

---

## Task 1: 项目初始化

**Files:**
- Create: `d:\code\tiktokDownloads\SPEC.md`
- Create: `d:\code\tiktokDownloads\src-tauri\Cargo.toml`
- Create: `d:\code\tiktokDownloads\src-tauri\tauri.conf.json`
- Create: `d:\code\tiktokDownloads\src-tauri\src\main.rs`
- Create: `d:\code\tiktokDownloads\src\index.html`
- Create: `d:\code\tiktokDownloads\src\styles.css`
- Create: `d:\code\tiktokDownloads\src\app.js`

- [ ] **Step 1: 创建 SPEC.md 项目规范文档**

```markdown
# TikTok Downloader Pro Specification

## 1. 项目概述
- 项目名称: TikTok Downloader Pro
- 类型: Windows 桌面应用
- 核心功能: TikTok 直播录制 + 视频下载
- 目标用户: 普通用户（咸鱼销售）

## 2. 技术栈
- 前端: HTML/CSS/JS
- 框架: Tauri 2.x
- 后端: Rust + Node.js 集成

## 3. 功能列表
### 3.1 直播录制
- 添加用户到监控列表
- 批量检查直播状态
- 开始/停止录制
- 设置录制时长
- 同时最多5个录制

### 3.2 视频下载
- 链接解析视频
- 批量下载
- 选择保存路径
- 选择分辨率

### 3.3 设置
- 代理配置
- 下载参数配置

### 3.4 授权
- 机器码绑定
- 激活码验证

## 4. 验收标准
- [ ] 应用能正常启动
- [ ] 界面能正常显示
- [ ] 至少能解析一个 TikTok 视频
- [ ] 激活功能正常工作
```

- [ ] **Step 2: 创建 Cargo.toml (Rust 依赖配置)**

```toml
[package]
name = "tiktok-downloader"
version = "1.0.0"
description = "TikTok Live Recorder & Video Downloader"
authors = ["开发者"]
edition = "2021"

[lib]
name = "tiktok_downloader_lib"
crate-type = ["staticlib", "cdylib", "rlib"]

[build-dependencies]
tauri-build = { version = "2", features = [] }

[dependencies]
tauri = { version = "2", features = ["devtools"] }
tauri-plugin-shell = "2"
tauri-plugin-fs = "2"
tauri-plugin-dialog = "2"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
tokio = { version = "1", features = ["full"] }
reqwest = { version = "0.12", features = ["json"] }
rusqlite = { version = "0.32", features = ["bundled"] }
uuid = { version = "1", features = ["v4"] }
sha2 = "0.10"
hex = "0.4"
machine-uid = "0.5"
log = "0.4"
env_logger = "0.11"

[target.'cfg(windows)'.dependencies]
windows = { version = "0.58", features = ["Win32_Foundation"] }

[profile.release]
strip = true
lto = true
codegen-units = 1
panic = "abort"
```

- [ ] **Step 3: 创建 tauri.conf.json**

```json
{
  "$schema": "https://schema.tauri.app/config/2",
  "productName": "TikTok Downloader Pro",
  "identifier": "com.tiktok.downloader",
  "version": "1.0.0",
  "build": {
    "beforeDevCommand": "",
    "devUrl": "http://localhost:1420",
    "beforeBuildCommand": "",
    "frontendDist": "../src"
  },
  "app": {
    "windows": [
      {
        "title": "TikTok Downloader Pro",
        "width": 1200,
        "height": 800,
        "resizable": true,
        "fullscreen": false,
        "minWidth": 900,
        "minHeight": 600
      }
    ],
    "security": {
      "csp": null
    }
  },
  "bundle": {
    "active": true,
    "targets": ["msi", "nsis"],
    "icon": [
      "icons/32x32.png",
      "icons/128x128.png",
      "icons/128x128@2x.png",
      "icons/icon.icns",
      "icons/icon.ico"
    ],
    "windows": {
      "nsis": {
        "installMode": "currentUser"
      }
    }
  }
}
```

- [ ] **Step 4: 创建 build.rs**

```rust
fn main() {
    tauri_build::build()
}
```

- [ ] **Step 5: 创建 main.rs (Tauri 入口)**

```rust
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod tiktok;
mod recorder;
mod download;
mod auth;
mod config;

use tauri::Manager;
use log::{info, error};

fn main() {
    env_logger::init();
    info!("Starting TikTok Downloader Pro v1.0.0");

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            auth::get_machine_code,
            auth::activate,
            auth::check_activation,
            tiktok::parse_video,
            tiktok::get_user_info,
            tiktok::check_live_status,
            download::download_video,
            download::batch_download,
            recorder::start_recording,
            recorder::stop_recording,
            recorder::get_recording_status,
            config::get_config,
            config::save_config,
            config::get_monitor_list,
            config::save_monitor_list,
        ])
        .setup(|app| {
            info!("Application setup complete");
            let window = app.get_webview_window("main").unwrap();
            window.set_title("TikTok Downloader Pro").ok();
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

- [ ] **Step 6: 复制前端文件**

从 mockup.html 复制内容到 index.html，并分离出 styles.css 和 app.js

- [ ] **Step 7: 提交代码**

```bash
git init
git add .
git commit -m "feat: initial project setup with Tauri"
```

---

## Task 2: 授权模块

**Files:**
- Create: `d:\code\tiktokDownloads\src-tauri\src\auth.rs`

- [ ] **Step 1: 创建 auth.rs 授权模块**

```rust
use serde::{Deserialize, Serialize};
use sha2::{Sha256, Digest};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize)]
pub struct ActivationInfo {
    pub activated: bool,
    pub machine_code: String,
    pub expire_date: Option<String>,
}

fn get_config_dir() -> PathBuf {
    let dir = dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("tiktok-downloader");
    fs::create_dir_all(&dir).ok();
    dir
}

fn get_machine_id() -> String {
    // 使用系统信息生成机器码
    let mut hasher = Sha256::new();
    
    // 获取计算机名
    let computer_name = std::env::var("COMPUTERNAME").unwrap_or_else(|_| "unknown".to_string());
    hasher.update(computer_name.as_bytes());
    
    // 获取用户名
    let username = std::env::var("USERNAME").unwrap_or_else(|_| "unknown".to_string());
    hasher.update(username.as_bytes());
    
    // 尝试获取BIOS序列号
    #[cfg(windows)]
    {
        use std::process::Command;
        let output = Command::new("wmic")
            .args(["bios", "get", "serialnumber"])
            .output();
        if let Ok(out) = output {
            let serial = String::from_utf8_lossy(&out.stdout);
            hasher.update(serial.as_bytes());
        }
    }
    
    let result = hasher.finalize();
    let code = hex::encode(result);
    // 格式化为 XXXX-XXXX-XXXX-XXXX
    code.chars().take(16).collect::<Vec<_>>()
        .chunks(4)
        .map(|c| c.iter().collect::<String>())
        .collect::<Vec<_>>()
        .join("-")
}

#[tauri::command]
pub fn get_machine_code() -> Result<String, String> {
    Ok(get_machine_id())
}

#[tauri::command]
pub fn activate(activation_code: String) -> Result<bool, String> {
    let machine_code = get_machine_id();
    
    // 简单的激活码验证：machine_code 的 MD5 前8位 + 固定前缀
    let mut hasher = Sha256::new();
    hasher.update(machine_code.as_bytes());
    hasher.update(b"TIKTOK_PRO_2024");
    let hash = hex::encode(hasher.finalize());
    let expected_code = format!("TP-{}", &hash[..8].to_uppercase());
    
    if activation_code.to_uppercase() == expected_code {
        let info = ActivationInfo {
            activated: true,
            machine_code,
            expire_date: Some("2025-12-31".to_string()),
        };
        
        let path = get_config_dir().join("activation.json");
        let json = serde_json::to_string_pretty(&info).map_err(|e| e.to_string())?;
        fs::write(path, json).map_err(|e| e.to_string())?;
        
        Ok(true)
    } else {
        Ok(false)
    }
}

#[tauri::command]
pub fn check_activation() -> Result<ActivationInfo, String> {
    let path = get_config_dir().join("activation.json");
    
    if path.exists() {
        let content = fs::read_to_string(path).map_err(|e| e.to_string())?;
        let info: ActivationInfo = serde_json::from_str(&content).map_err(|e| e.to_string())?;
        Ok(info)
    } else {
        Ok(ActivationInfo {
            activated: false,
            machine_code: get_machine_id(),
            expire_date: None,
        })
    }
}
```

- [ ] **Step 2: 添加 dirs 依赖到 Cargo.toml**

在 [dependencies] 中添加：
```toml
dirs = "5"
```

- [ ] **Step 3: 测试编译**

```bash
cd src-tauri
cargo build
```

- [ ] **Step 4: 提交代码**

```bash
git add src-tauri/src/auth.rs
git commit -m "feat: add auth module with machine code and activation"
```

---

## Task 3: 配置模块

**Files:**
- Create: `d:\code\tiktokDownloads\src-tauri\src\config.rs`

- [ ] **Step 1: 创建 config.rs 配置模块**

```rust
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

fn get_config_dir() -> PathBuf {
    let dir = dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("tiktok-downloader");
    fs::create_dir_all(&dir).ok();
    dir
}

#[tauri::command]
pub fn get_config() -> Result<AppConfig, String> {
    let path = get_config_dir().join("config.json");
    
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
    let path = get_config_dir().join("config.json");
    let json = serde_json::to_string_pretty(&config).map_err(|e| e.to_string())?;
    fs::write(path, json).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn get_monitor_list() -> Result<Vec<MonitorUser>, String> {
    let path = get_config_dir().join("monitor_list.json");
    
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
    let path = get_config_dir().join("monitor_list.json");
    let json = serde_json::to_string_pretty(&list).map_err(|e| e.to_string())?;
    fs::write(path, json).map_err(|e| e.to_string())?;
    Ok(())
}
```

- [ ] **Step 2: 提交代码**

```bash
git add src-tauri/src/config.rs
git commit -m "feat: add config module for settings and monitor list"
```

---

## Task 4: TikTok 解析模块

**Files:**
- Create: `d:\code\tiktokDownloads\src-tauri\src\tiktok.rs`

- [ ] **Step 1: 创建 tiktok.rs TikTok 解析模块**

```rust
use serde::{Deserialize, Serialize};
use reqwest::Client;
use std::collections::HashMap;

#[derive(Debug, Serialize, Deserialize)]
pub struct VideoInfo {
    pub video_id: String,
    pub url: String,
    pub title: String,
    pub author: String,
    pub author_id: String,
    pub duration: u32,
    pub create_time: u64,
    pub cover_url: String,
    pub download_url: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UserInfo {
    pub user_id: String,
    pub username: String,
    pub nickname: String,
    pub avatar_url: String,
    pub is_live: bool,
    pub live_url: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct TikTokResponse {
    code: i32,
    msg: String,
    data: Option<serde_json::Value>,
}

pub struct TikTokParser {
    client: Client,
}

impl TikTokParser {
    pub fn new() -> Self {
        let client = Client::builder()
            .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
            .build()
            .unwrap();
        
        Self { client }
    }
    
    pub async fn parse_video_url(&self, url: &str) -> Result<VideoInfo, String> {
        // 从 URL 提取视频 ID
        let video_id = self.extract_video_id(url)?;
        
        // 调用 TikTok API 获取视频信息
        // 注意：这是简化版本，实际需要处理更多情况
        let api_url = format!(
            "https://api.tikmate.app/api/ajax?url={}",
            url
        );
        
        let response = self.client
            .get(&api_url)
            .send()
            .await
            .map_err(|e| e.to_string())?;
        
        let body = response.text().await.map_err(|e| e.to_string())?;
        
        // 解析响应 (简化版本)
        // 实际需要根据实际 API 调整
        let data: serde_json::Value = serde_json::from_str(&body)
            .map_err(|e| format!("Parse error: {}", e))?;
        
        let video_info = VideoInfo {
            video_id,
            url: url.to_string(),
            title: data.get("desc").and_then(|v| v.as_str()).unwrap_or("").to_string(),
            author: data.get("author").and_then(|v| v.get("nickname").and_then(|n| n.as_str())).unwrap_or("unknown").to_string(),
            author_id: data.get("author").and_then(|v| v.get("unique_id").and_then(|n| n.as_str())).unwrap_or("").to_string(),
            duration: 0,
            create_time: 0,
            cover_url: data.get("video").and_then(|v| v.get("cover").and_then(|c| c.as_str())).unwrap_or("").to_string(),
            download_url: data.get("video").and_then(|v| v.get("download_addr").and_then(|d| d.as_str())).unwrap_or("").to_string(),
        };
        
        Ok(video_info)
    }
    
    fn extract_video_id(&self, url: &str) -> Result<String, String> {
        // 从各种 TikTok URL 格式提取视频 ID
        // https://www.tiktok.com/@user/video/1234567890123456789
        // https://vm.tiktok.com/xxxxx
        
        if url.contains("/video/") {
            if let Some(id) = url.split("/video/").nth(1) {
                let id = id.split('?').next().unwrap_or(id);
                return Ok(id.to_string());
            }
        }
        
        Err("Invalid TikTok URL".to_string())
    }
    
    pub async fn get_user_info(&self, username: &str) -> Result<UserInfo, String> {
        // 获取用户信息
        let url = format!("https://www.tiktok.com/@{}", username);
        
        let response = self.client
            .get(&url)
            .send()
            .await
            .map_err(|e| e.to_string())?;
        
        let body = response.text().await.map_err(|e| e.to_string())?;
        
        // 解析 HTML 获取用户数据 (简化版本)
        // 实际需要更复杂的解析逻辑
        
        Ok(UserInfo {
            user_id: username.to_string(),
            username: username.to_string(),
            nickname: username.to_string(),
            avatar_url: String::new(),
            is_live: false,
            live_url: None,
        })
    }
    
    pub async fn check_live_status(&self, user_id: &str) -> Result<bool, String> {
        // 检查用户是否在直播
        // 需要实际实现直播状态检查
        
        Ok(false)
    }
}

#[tauri::command]
pub async fn parse_video(url: String) -> Result<VideoInfo, String> {
    let parser = TikTokParser::new();
    parser.parse_video_url(&url).await
}

#[tauri::command]
pub async fn get_user_info(username: String) -> Result<UserInfo, String> {
    let parser = TikTokParser::new();
    parser.get_user_info(&username).await
}

#[tauri::command]
pub async fn check_live_status(user_id: String) -> Result<bool, String> {
    let parser = TikTokParser::new();
    parser.check_live_status(&user_id).await
}
```

- [ ] **Step 2: 提交代码**

```bash
git add src-tauri/src/tiktok.rs
git commit -m "feat: add TikTok parser module"
```

---

## Task 5: 下载模块

**Files:**
- Create: `d:\code\tiktokDownloads\src-tauri\src\download.rs`

- [ ] **Step 1: 创建 download.rs 下载模块**

```rust
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::Write;
use std::path::Path;
use tokio::fs as async_fs;

#[derive(Debug, Serialize, Deserialize)]
pub struct DownloadProgress {
    pub video_id: String,
    pub progress: f32,
    pub status: String, // downloading, completed, failed
    pub file_path: Option<String>,
    pub error: Option<String>,
}

pub struct DownloadManager {
    save_path: String,
}

impl DownloadManager {
    pub fn new(save_path: String) -> Self {
        Self { save_path }
    }
    
    pub async fn download(&self, url: &str, video_id: &str, title: &str) -> Result<String, String> {
        // 创建保存目录
        let save_dir = Path::new(&self.save_path);
        async_fs::create_dir_all(save_dir).await.map_err(|e| e.to_string())?;
        
        // 生成文件名
        let safe_title = title
            .chars()
            .filter(|c| c.is_alphanumeric() || *c == ' ' || *c == '-' || *c == '_')
            .take(50)
            .collect::<String>();
        let filename = format!("{}_{}.mp4", video_id, safe_title);
        let file_path = save_dir.join(&filename);
        
        // 下载文件
        let client = reqwest::Client::new();
        let response = client
            .get(url)
            .send()
            .await
            .map_err(|e| e.to_string())?;
        
        let total_size = response.content_length().unwrap_or(0);
        let mut downloaded: u64 = 0;
        
        let mut file = File::create(&file_path).map_err(|e| e.to_string())?;
        let mut stream = response.bytes_stream();
        
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(|e| e.to_string())?;
            file.write_all(&chunk).map_err(|e| e.to_string())?;
            downloaded += chunk.len() as u64;
            
            // 可以在这里发送进度更新事件
            let progress = if total_size > 0 {
                (downloaded as f32 / total_size as f32) * 100.0
            } else {
                0.0
            };
            
            println!("Download progress: {:.1}%", progress);
        }
        
        Ok(file_path.to_string_lossy().to_string())
    }
}

#[tauri::command]
pub async fn download_video(
    url: String,
    video_id: String,
    title: String,
    save_path: String,
) -> Result<String, String> {
    let manager = DownloadManager::new(save_path);
    manager.download(&url, &video_id, &title).await
}

#[tauri::command]
pub async fn batch_download(
    urls: Vec<String>,
    save_path: String,
) -> Result<Vec<String>, String> {
    let mut results = Vec::new();
    
    for url in urls {
        // 简化版本：串行下载
        // 实际可以使用并行下载
        let parser = crate::tiktok::TikTokParser::new();
        match parser.parse_video_url(&url).await {
            Ok(video_info) => {
                let manager = DownloadManager::new(save_path.clone());
                match manager.download(&video_info.download_url, &video_info.video_id, &video_info.title).await {
                    Ok(path) => results.push(path),
                    Err(e) => results.push(format!("Error: {}", e)),
                }
            }
            Err(e) => results.push(format!("Error: {}", e)),
        }
    }
    
    Ok(results)
}
```

- [ ] **Step 2: 提交代码**

```bash
git add src-tauri/src/download.rs
git commit -m "feat: add download module"
```

---

## Task 6: 直播录制模块

**Files:**
- Create: `d:\code\tiktokDownloads\src-tauri\src\recorder.rs`

- [ ] **Step 1: 创建 recorder.rs 直播录制模块**

```rust
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::Mutex;
use std::collections::HashMap;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RecordingStatus {
    pub user_id: String,
    pub is_recording: bool,
    pub start_time: Option<u64>,
    pub duration: u64,
    pub file_path: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RecordingConfig {
    pub user_id: String,
    pub live_url: String,
    pub save_path: String,
    pub max_duration: u32, // 秒，0 表示不限
}

pub struct RecorderManager {
    recordings: Arc<Mutex<HashMap<String, RecordingStatus>>>,
}

impl RecorderManager {
    pub fn new() -> Self {
        Self {
            recordings: Arc::new(Mutex::new(HashMap::new())),
        }
    }
    
    pub async fn start_recording(&self, config: RecordingConfig) -> Result<(), String> {
        let user_id = config.user_id.clone();
        let mut recordings = self.recordings.lock().await;
        
        // 检查是否已在录制
        if recordings.contains_key(&user_id) {
            return Err("Already recording".to_string());
        }
        
        // 创建录制状态
        let status = RecordingStatus {
            user_id: user_id.clone(),
            is_recording: true,
            start_time: Some(std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs()),
            duration: 0,
            file_path: None,
        };
        
        recordings.insert(user_id.clone(), status);
        
        // 后台启动录制任务
        // 实际实现需要使用 ffmpeg 或其他工具录制流
        let recordings_clone = self.recordings.clone();
        let user_id_clone = user_id.clone();
        
        tokio::spawn(async move {
            // 模拟录制过程
            // 实际需要：
            // 1. 获取直播流 URL
            // 2. 使用 ffmpeg 录制
            // 3. 保存到文件
            
            tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
            
            let mut recordings = recordings_clone.lock().await;
            if let Some(status) = recordings.get_mut(&user_id_clone) {
                status.is_recording = false;
                status.file_path = Some(format!("recording_{}.flv", user_id_clone));
            }
        });
        
        Ok(())
    }
    
    pub async fn stop_recording(&self, user_id: &str) -> Result<(), String> {
        let mut recordings = self.recordings.lock().await;
        
        if let Some(status) = recordings.get_mut(user_id) {
            status.is_recording = false;
            Ok(())
        } else {
            Err("Not recording".to_string())
        }
    }
    
    pub async fn get_status(&self, user_id: &str) -> Option<RecordingStatus> {
        let recordings = self.recordings.lock().await;
        recordings.get(user_id).cloned()
    }
    
    pub async fn get_all_status(&self) -> Vec<RecordingStatus> {
        let recordings = self.recordings.lock().await;
        recordings.values().cloned().collect()
    }
}

// 全局记录器实例
lazy_static::lazy_static! {
    static ref RECORDER: RecorderManager = RecorderManager::new();
}

#[tauri::command]
pub async fn start_recording(
    user_id: String,
    live_url: String,
    save_path: String,
    max_duration: u32,
) -> Result<(), String> {
    let config = RecordingConfig {
        user_id,
        live_url,
        save_path,
        max_duration,
    };
    
    RECORDER.start_recording(config).await
}

#[tauri::command]
pub async fn stop_recording(user_id: String) -> Result<(), String> {
    RECORDER.stop_recording(&user_id).await
}

#[tauri::command]
pub async fn get_recording_status() -> Result<Vec<RecordingStatus>, String> {
    Ok(RECORDER.get_all_status().await)
}
```

- [ ] **Step 2: 添加 lazy_static 依赖**

在 Cargo.toml 中添加：
```toml
lazy_static = "1.4"
```

- [ ] **Step 3: 提交代码**

```bash
git add src-tauri/src/recorder.rs
git commit -m "feat: add recorder module for live streaming"
```

---

## Task 7: 前端集成

**Files:**
- Modify: `d:\code\tiktokDownloads\src\app.js`
- Modify: `d:\code\tiktokDownloads\src\index.html`

- [ ] **Step 1: 添加 Tauri API 调用到 app.js**

```javascript
// 导入 Tauri API
const { invoke } = window.__TAURI__.core;

// 授权相关
async function getMachineCode() {
    return await invoke('get_machine_code');
}

async function activate(code) {
    return await invoke('activate', { activationCode: code });
}

async function checkActivation() {
    return await invoke('check_activation');
}

// TikTok 相关
async function parseVideo(url) {
    return await invoke('parse_video', { url });
}

async function getUserInfo(username) {
    return await invoke('get_user_info', { username });
}

async function checkLiveStatus(userId) {
    return await invoke('check_live_status', { userId });
}

// 下载相关
async function downloadVideo(url, videoId, title, savePath) {
    return await invoke('download_video', { url, videoId, title, savePath });
}

async function batchDownload(urls, savePath) {
    return await invoke('batch_download', { urls, savePath });
}

// 录制相关
async function startRecording(userId, liveUrl, savePath, maxDuration) {
    return await invoke('start_recording', { userId, liveUrl, savePath, maxDuration });
}

async function stopRecording(userId) {
    return await invoke('stop_recording', { userId });
}

async function getRecordingStatus() {
    return await invoke('get_recording_status');
}

// 配置相关
async function getConfig() {
    return await invoke('get_config');
}

async function saveConfig(config) {
    return await invoke('save_config', { config });
}

async function getMonitorList() {
    return await invoke('get_monitor_list');
}

async function saveMonitorList(list) {
    return await invoke('save_monitor_list', { list });
}

// 导出到全局
window.tiktokApp = {
    getMachineCode,
    activate,
    checkActivation,
    parseVideo,
    getUserInfo,
    checkLiveStatus,
    downloadVideo,
    batchDownload,
    startRecording,
    stopRecording,
    getRecordingStatus,
    getConfig,
    saveConfig,
    getMonitorList,
    saveMonitorList,
};
```

- [ ] **Step 2: 修改 index.html 添加 Tauri 脚本**

在 `<head>` 中添加：
```html
<script src="https://unpkg.com/@tauri-apps/api@2"></script>
```

- [ ] **Step 3: 修改 app.js 添加初始化逻辑**

添加页面加载时的初始化：
```javascript
document.addEventListener('DOMContentLoaded', async () => {
    // 检查激活状态
    const activation = await window.tiktokApp.checkActivation();
    if (!activation.activated) {
        // 显示激活提示
        showActivationPrompt();
    }
    
    // 加载配置
    const config = await window.tiktokApp.getConfig();
    applyConfig(config);
    
    // 加载监控列表
    const monitorList = await window.tiktokApp.getMonitorList();
    renderMonitorList(monitorList);
});
```

- [ ] **Step 4: 提交代码**

```bash
git add src/app.js src/index.html
git commit -m "feat: integrate Tauri API with frontend"
```

---

## Task 8: 构建和测试

**Files:**
- Test: `d:\code\tiktokDownloads\src-tauri\target\release\tiktok-downloader.exe`

- [ ] **Step 1: 构建 Release 版本**

```bash
cd src-tauri
cargo build --release
```

- [ ] **Step 2: 测试应用启动**

运行生成的可执行文件，确认界面正常显示

- [ ] **Step 3: 测试激活功能**

1. 获取机器码
2. 生成测试激活码（使用 hash 计算）
3. 测试激活

- [ ] **Step 4: 测试基本功能**

1. 测试配置保存/读取
2. 测试监控列表保存/读取

- [ ] **Step 5: 创建 NSIS 安装包**

```bash
cargo tauri build
```

- [ ] **Step 6: 提交代码**

```bash
git add .
git commit -m "feat: complete basic application with build"
```

---

## 验收清单

- [ ] 应用能正常启动并显示界面
- [ ] 界面与原型一致
- [ ] 授权功能正常工作
- [ ] 配置保存/读取正常
- [ ] 监控列表保存/读取正常
- [ ] 能生成可安装的 .exe 文件

---

*Plan created: 2026-04-08*