mod commands;

#[cfg(target_os = "macos")]
mod macos_menu_bar;

use tauri::{Manager, RunEvent, WindowEvent};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut builder = tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            commands::mini_player_request_sync,
            commands::mini_player_toggle_play,
            commands::mini_player_restore_or_clear,
            commands::mini_player_unselect,
            commands::mini_player_show_main,
        ])
        .on_window_event(|window, event| {
            if window.label() != "main" {
                return;
            }
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
                commands::emit_main_visible(window.app_handle());
            }
        });

    #[cfg(target_os = "macos")]
    {
        builder = builder.setup(|app| {
            macos_menu_bar::setup_menu_bar(app.handle())?;
            Ok(())
        });
    }

    builder
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app, event| {
            #[cfg(target_os = "macos")]
            if matches!(event, RunEvent::Reopen { .. }) {
                let _ = commands::show_main_window(app);
            }
        });
}
