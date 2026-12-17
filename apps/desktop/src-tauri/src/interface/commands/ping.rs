// Interface layer - Simple ping command for testing

#[tauri::command]
pub fn ping() -> String {
    "pong".to_string()
}
