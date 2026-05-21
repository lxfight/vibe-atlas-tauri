// Vibe Atlas - Tauri backend entry point

mod error;
mod legacy;
mod pty;
mod ssh;
mod state;
mod workspace;

use std::sync::Arc;

use state::AppState;
use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    Manager, RunEvent, WindowEvent
};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    tauri::Builder::default()
        .manage(AppState::new())
        .setup(|app| {
            log::info!("Vibe Atlas backend initialized");
            let terminals: Arc<state::TerminalMap> = app.state::<AppState>().terminals.clone();
            pty::status::spawn_status_poller(app.handle().clone(), terminals);

            // 创建系统托盘
            let show_item = MenuItem::with_id(app, "show", "显示窗口", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_item, &quit_item])?;

            let _tray = TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                    "quit" => {
                        std::process::exit(0);
                    }
                    _ => {}
                })
                .build(app)?;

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
        .build(tauri::generate_context!())
        .expect("error while running tauri application")
        .run(|app_handle, event| {
            if let RunEvent::WindowEvent {
                label: _,
                event: WindowEvent::CloseRequested { api, .. },
                ..
            } = event
            {
                // 关闭窗口时隐藏到托盘
                api.prevent_close();
                if let Some(window) = app_handle.get_webview_window("main") {
                    let _ = window.hide();
                }
            }
        });
}

#[tauri::command]
fn ping() -> &'static str {
    "pong"
}
