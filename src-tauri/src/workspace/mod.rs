//! 工作区命令模块：list / load / save / last_opened / delete + app_state 读写。
//! 数据布局：
//!   <app_data_dir>/workspaces/<id>.json
//!   <app_data_dir>/app-state.json

pub mod types;

use std::path::{Path, PathBuf};

use chrono::Utc;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, State};

use crate::error::{AppError, AppResult};
use crate::state::AppState;

use self::types::{WorkspaceData, WorkspaceSaveInput, WorkspaceSummary};

const WORKSPACES_DIR: &str = "workspaces";
const APP_STATE_FILE: &str = "app-state.json";

const MAX_HISTORY: usize = 250_000;
const MAX_NOTE_TEXT: usize = 20_000;
const MAX_CLIPBOARD_ENTRIES: usize = 100;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AppStateFile {
    #[serde(default)]
    last_opened_workspace_id: Option<String>,
}

fn data_dir(app: &AppHandle) -> AppResult<PathBuf> {
    app.path()
        .app_data_dir()
        .map_err(|e| AppError::Other(format!("app_data_dir: {e}")))
}

fn workspaces_dir(app: &AppHandle) -> AppResult<PathBuf> {
    let dir = data_dir(app)?.join(WORKSPACES_DIR);
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn workspace_path(app: &AppHandle, id: &str) -> AppResult<PathBuf> {
    Ok(workspaces_dir(app)?.join(format!("{id}.json")))
}

fn app_state_path(app: &AppHandle) -> AppResult<PathBuf> {
    let dir = data_dir(app)?;
    std::fs::create_dir_all(&dir)?;
    Ok(dir.join(APP_STATE_FILE))
}

fn read_app_state(app: &AppHandle) -> AppStateFile {
    let path = match app_state_path(app) {
        Ok(p) => p,
        Err(_) => return AppStateFile::default(),
    };
    if !path.exists() {
        return AppStateFile::default();
    }
    std::fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str::<AppStateFile>(&s).ok())
        .unwrap_or_default()
}

fn write_app_state(app: &AppHandle, state: &AppStateFile) -> AppResult<()> {
    let path = app_state_path(app)?;
    let json = serde_json::to_string_pretty(state)
        .map_err(|e| AppError::Other(format!("serialize app-state: {e}")))?;
    std::fs::write(path, json)?;
    Ok(())
}

fn sanitize_workspace_name(name: &str) -> String {
    let cleaned: String = name
        .trim()
        .chars()
        .filter(|c| !matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*'))
        .filter(|c| !c.is_control())
        .take(80)
        .collect();
    if cleaned.is_empty() {
        "Untitled Workspace".to_string()
    } else {
        cleaned
    }
}

fn slugify(name: &str) -> String {
    let mut s = String::with_capacity(name.len());
    let mut last_dash = true;
    for ch in sanitize_workspace_name(name).to_lowercase().chars() {
        if ch.is_ascii_alphanumeric() {
            s.push(ch);
            last_dash = false;
        } else if !last_dash {
            s.push('-');
            last_dash = true;
        }
    }
    let trimmed = s.trim_matches('-').to_string();
    if trimmed.is_empty() {
        "workspace".to_string()
    } else {
        trimmed
    }
}

fn create_workspace_id(name: &str) -> String {
    let slug = slugify(name);
    let suffix = base36_now();
    format!("{slug}-{suffix}")
}

fn base36_now() -> String {
    let ms = chrono::Utc::now().timestamp_millis().max(0) as u64;
    to_base36(ms)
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

fn trim_history(s: String) -> String {
    if s.chars().count() <= MAX_HISTORY {
        s
    } else {
        // 按字符截尾，避免 UTF-8 边界问题
        let count = s.chars().count();
        let start = count - MAX_HISTORY;
        s.chars().skip(start).collect()
    }
}

fn truncate_chars(s: String, max: usize) -> String {
    if s.chars().count() <= max {
        s
    } else {
        s.chars().take(max).collect()
    }
}

fn normalize_save_payload(input: WorkspaceSaveInput) -> WorkspaceData {
    let name = sanitize_workspace_name(&input.name);
    let id = input
        .id
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| create_workspace_id(&name));

    let windows = input
        .windows
        .into_iter()
        .map(|mut w| {
            w.title = truncate_chars(w.title, 200);
            w.width = w.width.max(360.0);
            w.height = w.height.max(220.0);
            w.history = trim_history(w.history);
            w
        })
        .collect();

    let notes = input
        .notes
        .into_iter()
        .map(|mut n| {
            n.text = truncate_chars(n.text, MAX_NOTE_TEXT);
            n.width = n.width.max(120.0);
            n.font_size = n.font_size.clamp(12.0, 64.0);
            if n.color.chars().count() > 32 {
                n.color = "#ffffff".to_string();
            }
            n
        })
        .collect();

    let clipboard_entries: Vec<_> = input
        .clipboard_entries
        .into_iter()
        .take(MAX_CLIPBOARD_ENTRIES)
        .map(|mut c| {
            c.text = truncate_chars(c.text, MAX_NOTE_TEXT);
            if c.source.chars().count() > 40 {
                c.source = truncate_chars(c.source, 40);
            }
            c
        })
        .filter(|c| !c.text.trim().is_empty())
        .collect();

    WorkspaceData {
        id,
        name,
        created_at: None,
        updated_at: None,
        viewport: input.viewport,
        windows,
        notes,
        clipboard_entries,
    }
}

#[tauri::command]
pub async fn workspace_list(app: AppHandle) -> AppResult<Vec<WorkspaceSummary>> {
    let dir = workspaces_dir(&app)?;
    let mut out: Vec<WorkspaceSummary> = Vec::new();
    for entry in std::fs::read_dir(&dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("json") {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let Ok(data) = serde_json::from_str::<WorkspaceData>(&text) else {
            continue;
        };
        out.push(WorkspaceSummary {
            id: data.id,
            name: sanitize_workspace_name(&data.name),
            created_at: data.created_at,
            updated_at: data.updated_at,
        });
    }
    out.sort_by(|a, b| {
        b.updated_at
            .clone()
            .unwrap_or_default()
            .cmp(&a.updated_at.clone().unwrap_or_default())
    });
    Ok(out)
}

#[tauri::command]
pub async fn workspace_load(app: AppHandle, id: String) -> AppResult<WorkspaceData> {
    let path = workspace_path(&app, &id)?;
    if !path.exists() {
        // 如果记录指向已删除的 ws，清掉 last_opened
        let mut st = read_app_state(&app);
        if st.last_opened_workspace_id.as_deref() == Some(id.as_str()) {
            st.last_opened_workspace_id = None;
            let _ = write_app_state(&app, &st);
        }
        return Err(AppError::Other("Workspace not found".into()));
    }
    let text = std::fs::read_to_string(&path)?;
    let data: WorkspaceData = serde_json::from_str(&text)
        .map_err(|e| AppError::Other(format!("parse workspace: {e}")))?;

    let mut st = read_app_state(&app);
    st.last_opened_workspace_id = Some(data.id.clone());
    write_app_state(&app, &st)?;

    Ok(data)
}

#[tauri::command]
pub async fn workspace_save(
    app: AppHandle,
    workspace: WorkspaceSaveInput,
) -> AppResult<WorkspaceSummary> {
    let mut data = normalize_save_payload(workspace);
    let now = Utc::now().to_rfc3339();
    let path = workspace_path(&app, &data.id)?;

    // 保留 createdAt（若已有）
    if path.exists() {
        if let Ok(existing_text) = std::fs::read_to_string(&path) {
            if let Ok(existing) = serde_json::from_str::<WorkspaceData>(&existing_text) {
                data.created_at = existing.created_at.or_else(|| Some(now.clone()));
            }
        }
    }
    if data.created_at.is_none() {
        data.created_at = Some(now.clone());
    }
    data.updated_at = Some(now);

    let json = serde_json::to_string_pretty(&data)
        .map_err(|e| AppError::Other(format!("serialize workspace: {e}")))?;
    std::fs::write(&path, json)?;

    // 写入 last opened
    let mut st = read_app_state(&app);
    st.last_opened_workspace_id = Some(data.id.clone());
    write_app_state(&app, &st)?;

    Ok(WorkspaceSummary {
        id: data.id,
        name: data.name,
        created_at: data.created_at,
        updated_at: data.updated_at,
    })
}

#[tauri::command]
pub async fn workspace_last_opened(app: AppHandle) -> AppResult<Option<String>> {
    Ok(read_app_state(&app).last_opened_workspace_id)
}

#[tauri::command]
pub async fn workspace_delete(app: AppHandle, id: String) -> AppResult<()> {
    let path = workspace_path(&app, &id)?;
    if path.exists() {
        std::fs::remove_file(&path)?;
    }
    let mut st = read_app_state(&app);
    if st.last_opened_workspace_id.as_deref() == Some(id.as_str()) {
        st.last_opened_workspace_id = None;
        write_app_state(&app, &st)?;
    }
    Ok(())
}

// 抑制未使用导入告警（AppState 留给后续 milestone 用）
#[allow(dead_code)]
fn _touch_state(_: State<'_, AppState>) {}

// Path 仅在某些路径解析里间接使用，显式 use 防止未来重构丢失
#[allow(dead_code)]
fn _touch_path(_: &Path) {}
