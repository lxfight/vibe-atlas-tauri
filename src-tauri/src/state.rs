use std::sync::Arc;

use dashmap::DashMap;
use parking_lot::Mutex;
use portable_pty::{Child, MasterPty};

pub type TermId = String;

/// 单个 PTY 会话的运行时句柄。
/// - `master`: 用于 resize（trait 方法）
/// - `writer`: stdin 写入端（互斥）
/// - `child`: 子进程句柄（互斥，用于 kill / wait）
/// - `pid`: shell 进程 PID，用于 POSIX 状态轮询（tcgetpgrp 比较）
pub struct PtyHandle {
    pub master: Mutex<Box<dyn MasterPty + Send>>,
    pub writer: Mutex<Box<dyn std::io::Write + Send>>,
    pub child: Mutex<Box<dyn Child + Send + Sync>>,
    pub pid: Option<u32>,
}

pub type TerminalMap = DashMap<TermId, Arc<PtyHandle>>;

pub struct AppState {
    pub terminals: Arc<TerminalMap>,
    pub seq: Mutex<u64>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            terminals: Arc::new(DashMap::new()),
            seq: Mutex::new(0),
        }
    }

    pub fn next_id(&self) -> TermId {
        let mut s = self.seq.lock();
        *s += 1;
        s.to_string()
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
