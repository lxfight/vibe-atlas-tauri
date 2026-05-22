//! 工作区数据结构。字段命名与旧 Electron JSON 严格对齐（camelCase），
//! 以便 M6 一次性导入旧数据。

use serde::{Deserialize, Serialize};

/// 工作区索引摘要（用于列表面板）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceSummary {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ViewportData {
    #[serde(default = "default_pan")]
    pub pan_x: f64,
    #[serde(default = "default_pan")]
    pub pan_y: f64,
    #[serde(default = "default_scale")]
    pub scale: f64,
}

fn default_pan() -> f64 {
    40.0
}
fn default_scale() -> f64 {
    1.0
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct WindowData {
    #[serde(default)]
    pub title: String,
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
    /// 终端历史（最多 250000 字符）
    #[serde(default)]
    pub history: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct NoteData {
    #[serde(default)]
    pub text: String,
    pub left: f64,
    pub top: f64,
    #[serde(default = "default_note_width")]
    pub width: f64,
    #[serde(default = "default_note_height")]
    pub height: f64,
    #[serde(default = "default_note_color")]
    pub color: String,
    #[serde(default = "default_note_font_size")]
    pub font_size: f64,
    #[serde(default = "default_note_z")]
    pub z_index: i32,
}

fn default_note_width() -> f64 {
    220.0
}
fn default_note_height() -> f64 {
    140.0
}
fn default_note_color() -> String {
    "#ffffff".to_string()
}
fn default_note_font_size() -> f64 {
    16.0
}
fn default_note_z() -> i32 {
    5
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipboardEntry {
    pub text: String,
    #[serde(default = "default_clip_source")]
    pub source: String,
    #[serde(default)]
    pub created_at: i64,
}

fn default_clip_source() -> String {
    "App".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceData {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub updated_at: Option<String>,
    #[serde(default)]
    pub viewport: ViewportData,
    #[serde(default)]
    pub windows: Vec<WindowData>,
    #[serde(default)]
    pub notes: Vec<NoteData>,
    #[serde(default)]
    pub clipboard_entries: Vec<ClipboardEntry>,
}

/// 客户端调用 workspace_save 时使用的载荷
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceSaveInput {
    #[serde(default)]
    pub id: Option<String>,
    pub name: String,
    #[serde(default)]
    pub viewport: ViewportData,
    #[serde(default)]
    pub windows: Vec<WindowData>,
    #[serde(default)]
    pub notes: Vec<NoteData>,
    #[serde(default)]
    pub clipboard_entries: Vec<ClipboardEntry>,
}
