use serde::{Deserialize, Serialize};
use sha2::{Sha256, Digest};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ActivationInfo {
    pub activated: bool,
    pub machine_code: String,
    pub expire_date: Option<String>,
}

fn get_config_dir() -> Result<PathBuf, String> {
    let dir = dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("tiktok-downloader");
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create config directory: {}", e))?;
    Ok(dir)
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

    // 简单的激活码验证：machine_code 的 SHA256 前8位 + 固定前缀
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

        let path = get_config_dir()?.join("activation.json");
        let json = serde_json::to_string_pretty(&info).map_err(|e| e.to_string())?;
        fs::write(path, json).map_err(|e| e.to_string())?;

        Ok(true)
    } else {
        Ok(false)
    }
}

#[tauri::command]
pub fn check_activation() -> Result<ActivationInfo, String> {
    let path = get_config_dir()?.join("activation.json");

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