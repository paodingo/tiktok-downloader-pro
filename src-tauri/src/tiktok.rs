use serde::{Deserialize, Serialize};
use reqwest::Client;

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

fn create_client() -> Client {
    Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36")
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .expect("Failed to create HTTP client")
}

fn extract_video_id(url: &str) -> Result<String, String> {
    if url.contains("/video/") {
        if let Some(id) = url.split("/video/").nth(1) {
            let id = id.split('?').next().unwrap_or(id);
            if !id.is_empty() {
                return Ok(id.to_string());
            }
        }
    }
    Err("Invalid TikTok URL format".to_string())
}

#[tauri::command]
pub async fn parse_video(url: String) -> Result<VideoInfo, String> {
    let client = create_client();

    let video_id = extract_video_id(&url)?;

    let api_url = format!(
        "https://api.tikmate.app/api/ajax?url={}",
        urlencoding::encode(&url)
    );

    let response = client
        .get(&api_url)
        .header("Referer", "https://www.tiktok.com/")
        .send()
        .await
        .map_err(|e| format!("Request failed: {}", e))?;

    let body = response.text().await.map_err(|e| format!("Read response failed: {}", e))?;

    let json: serde_json::Value = serde_json::from_str(&body)
        .map_err(|e| format!("Parse JSON failed: {}", e))?;

    if let Some(code) = json.get("code").and_then(|v| v.as_i64()) {
        if code != 0 {
            let msg = json.get("msg").and_then(|v| v.as_str()).unwrap_or("Unknown error");
            return Err(format!("API error: {}", msg));
        }
    }

    let data = json.get("data");

    let video_info = VideoInfo {
        video_id,
        url: url.clone(),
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

#[tauri::command]
pub async fn get_user_info(username: String) -> Result<UserInfo, String> {
    let client = create_client();
    let url = format!("https://www.tiktok.com/@{}", username);

    client
        .get(&url)
        .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .send()
        .await
        .map_err(|e| format!("Request failed: {}", e))?;

    Ok(UserInfo {
        user_id: username.clone(),
        username: username.clone(),
        nickname: username,
        avatar_url: String::new(),
        is_live: false,
        live_url: None,
    })
}

#[tauri::command]
pub async fn check_live_status(user_id: String) -> Result<bool, String> {
    // Simplified - always returns false
    // Real implementation would need to check TikTok's live API
    let _ = user_id;
    Ok(false)
}