mod commands;

#[cfg(target_os = "macos")]
mod macos_menu_bar;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut builder = tauri::Builder::default().invoke_handler(tauri::generate_handler![
        commands::mini_player_request_sync,
        commands::mini_player_toggle_play,
        commands::mini_player_restore_or_clear,
        commands::mini_player_unselect,
    ]);

    #[cfg(target_os = "macos")]
    {
        builder = builder.setup(|app| {
            macos_menu_bar::setup_menu_bar(app.handle())?;
            Ok(())
        });
    }

    builder
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
