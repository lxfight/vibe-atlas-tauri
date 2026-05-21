//! Shell 探测与终端环境构造。
//! 翻译自旧 main.js:355-439 (pickShell / getShellArgs / buildTerminalEnv)

use std::collections::HashMap;
#[cfg(any(unix, target_os = "macos"))]
use std::path::Path;

/// 选择一个可用的 shell 可执行路径。
pub fn pick_shell() -> String {
    #[cfg(windows)]
    {
        std::env::var("COMSPEC").unwrap_or_else(|_| "cmd.exe".to_string())
    }

    #[cfg(unix)]
    {
        if let Ok(s) = std::env::var("CANVAS_SHELL") {
            if is_executable(&s) {
                return s;
            }
        }
        if let Ok(s) = std::env::var("SHELL") {
            if is_executable(&s) {
                return s;
            }
        }

        // /etc/shells
        if let Ok(content) = std::fs::read_to_string("/etc/shells") {
            for line in content.lines() {
                let line = line.trim();
                if line.is_empty() || line.starts_with('#') {
                    continue;
                }
                if is_executable(line) {
                    return line.to_string();
                }
            }
        }

        for candidate in [
            "/bin/zsh",
            "/usr/local/bin/zsh",
            "/usr/bin/zsh",
            "/bin/bash",
            "/usr/local/bin/bash",
            "/usr/bin/bash",
            "/bin/sh",
            "/usr/local/bin/sh",
            "/usr/bin/sh",
            "/bin/dash",
            "/usr/bin/dash",
        ] {
            if is_executable(candidate) {
                return candidate.to_string();
            }
        }

        "sh".to_string()
    }
}

#[cfg(unix)]
fn is_executable(path: &str) -> bool {
    use std::os::unix::fs::PermissionsExt;
    let p = Path::new(path);
    if !p.is_file() {
        return false;
    }
    match std::fs::metadata(p) {
        Ok(meta) => meta.permissions().mode() & 0o111 != 0,
        Err(_) => false,
    }
}

#[cfg(windows)]
#[allow(dead_code)]
fn is_executable(_path: &str) -> bool {
    true
}

/// 终端启动参数。沿用旧 getShellArgs 在 macOS 上对 zsh/bash 加 `-l` 的行为。
pub fn shell_args(shell: &str) -> Vec<String> {
    #[cfg(target_os = "macos")]
    {
        let name = Path::new(shell)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("");
        if matches!(name, "zsh" | "bash") {
            return vec!["-l".to_string()];
        }
    }
    let _ = shell;
    Vec::new()
}

/// 构造 PTY 进程的环境变量集合。
pub fn build_env(app_version: &str) -> HashMap<String, String> {
    let mut env: HashMap<String, String> = std::env::vars().collect();

    // 删除会破坏颜色输出的变量
    env.remove("NO_COLOR");
    if env.get("FORCE_COLOR").map(String::as_str) == Some("0") {
        env.remove("FORCE_COLOR");
    }

    // 强制注入
    env.insert("TERM".into(), "xterm-256color".into());
    env.insert("COLORTERM".into(), "truecolor".into());
    env.insert("TERM_PROGRAM".into(), "vscode".into());
    env.insert("TERM_PROGRAM_VERSION".into(), app_version.to_string());

    // 默认 locale（仅当未设置时）
    env.entry("LANG".into()).or_insert("en_US.UTF-8".into());
    env.entry("LC_CTYPE".into()).or_insert("en_US.UTF-8".into());

    // PATH 兜底（Unix）
    #[cfg(unix)]
    {
        env.entry("PATH".into())
            .or_insert("/usr/local/bin:/usr/bin:/bin".into());
    }

    env
}
