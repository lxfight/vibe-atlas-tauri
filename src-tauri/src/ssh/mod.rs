//! SSH 主机管理：list / save / delete / get_password。
//! 数据布局：
//!   <app_data_dir>/ssh-hosts.json     # 主机元数据（不含密码）
//!   OS keyring                         # 密码（service="vibe-atlas", account="ssh-<id>"）

pub mod sanitize;
pub mod secrets;

use std::path::PathBuf;

use chrono::Utc;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::error::{AppError, AppResult};

const SSH_HOSTS_FILE: &str = "ssh-hosts.json";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SshHostRecord {
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub username: String,
    #[serde(default)]
    pub command: String,
    #[serde(default)]
    pub has_password: bool,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub updated_at: Option<String>,
    /// 旧 Electron 导入时为 true：保留主机元数据，但密码不可解，需要重输
    #[serde(default)]
    pub legacy_encrypted: bool,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct HostsStore {
    #[serde(default)]
    pub hosts: Vec<SshHostRecord>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicSshHost {
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub username: String,
    pub command: String,
    pub has_password: bool,
    pub legacy_encrypted: bool,
    pub updated_at: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SshSaveInput {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub host: String,
    #[serde(default = "default_port")]
    pub port: i64,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub command: String,
    #[serde(default)]
    pub password: Option<String>,
    #[serde(default)]
    pub save_password: bool,
}

fn default_port() -> i64 {
    22
}

fn data_dir(app: &AppHandle) -> AppResult<PathBuf> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| AppError::Other(format!("app_data_dir: {e}")))?;
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn hosts_path(app: &AppHandle) -> AppResult<PathBuf> {
    Ok(data_dir(app)?.join(SSH_HOSTS_FILE))
}

fn read_store(app: &AppHandle) -> HostsStore {
    let path = match hosts_path(app) {
        Ok(p) => p,
        Err(_) => return HostsStore::default(),
    };
    if !path.exists() {
        return HostsStore::default();
    }
    std::fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str::<HostsStore>(&s).ok())
        .unwrap_or_default()
}

fn write_store(app: &AppHandle, store: &HostsStore) -> AppResult<()> {
    let path = hosts_path(app)?;
    let json = serde_json::to_string_pretty(store)
        .map_err(|e| AppError::Other(format!("serialize ssh hosts: {e}")))?;
    std::fs::write(path, json)?;
    Ok(())
}

fn create_id() -> String {
    let ms = Utc::now().timestamp_millis().max(0) as u64;
    let rand: u32 = ms.wrapping_mul(2_654_435_761) as u32;
    let suffix = format!("{rand:06x}");
    format!("ssh-{}-{}", to_base36(ms), &suffix[..6])
}

fn to_base36(mut n: u64) -> String {
    const ALPHA: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    if n == 0 {
        return "0".to_string();
    }
    let mut out = Vec::new();
    while n > 0 {
        out.push(ALPHA[(n % 36) as usize]);
        n /= 36;
    }
    out.reverse();
    String::from_utf8(out).unwrap()
}

fn to_public(rec: &SshHostRecord) -> PublicSshHost {
    PublicSshHost {
        id: rec.id.clone(),
        name: sanitize::sanitize_label(&rec.name, "SSH Host"),
        host: sanitize::sanitize_host_name(&rec.host),
        port: rec.port,
        username: sanitize::sanitize_username(&rec.username),
        command: sanitize::sanitize_command(&rec.command).unwrap_or_default(),
        has_password: rec.has_password,
        legacy_encrypted: rec.legacy_encrypted,
        updated_at: rec.updated_at.clone(),
    }
}

#[tauri::command]
pub async fn ssh_list(app: AppHandle) -> AppResult<Vec<PublicSshHost>> {
    let store = read_store(&app);
    let hosts = store
        .hosts
        .iter()
        .filter(|h| !h.id.is_empty())
        .map(to_public)
        .collect();
    Ok(hosts)
}

#[tauri::command]
pub async fn ssh_save(app: AppHandle, host: SshSaveInput) -> AppResult<PublicSshHost> {
    let host_name = sanitize::sanitize_host_name(&host.host);
    let username = sanitize::sanitize_username(&host.username);
    let command = sanitize::sanitize_command(&host.command).map_err(AppError::Invalid)?;
    let port = sanitize::clamp_port(host.port);

    if command.is_empty() && host_name.is_empty() {
        return Err(AppError::Invalid("Host or SSH command is required".into()));
    }

    let now = Utc::now().to_rfc3339();
    let mut store = read_store(&app);

    let id = host
        .id
        .filter(|s| !s.is_empty())
        .unwrap_or_else(create_id);
    let existing = store.hosts.iter().find(|h| h.id == id).cloned();
    let created_at = existing
        .as_ref()
        .and_then(|h| h.created_at.clone())
        .unwrap_or_else(|| now.clone());

    let label_fallback = if !username.is_empty() && !host_name.is_empty() {
        format!("{username}@{host_name}")
    } else if !host_name.is_empty() {
        host_name.clone()
    } else if !command.is_empty() {
        command.clone()
    } else {
        "SSH Host".to_string()
    };
    let name = sanitize::sanitize_label(
        host.name.as_deref().unwrap_or(""),
        &label_fallback,
    );

    // 处理密码（keyring）
    let mut has_password = existing.as_ref().map(|h| h.has_password).unwrap_or(false);
    if let Some(pw) = &host.password {
        if host.save_password && !pw.is_empty() {
            secrets::save_password(&id, pw).map_err(AppError::Other)?;
            has_password = true;
        } else if !host.save_password {
            // 显式不保存：清掉钥匙串
            let _ = secrets::delete_password(&id);
            has_password = false;
        }
    }

    let rec = SshHostRecord {
        id: id.clone(),
        name,
        host: host_name,
        port,
        username,
        command,
        has_password,
        created_at: Some(created_at),
        updated_at: Some(now),
        legacy_encrypted: false,
    };

    // 重排：新/编辑的项置顶
    let mut others: Vec<SshHostRecord> = store
        .hosts
        .into_iter()
        .filter(|h| h.id != id)
        .collect();
    let mut next: Vec<SshHostRecord> = Vec::with_capacity(others.len() + 1);
    next.push(rec.clone());
    next.append(&mut others);
    if next.len() > 200 {
        next.truncate(200);
    }
    store = HostsStore { hosts: next };
    write_store(&app, &store)?;

    Ok(to_public(&rec))
}

#[tauri::command]
pub async fn ssh_delete(app: AppHandle, id: String) -> AppResult<()> {
    let mut store = read_store(&app);
    store.hosts.retain(|h| h.id != id);
    write_store(&app, &store)?;
    let _ = secrets::delete_password(&id);
    Ok(())
}

#[tauri::command]
pub async fn ssh_get_password(_app: AppHandle, id: String) -> AppResult<String> {
    match secrets::get_password(&id) {
        Ok(Some(p)) => Ok(p),
        Ok(None) => Ok(String::new()),
        Err(e) => Err(AppError::Other(e)),
    }
}
