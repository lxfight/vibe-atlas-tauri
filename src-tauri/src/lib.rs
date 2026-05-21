// Vibe Atlas - Tauri backend entry point

mod error;
mod legacy;
mod pty;
mod ssh;
mod state;
mod workspace;

use std::sync::Arc;

use state::AppState;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    tauri::Builder::default()
        .manage(AppState::new())
        .setup(|app| {
            log::info!("Vibe Atlas backend initialized");
            let terminals: Arc<state::TerminalMap> = app.state::<AppState>().terminals.clone();
            pty::status::spawn_status_poller(app.handle().clone(), terminals);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            ping,
            pty::terminal_create,
            pty::terminal_input,
            pty::terminal_resize,
            pty::terminal_close,
            workspace::workspace_list,
            workspace::workspace_load,
            workspace::workspace_save,
            workspace::workspace_last_opened,
            workspace::workspace_delete,
            ssh::ssh_list,
            ssh::ssh_save,
            ssh::ssh_delete,
            ssh::ssh_get_password,
            legacy::legacy_check,
            legacy::legacy_import,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[tauri::command]
fn ping() -> &'static str {
    "pong"
}
