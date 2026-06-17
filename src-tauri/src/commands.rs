use tauri::{Emitter, Manager};

const MAIN_LABEL: &str = "main";
const MINI_LABEL: &str = "mini";
const MAIN_VISIBLE_EVENT: &str = "mini-player:main-visible";

pub fn is_main_window_visible(app: &tauri::AppHandle) -> bool {
    app.get_webview_window(MAIN_LABEL)
        .map(|w| w.is_visible().unwrap_or(false))
        .unwrap_or(false)
}

pub fn emit_main_visible(app: &tauri::AppHandle) {
    let visible = is_main_window_visible(app);
    let _ = app.emit_to(MINI_LABEL, MAIN_VISIBLE_EVENT, visible);
}

pub fn show_main_window(app: &tauri::AppHandle) -> Result<(), String> {
    if let Some(main) = app.get_webview_window(MAIN_LABEL) {
        main.show().map_err(|e| e.to_string())?;
        main.set_focus().map_err(|e| e.to_string())?;
    }
    emit_main_visible(app);
    Ok(())
}

#[tauri::command]
pub fn mini_player_show_main(app: tauri::AppHandle) -> Result<(), String> {
    show_main_window(&app)
}

#[tauri::command]
pub fn mini_player_request_sync(app: tauri::AppHandle) -> Result<(), String> {
    app.emit_to(MAIN_LABEL, "mini-player:request-sync", ())
        .map_err(|e| e.to_string())?;
    emit_main_visible(&app);
    Ok(())
}

#[tauri::command]
pub fn mini_player_toggle_play(app: tauri::AppHandle) -> Result<(), String> {
    app.emit_to(
        MAIN_LABEL,
        "mini-player:action",
        serde_json::json!({ "action": "togglePlay" }),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn mini_player_restore_or_clear(app: tauri::AppHandle) -> Result<(), String> {
    app.emit_to(
        MAIN_LABEL,
        "mini-player:action",
        serde_json::json!({ "action": "restoreOrClear" }),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn mini_player_unselect(app: tauri::AppHandle, sound_id: String) -> Result<(), String> {
    app.emit_to(
        MAIN_LABEL,
        "mini-player:action",
        serde_json::json!({
            "action": "unselect",
            "soundId": sound_id,
        }),
    )
    .map_err(|e| e.to_string())
}
