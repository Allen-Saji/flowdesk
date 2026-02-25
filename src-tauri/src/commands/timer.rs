use crate::db::Database;
use crate::models::{TimeEntry, TimerState};
use tauri::State;

#[tauri::command]
pub fn get_time_entries(db: State<Database>, date: String) -> Result<Vec<TimeEntry>, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare("SELECT id, label, start_time, end_time, duration, date FROM time_entries WHERE date = ?1 ORDER BY start_time DESC")
        .map_err(|e| e.to_string())?;
    let entries = stmt
        .query_map([&date], |row| {
            Ok(TimeEntry {
                id: row.get(0)?,
                label: row.get(1)?,
                start_time: row.get(2)?,
                end_time: row.get(3)?,
                duration: row.get(4)?,
                date: row.get(5)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    Ok(entries)
}

#[tauri::command]
pub fn create_time_entry(db: State<Database>, label: Option<String>, start_time: String, end_time: Option<String>, duration: i64, date: String) -> Result<i64, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO time_entries (label, start_time, end_time, duration, date) VALUES (?1, ?2, ?3, ?4, ?5)",
        rusqlite::params![label, start_time, end_time, duration, date],
    )
    .map_err(|e| e.to_string())?;
    Ok(conn.last_insert_rowid())
}

#[tauri::command]
pub fn delete_time_entry(db: State<Database>, id: i64) -> Result<(), String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM time_entries WHERE id = ?1", [id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn start_timer(db: State<Database>, label: String) -> Result<TimerState, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    let now = chrono::Utc::now().to_rfc3339();
    conn.execute("DELETE FROM active_timer", [])
        .map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO active_timer (id, label, start_time) VALUES (1, ?1, ?2)",
        rusqlite::params![label, now],
    )
    .map_err(|e| e.to_string())?;
    Ok(TimerState {
        label,
        start_time: now,
    })
}

#[tauri::command]
pub fn stop_timer(db: State<Database>) -> Result<Option<TimeEntry>, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;

    let timer: Option<TimerState> = conn
        .query_row(
            "SELECT label, start_time FROM active_timer WHERE id = 1",
            [],
            |row| {
                Ok(TimerState {
                    label: row.get(0)?,
                    start_time: row.get(1)?,
                })
            },
        )
        .ok();

    if let Some(timer) = timer {
        let now = chrono::Utc::now();
        let start = chrono::DateTime::parse_from_rfc3339(&timer.start_time)
            .map_err(|e| e.to_string())?;
        let duration = (now - start.with_timezone(&chrono::Utc)).num_seconds();
        let today = now.format("%Y-%m-%d").to_string();
        let now_str = now.to_rfc3339();

        conn.execute(
            "INSERT INTO time_entries (label, start_time, end_time, duration, date) VALUES (?1, ?2, ?3, ?4, ?5)",
            rusqlite::params![timer.label, timer.start_time, now_str, duration, today],
        )
        .map_err(|e| e.to_string())?;

        let id = conn.last_insert_rowid();
        conn.execute("DELETE FROM active_timer", [])
            .map_err(|e| e.to_string())?;

        Ok(Some(TimeEntry {
            id,
            label: Some(timer.label),
            start_time: timer.start_time,
            end_time: Some(now_str),
            duration: Some(duration),
            date: today,
        }))
    } else {
        Ok(None)
    }
}
