use crate::db::Database;
use crate::models::Task;
use tauri::State;

#[tauri::command]
pub fn get_tasks(db: State<Database>, project_id: i64) -> Result<Vec<Task>, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare("SELECT id, project_id, title, done, priority, due_date FROM tasks WHERE project_id = ?1 ORDER BY done ASC, priority DESC, id ASC")
        .map_err(|e| e.to_string())?;
    let tasks = stmt
        .query_map([project_id], |row| {
            Ok(Task {
                id: row.get(0)?,
                project_id: row.get(1)?,
                title: row.get(2)?,
                done: row.get(3)?,
                priority: row.get(4)?,
                due_date: row.get(5)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    Ok(tasks)
}

#[tauri::command]
pub fn create_task(db: State<Database>, project_id: i64, title: String, priority: i32, due_date: Option<String>) -> Result<i64, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO tasks (project_id, title, done, priority, due_date) VALUES (?1, ?2, 0, ?3, ?4)",
        rusqlite::params![project_id, title, priority, due_date],
    )
    .map_err(|e| e.to_string())?;
    Ok(conn.last_insert_rowid())
}

#[tauri::command]
pub fn update_task(db: State<Database>, id: i64, title: String, done: i32, priority: i32, due_date: Option<String>) -> Result<(), String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "UPDATE tasks SET title = ?1, done = ?2, priority = ?3, due_date = ?4 WHERE id = ?5",
        rusqlite::params![title, done, priority, due_date, id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn delete_task(db: State<Database>, id: i64) -> Result<(), String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM tasks WHERE id = ?1", [id])
        .map_err(|e| e.to_string())?;
    Ok(())
}
