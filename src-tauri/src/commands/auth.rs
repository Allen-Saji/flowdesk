use crate::db::Database;
use tauri::State;

#[tauri::command]
pub fn check_has_pin(db: State<Database>) -> Result<bool, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM auth", [], |row| row.get(0))
        .map_err(|e| e.to_string())?;
    Ok(count > 0)
}

#[tauri::command]
pub fn set_pin(db: State<Database>, pin: String) -> Result<(), String> {
    let hash = bcrypt::hash(&pin, 10).map_err(|e| e.to_string())?;
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM auth", [])
        .map_err(|e| e.to_string())?;
    conn.execute("INSERT INTO auth (id, pin_hash) VALUES (1, ?1)", [&hash])
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn verify_pin(db: State<Database>, pin: String) -> Result<bool, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    let hash: String = conn
        .query_row("SELECT pin_hash FROM auth WHERE id = 1", [], |row| {
            row.get(0)
        })
        .map_err(|e| e.to_string())?;
    bcrypt::verify(&pin, &hash).map_err(|e| e.to_string())
}
