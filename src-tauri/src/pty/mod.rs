//! PTY 命令模块：4 个 #[tauri::command] + 后台读线程 emit 事件。
//! 对外暴露 `register` 用于在 lib.rs 中注册。

pub mod shell;
pub mod status;

use std::io::Read;
use std::sync::Arc;

use parking_lot::Mutex;
use portable_pty::{native_pty_system, CommandBuilder, PtySize};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, State};

use crate::error::{AppError, AppResult};
use crate::state::{AppState, PtyHandle, TermId};

use self::shell::{build_env, pick_shell, shell_args};

const READ_BUFFER_BYTES: usize = 8 * 1024;
const DEFAULT_COLS: u16 = 80;
const DEFAULT_ROWS: u16 = 24;
const MIN_COLS: u16 = 20;
const MIN_ROWS: u16 = 5;

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TerminalOptions {
    pub cols: Option<u16>,
    pub rows: Option<u16>,
    pub cwd: Option<String>,
    /// 可选：覆盖 shell（如 ssh 命令），M5 SSH 集成时使用
    pub command: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TerminalCreated {
    pub id: TermId,
    pub shell: String,
}

#[derive(Debug, Clone, Serialize)]
struct TerminalDataPayload {
    id: TermId,
    /// raw bytes；前端构造 Uint8Array 并 term.write(...)
    data: Vec<u8>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct TerminalExitPayload {
    id: TermId,
    exit_code: u32,
}

#[derive(Debug, Clone, Serialize)]
struct TerminalStatusPayload {
    id: TermId,
    status: &'static str,
}

fn normalize_size(cols: Option<u16>, rows: Option<u16>) -> (u16, u16) {
    let cols = cols.unwrap_or(DEFAULT_COLS).max(MIN_COLS);
    let rows = rows.unwrap_or(DEFAULT_ROWS).max(MIN_ROWS);
    (cols, rows)
}

#[tauri::command]
pub async fn terminal_create(
    app: AppHandle,
    state: State<'_, AppState>,
    options: TerminalOptions,
) -> AppResult<TerminalCreated> {
    let (cols, rows) = normalize_size(options.cols, options.rows);
    let cwd = options
        .cwd
        .filter(|p| !p.is_empty())
        .unwrap_or_else(|| {
            dirs_home().unwrap_or_else(|| ".".to_string())
        });

    let shell = pick_shell();
    let args = shell_args(&shell);
    let version = app.package_info().version.to_string();

    let pty_system = native_pty_system();
    let pair = pty_system
        .openpty(PtySize {
            rows,
            cols,
            pixel_width: 0,
            pixel_height: 0,
        })
        .map_err(|e| AppError::Pty(e.to_string()))?;

    let mut cmd = if let Some(command_line) = options.command.filter(|s| !s.trim().is_empty()) {
        // 通过 shell 来执行任意命令行（M5 SSH 会用到）
        let mut c = CommandBuilder::new(&shell);
        for a in &args {
            c.arg(a);
        }
        c.arg("-c");
        c.arg(command_line);
        c
    } else {
        let mut c = CommandBuilder::new(&shell);
        for a in &args {
            c.arg(a);
        }
        c
    };

    cmd.cwd(cwd);
    for (k, v) in build_env(&version) {
        cmd.env(k, v);
    }

    let child = pair
        .slave
        .spawn_command(cmd)
        .map_err(|e| AppError::Pty(e.to_string()))?;
    let pid = child.process_id();
    drop(pair.slave);

    let writer = pair
        .master
        .take_writer()
        .map_err(|e| AppError::Pty(e.to_string()))?;
    let reader = pair
        .master
        .try_clone_reader()
        .map_err(|e| AppError::Pty(e.to_string()))?;

    let id = state.next_id();
    let handle = Arc::new(PtyHandle {
        master: Mutex::new(pair.master),
        writer: Mutex::new(writer),
        child: Mutex::new(child),
        pid,
    });

    state.terminals.insert(id.clone(), handle.clone());
    log::info!("terminal {id} spawned: shell={shell}");

    // 初始状态
    emit_status(&app, &id, "idle");

    // 读线程：把 PTY 输出转 emit("terminal:data")
    spawn_reader_thread(app.clone(), state.terminals.clone(), id.clone(), reader, handle);

    Ok(TerminalCreated { id, shell })
}

#[tauri::command]
pub fn terminal_input(
    state: State<'_, AppState>,
    id: TermId,
    data: String,
) -> AppResult<()> {
    let handle = state
        .terminals
        .get(&id)
        .ok_or_else(|| AppError::TerminalNotFound(id.clone()))?;
    use std::io::Write;
    handle
        .writer
        .lock()
        .write_all(data.as_bytes())
        .map_err(AppError::Io)?;
    Ok(())
}

#[tauri::command]
pub fn terminal_resize(
    state: State<'_, AppState>,
    id: TermId,
    cols: u16,
    rows: u16,
) -> AppResult<()> {
    let handle = state
        .terminals
        .get(&id)
        .ok_or_else(|| AppError::TerminalNotFound(id.clone()))?;
    let cols = cols.max(MIN_COLS);
    let rows = rows.max(MIN_ROWS);
    handle
        .master
        .lock()
        .resize(PtySize {
            rows,
            cols,
            pixel_width: 0,
            pixel_height: 0,
        })
        .map_err(|e| AppError::Pty(e.to_string()))?;
    Ok(())
}

#[tauri::command]
pub fn terminal_close(state: State<'_, AppState>, id: TermId) -> AppResult<()> {
    if let Some((_, handle)) = state.terminals.remove(&id) {
        let _ = handle.child.lock().kill();
        log::info!("terminal {id} killed by user");
    }
    Ok(())
}

fn spawn_reader_thread(
    app: AppHandle,
    terminals: Arc<crate::state::TerminalMap>,
    id: TermId,
    mut reader: Box<dyn Read + Send>,
    handle: Arc<PtyHandle>,
) {
    std::thread::Builder::new()
        .name(format!("pty-reader-{id}"))
        .spawn(move || {
            let mut buf = vec![0u8; READ_BUFFER_BYTES];
            loop {
                match reader.read(&mut buf) {
                    Ok(0) => break,
                    Ok(n) => {
                        let payload = TerminalDataPayload {
                            id: id.clone(),
                            data: buf[..n].to_vec(),
                        };
                        if let Err(e) = app.emit("terminal:data", payload) {
                            log::warn!("emit terminal:data failed for {id}: {e}");
                            break;
                        }
                    }
                    Err(e) => {
                        log::debug!("pty reader {id} EOF/err: {e}");
                        break;
                    }
                }
            }

            // 收尾：等待子进程退出，emit exit 与最终 status
            let exit_code = handle
                .child
                .lock()
                .wait()
                .ok()
                .map(|s| s.exit_code())
                .unwrap_or(0);

            terminals.remove(&id);

            let _ = app.emit(
                "terminal:exit",
                TerminalExitPayload {
                    id: id.clone(),
                    exit_code,
                },
            );
            emit_status(&app, &id, "exited");
            log::info!("terminal {id} exited (code={exit_code})");
        })
        .expect("spawn pty reader thread");
}

fn emit_status(app: &AppHandle, id: &str, status: &'static str) {
    let _ = app.emit(
        "terminal:status",
        TerminalStatusPayload {
            id: id.to_string(),
            status,
        },
    );
}

fn dirs_home() -> Option<String> {
    #[cfg(windows)]
    {
        std::env::var("USERPROFILE").ok()
    }
    #[cfg(unix)]
    {
        std::env::var("HOME").ok()
    }
}
