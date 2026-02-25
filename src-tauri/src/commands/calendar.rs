use crate::db::Database;
use crate::models::Event;
use tauri::State;

#[tauri::command]
pub fn get_events(db: State<Database>, start_date: String, end_date: String) -> Result<Vec<Event>, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare("SELECT id, title, start_time, end_time, description, source, google_id FROM events WHERE start_time >= ?1 AND start_time <= ?2 ORDER BY start_time")
        .map_err(|e| e.to_string())?;
    let events = stmt
        .query_map(rusqlite::params![start_date, end_date], |row| {
            Ok(Event {
                id: row.get(0)?,
                title: row.get(1)?,
                start_time: row.get(2)?,
                end_time: row.get(3)?,
                description: row.get(4)?,
                source: row.get(5)?,
                google_id: row.get(6)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    Ok(events)
}

#[tauri::command]
pub fn create_event(db: State<Database>, title: String, start_time: String, end_time: Option<String>, description: Option<String>) -> Result<i64, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO events (title, start_time, end_time, description, source) VALUES (?1, ?2, ?3, ?4, 'local')",
        rusqlite::params![title, start_time, end_time, description],
    )
    .map_err(|e| e.to_string())?;
    Ok(conn.last_insert_rowid())
}

#[tauri::command]
pub fn update_event(db: State<Database>, id: i64, title: String, start_time: String, end_time: Option<String>, description: Option<String>) -> Result<(), String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "UPDATE events SET title = ?1, start_time = ?2, end_time = ?3, description = ?4 WHERE id = ?5 AND source = 'local'",
        rusqlite::params![title, start_time, end_time, description, id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn delete_event(db: State<Database>, id: i64) -> Result<(), String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM events WHERE id = ?1 AND source = 'local'", [id])
        .map_err(|e| e.to_string())?;
    Ok(())
}
