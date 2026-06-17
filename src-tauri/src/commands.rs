use tauri::Emitter;

const MAIN_LABEL: &str = "main";

#[tauri::command]
pub fn mini_player_request_sync(app: tauri::AppHandle) -> Result<(), String> {
    app.emit_to(MAIN_LABEL, "mini-player:request-sync", ())
        .map_err(|e| e.to_string())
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
