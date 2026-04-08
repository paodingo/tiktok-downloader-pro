use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::Mutex;
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};
use lazy_static::lazy_static;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RecordingStatus {
    pub user_id: String,
    pub is_recording: bool,
    pub start_time: Option<u64>,
    pub duration: u64,
    pub file_path: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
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

        let start_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        // 创建录制状态
        let status = RecordingStatus {
            user_id: user_id.clone(),
            is_recording: true,
            start_time: Some(start_time),
            duration: 0,
            file_path: None,
            error: None,
        };

        recordings.insert(user_id.clone(), status);

        // 后台启动录制任务
        let recordings_clone = self.recordings.clone();
        let user_id_clone = user_id.clone();
        let live_url = config.live_url;
        let save_path = config.save_path;
        let max_duration = config.max_duration;

        tokio::spawn(async move {
            // 注意：这里是简化版本，实际需要使用 FFmpeg 或类似工具
            // 来录制直播流
            //
            // 实际实现示例：
            // let output = Command::new("ffmpeg")
            //     .args(["-i", &live_url, "-c", "copy", &output_file])
            //     .output()
            //     .await;

            // 模拟录制过程
            tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;

            // 生成录制文件路径
            let filename = format!("live_{}.flv", user_id_clone);
            let file_path = std::path::Path::new(&save_path).join(&filename);

            let mut recordings = recordings_clone.lock().await;
            if let Some(status) = recordings.get_mut(&user_id_clone) {
                status.is_recording = false;
                status.file_path = Some(file_path.to_string_lossy().to_string());
            }
        });

        Ok(())
    }

    pub async fn stop_recording(&self, user_id: &str) -> Result<(), String> {
        let mut recordings = self.recordings.lock().await;

        if let Some(status) = recordings.get_mut(user_id) {
            if status.is_recording {
                status.is_recording = false;
                // 计算录制时长
                if let Some(start) = status.start_time {
                    let now = SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap()
                        .as_secs();
                    status.duration = now - start;
                }
            }
            // 从 HashMap 中移除录制记录，允许用户再次开始录制
            recordings.remove(user_id);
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
lazy_static! {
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