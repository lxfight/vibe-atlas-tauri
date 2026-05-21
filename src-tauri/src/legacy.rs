//! 一次性导入旧 Electron 版本的工作区 + SSH 主机数据。
//!
//! 旧路径：
//!   Windows: %APPDATA%\vibe-atlas\
//!   macOS:   ~/Library/Application Support/vibe-atlas/
//!   Linux:   $XDG_CONFIG_HOME/vibe-atlas/ 或 ~/.config/vibe-atlas/
//!
//! 策略：
//!   - workspaces/*.json: 复制到新目录；同 id 已存在则跳过
//!   - ssh-hosts.json: 移除 encryptedPassword（safeStorage 算法不兼容），
//!     设 has_password=false, legacy_encrypted=true 提示用户重输
//!   - app-state.json: 复制（lastOpenedWorkspaceId 仍可用）

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::{AppHandle, Manager};

use crate::error::{AppError, AppResult};

const SSH_HOSTS_FILE: &str = "ssh-hosts.json";
const APP_STATE_FILE: &str = "app-state.json";
const WORKSPACES_DIR: &str = "workspaces";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LegacyAvailability {
    pub available: bool,
    pub workspace_count: u32,
    pub ssh_host_count: u32,
    pub source_path: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LegacyImportResult {
    pub workspaces_imported: u32,
    pub workspaces_skipped: u32,
    pub ssh_hosts_imported: u32,
    pub ssh_hosts_skipped: u32,
}

fn legacy_root() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        std::env::var("APPDATA")
            .ok()
            .map(|s| PathBuf::from(s).join("vibe-atlas"))
    }
    #[cfg(target_os = "macos")]
    {
        std::env::var("HOME")
            .ok()
            .map(|s| PathBuf::from(s).join("Library/Application Support/vibe-atlas"))
    }
    #[cfg(target_os = "linux")]
    {
        if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
            return Some(PathBuf::from(xdg).join("vibe-atlas"));
        }
        std::env::var("HOME")
            .ok()
            .map(|s| PathBuf::from(s).join(".config/vibe-atlas"))
    }
}

fn data_dir(app: &AppHandle) -> AppResult<PathBuf> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| AppError::Other(format!("app_data_dir: {e}")))?;
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

#[tauri::command]
pub async fn legacy_check() -> AppResult<LegacyAvailability> {
    let Some(root) = legacy_root() else {
        return Ok(LegacyAvailability {
            available: false,
            workspace_count: 0,
            ssh_host_count: 0,
            source_path: String::new(),
        });
    };
    if !root.exists() {
        return Ok(LegacyAvailability {
            available: false,
            workspace_count: 0,
            ssh_host_count: 0,
            source_path: root.to_string_lossy().into_owned(),
        });
    }

    let workspace_count = count_workspace_files(&root.join(WORKSPACES_DIR));
    let ssh_host_count = count_ssh_hosts(&root.join(SSH_HOSTS_FILE));

    Ok(LegacyAvailability {
        available: workspace_count > 0 || ssh_host_count > 0,
        workspace_count,
        ssh_host_count,
        source_path: root.to_string_lossy().into_owned(),
    })
}

fn count_workspace_files(dir: &PathBuf) -> u32 {
    if !dir.exists() {
        return 0;
    }
    std::fs::read_dir(dir)
        .ok()
        .map(|it| {
            it.flatten()
                .filter(|e| {
                    e.path().extension().and_then(|s| s.to_str()) == Some("json")
                })
                .count() as u32
        })
        .unwrap_or(0)
}

fn count_ssh_hosts(path: &PathBuf) -> u32 {
    if !path.exists() {
        return 0;
    }
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .and_then(|v| v.get("hosts").and_then(|h| h.as_array()).map(|a| a.len() as u32))
        .unwrap_or(0)
}

#[tauri::command]
pub async fn legacy_import(app: AppHandle) -> AppResult<LegacyImportResult> {
    let Some(root) = legacy_root() else {
        return Err(AppError::Other("Legacy data directory not found".into()));
    };
    if !root.exists() {
        return Err(AppError::Other(format!(
            "Legacy directory does not exist: {}",
            root.display()
        )));
    }

    let dest = data_dir(&app)?;
    let dest_ws_dir = dest.join(WORKSPACES_DIR);
    std::fs::create_dir_all(&dest_ws_dir)?;

    let mut result = LegacyImportResult {
        workspaces_imported: 0,
        workspaces_skipped: 0,
        ssh_hosts_imported: 0,
        ssh_hosts_skipped: 0,
    };

    // 1. workspaces
    let src_ws = root.join(WORKSPACES_DIR);
    if src_ws.exists() {
        for entry in std::fs::read_dir(&src_ws)? {
            let entry = entry?;
            let src = entry.path();
            if src.extension().and_then(|s| s.to_str()) != Some("json") {
                continue;
            }
            let Some(name) = src.file_name() else { continue };
            let dst = dest_ws_dir.join(name);
            if dst.exists() {
                result.workspaces_skipped += 1;
                continue;
            }
            match std::fs::copy(&src, &dst) {
                Ok(_) => result.workspaces_imported += 1,
                Err(e) => log::warn!("[legacy] copy workspace failed {src:?}: {e}"),
            }
        }
    }

    // 2. app-state.json
    let src_state = root.join(APP_STATE_FILE);
    let dst_state = dest.join(APP_STATE_FILE);
    if src_state.exists() && !dst_state.exists() {
        if let Err(e) = std::fs::copy(&src_state, &dst_state) {
            log::warn!("[legacy] copy app-state failed: {e}");
        }
    }

    // 3. ssh-hosts.json：转换字段
    let src_ssh = root.join(SSH_HOSTS_FILE);
    let dst_ssh = dest.join(SSH_HOSTS_FILE);
    if src_ssh.exists() {
        match transform_ssh_hosts(&src_ssh, &dst_ssh) {
            Ok((imported, skipped)) => {
                result.ssh_hosts_imported = imported;
                result.ssh_hosts_skipped = skipped;
            }
            Err(e) => log::warn!("[legacy] ssh-hosts import failed: {e}"),
        }
    }

    log::info!("[legacy] import result: {result:?}");
    Ok(result)
}

#[derive(Debug, Deserialize)]
struct LegacySshHost {
    id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    host: String,
    #[serde(default)]
    port: Option<i64>,
    #[serde(default)]
    username: String,
    #[serde(default)]
    command: String,
    #[serde(default)]
    encrypted_password: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    updated_at: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct NewSshHost {
    id: String,
    name: String,
    host: String,
    port: u16,
    username: String,
    command: String,
    has_password: bool,
    created_at: Option<String>,
    updated_at: Option<String>,
    legacy_encrypted: bool,
}

fn transform_ssh_hosts(src: &PathBuf, dst: &PathBuf) -> Result<(u32, u32), String> {
    let text = std::fs::read_to_string(src).map_err(|e| e.to_string())?;
    let root: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let Some(arr) = root.get("hosts").and_then(|h| h.as_array()) else {
        return Ok((0, 0));
    };

    // 如果新文件已有数据，按 id 合并；不存在的才加
    let existing: serde_json::Value = if dst.exists() {
        std::fs::read_to_string(dst)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_else(|| serde_json::json!({ "hosts": [] }))
    } else {
        serde_json::json!({ "hosts": [] })
    };
    let mut existing_ids: std::collections::HashSet<String> = existing
        .get("hosts")
        .and_then(|h| h.as_array())
        .map(|a| a.iter().filter_map(|h| h.get("id").and_then(|i| i.as_str()).map(String::from)).collect())
        .unwrap_or_default();

    let mut new_hosts: Vec<NewSshHost> = existing
        .get("hosts")
        .and_then(|h| h.as_array())
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|h| serde_json::from_value::<NewSshHost>(h).ok())
        .collect();

    let mut imported = 0u32;
    let mut skipped = 0u32;
    for v in arr {
        let host: LegacySshHost = match serde_json::from_value(v.clone()) {
            Ok(h) => h,
            Err(_) => { skipped += 1; continue; }
        };
        if existing_ids.contains(&host.id) {
            skipped += 1;
            continue;
        }
        let had_pw = host.encrypted_password.as_deref().map(|s| !s.is_empty()).unwrap_or(false);
        let port = host.port.unwrap_or(22).clamp(1, 65535) as u16;
        existing_ids.insert(host.id.clone());
        new_hosts.push(NewSshHost {
            id: host.id,
            name: host.name,
            host: host.host,
            port,
            username: host.username,
            command: host.command,
            has_password: false, // 旧密文无法解密
            created_at: host.created_at,
            updated_at: host.updated_at,
            legacy_encrypted: had_pw,
        });
        imported += 1;
    }

    let out = serde_json::json!({ "hosts": new_hosts });
    let json = serde_json::to_string_pretty(&out).map_err(|e| e.to_string())?;
    std::fs::write(dst, json).map_err(|e| e.to_string())?;
    Ok((imported, skipped))
}
