use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DownloadProgress {
    pub video_id: String,
    pub progress: f32,
    pub status: String,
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
        tokio::fs::create_dir_all(save_dir).await.map_err(|e| e.to_string())?;

        // 生成安全的文件名
        let safe_title = title
            .chars()
            .filter(|c| c.is_alphanumeric() || *c == ' ' || *c == '-' || *c == '_')
            .take(50)
            .collect::<String>();

        let filename = format!(
            "{}_{}.mp4",
            video_id,
            safe_title.replace(" ", "_")
        );

        let file_path = save_dir.join(&filename);

        // 下载文件
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(300))
            .build()
            .map_err(|e| format!("Client build failed: {}", e))?;
        let response = client
            .get(url)
            .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
            .send()
            .await
            .map_err(|e| format!("Request failed: {}", e))?;

        let total_size = response.content_length().unwrap_or(0);
        let mut downloaded: u64 = 0;

        // 创建文件
        let mut file = tokio::fs::File::create(&file_path).await.map_err(|e| format!("Create file failed: {}", e))?;

        let mut stream = response.bytes_stream();

        use futures::stream::StreamExt;
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(|e| format!("Read chunk failed: {}", e))?;
            use tokio::io::AsyncWriteExt;
            file.write_all(&chunk).await.map_err(|e| format!("Write file failed: {}", e))?;
            downloaded += chunk.len() as u64;

            // 打印进度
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
        // 解析 URL 获取视频信息
        match crate::tiktok::TikTokParser::new().parse_video_url(&url).await {
            Ok(video_info) => {
                let manager = DownloadManager::new(save_path.clone());
                match manager.download(&video_info.download_url, &video_info.video_id, &video_info.title).await {
                    Ok(path) => results.push(path),
                    Err(e) => results.push(format!("Download failed: {}", e)),
                }
            }
            Err(e) => results.push(format!("Parse failed: {}", e)),
        }
    }

    Ok(results)
}