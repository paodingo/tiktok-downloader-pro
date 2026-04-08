use serde::{Deserialize, Serialize};
use reqwest::Client;
use lazy_static::lazy_static;
use std::sync::Mutex;

lazy_static! {
    static ref HTTP_CLIENT: Mutex<Client> = Mutex::new(
        Client::builder()
            .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36")
            .timeout(std::time::Duration::from_secs(30))
            .build()
            .expect("Failed to create HTTP client - check network configuration")
    );
}

#[derive(Debug, Serialize, Deserialize, Clone)]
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

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct UserInfo {
    pub user_id: String,
    pub username: String,
    pub nickname: String,
    pub avatar_url: String,
    pub is_live: bool,
    pub live_url: Option<String>,
}

pub struct TikTokParser {
    // Uses global HTTP_CLIENT instead of per-instance client
}

impl TikTokParser {
    pub fn new() -> Self {
        Self {}
    }

    fn get_client(&self) -> std::sync::MutexGuard<'static, Client> {
        HTTP_CLIENT.lock().expect("Failed to lock HTTP client")
    }

    pub async fn parse_video_url(&self, url: &str) -> Result<VideoInfo, String> {
        // 从 URL 提取视频 ID
        let video_id = self.extract_video_id(url)?;

        // 这里使用第三方 API (tikmate.app) 来获取视频信息
        // 注意：这是一个简化版本，实际需要更复杂的处理
        let api_url = format!(
            "https://api.tikmate.app/api/ajax?url={}",
            urlencoding::encode(url)
        );

        let client = self.get_client();
        let response = client
            .get(&api_url)
            .header("Referer", "https://www.tiktok.com/")
            .send()
            .await
            .map_err(|e| format!("Request failed: {}", e))?;

        let body = response.text().await.map_err(|e| format!("Read response failed: {}", e))?;

        // 解析响应
        // 这是一个简化版本，实际 API 响应格式可能不同
        // 需要根据实际 API 调整解析逻辑

        // 尝试解析 JSON
        let json: serde_json::Value = serde_json::from_str(&body)
            .map_err(|e| format!("Parse JSON failed: {}", e))?;

        // 检查 API 返回状态
        if let Some(code) = json.get("code").and_then(|v| v.as_i64()) {
            if code != 0 {
                let msg = json.get("msg").and_then(|v| v.as_str()).unwrap_or("Unknown error");
                return Err(format!("API error: {}", msg));
            }
        }

        // 从响应中提取视频信息
        let data = json.get("data");

        let video_info = VideoInfo {
            video_id,
            url: url.to_string(),
            title: data.and_then(|d| d.get("desc"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
            author: data.and_then(|d| d.get("author"))
                .and_then(|a| a.get("nickname"))
                .and_then(|v| v.as_str())
                .unwrap_or("unknown")
                .to_string(),
            author_id: data.and_then(|d| d.get("author"))
                .and_then(|a| a.get("unique_id"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
            duration: data.and_then(|d| d.get("video"))
                .and_then(|v| v.get("duration"))
                .and_then(|v| v.as_u64())
                .unwrap_or(0) as u32,
            create_time: data.and_then(|d| d.get("create_time"))
                .and_then(|v| v.as_u64())
                .unwrap_or(0),
            cover_url: data.and_then(|d| d.get("video"))
                .and_then(|v| v.get("cover"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
            download_url: data.and_then(|d| d.get("video"))
                .and_then(|v| v.get("download_addr"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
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
                if !id.is_empty() {
                    return Ok(id.to_string());
                }
            }
        }

        // 尝试处理 vm.tiktok.com 短链接
        if url.contains("vm.tiktok.com") || url.contains("m.tiktok.com") {
            // 需要先解析短链接
            return Err("Short URL detected. Please use the full URL".to_string());
        }

        Err("Invalid TikTok URL format".to_string())
    }

    pub async fn get_user_info(&self, username: &str) -> Result<UserInfo, String> {
        let url = format!("https://www.tiktok.com/@{}", username);

        let client = self.get_client();
        let response = client
            .get(&url)
            .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
            .send()
            .await
            .map_err(|e| format!("Request failed: {}", e))?;

        let body = response.text().await.map_err(|e| format!("Read response failed: {}", e))?;

        // 解析 HTML 获取用户数据
        // 这是一个简化版本，实际需要更复杂的解析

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
        // 简化版本：需要实际实现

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