//! 终端运行状态轮询。
//! POSIX：用 `ps -o pgid=,tpgid=` 比较 shell 的 process group 和前台 process group。
//! Windows：暂返回 idle（ConPTY 无对应概念，与旧版行为一致）。

use std::sync::Arc;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};

use crate::state::TerminalMap;

const POLL_INTERVAL_MS: u64 = 1200;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[allow(dead_code)]
pub enum TerminalStatus {
    Idle,
    Running,
    Exited,
}

#[derive(Debug, Clone, Serialize)]
struct TerminalStatusPayload {
    id: String,
    status: &'static str,
}

/// 启动后台轮询任务。`last_status` 用 DashMap 记忆每个终端上次的状态，
/// 仅在变化时 emit，减少前端噪声。
pub fn spawn_status_poller(app: AppHandle, terminals: Arc<TerminalMap>) {
    tauri::async_runtime::spawn(async move {
        let last = dashmap::DashMap::<String, &'static str>::new();
        loop {
            tokio::time::sleep(Duration::from_millis(POLL_INTERVAL_MS)).await;
            if terminals.is_empty() {
                last.clear();
                continue;
            }
            // 清掉已不存在的终端
            last.retain(|k, _| terminals.contains_key(k));

            for entry in terminals.iter() {
                let id = entry.key().clone();
                let pid = entry.value().pid;
                let status = compute_status(pid);
                let changed = last
                    .get(&id)
                    .map(|v| *v.value() != status)
                    .unwrap_or(true);
                if changed {
                    last.insert(id.clone(), status);
                    let _ = app.emit(
                        "terminal:status",
                        TerminalStatusPayload { id, status },
                    );
                }
            }
        }
    });
}

fn compute_status(pid: Option<u32>) -> &'static str {
    let Some(pid) = pid else { return "idle"; };
    #[cfg(windows)]
    {
        let _ = pid;
        "idle"
    }
    #[cfg(unix)]
    {
        let shell_pgid = ps_field(pid, "pgid");
        let fg_pgid = ps_field(pid, "tpgid");
        match (shell_pgid, fg_pgid) {
            (Some(a), Some(b)) if a > 0 && b > 0 => {
                if a == b { "idle" } else { "running" }
            }
            _ => "idle",
        }
    }
}

#[cfg(unix)]
fn ps_field(pid: u32, col: &str) -> Option<i32> {
    use std::process::Command;
    let out = Command::new("ps")
        .args(["-o", &format!("{col}="), "-p", &pid.to_string()])
        .output()
        .ok()?;
    String::from_utf8_lossy(&out.stdout).trim().parse().ok()
}
