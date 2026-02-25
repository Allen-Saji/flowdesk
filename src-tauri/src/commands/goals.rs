use crate::db::Database;
use crate::models::Goal;
use tauri::State;

#[tauri::command]
pub fn get_goals(db: State<Database>) -> Result<Vec<Goal>, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare("SELECT id, title, goal_type, parent_id, status, target_date, progress FROM goals ORDER BY goal_type, id")
        .map_err(|e| e.to_string())?;
    let goals = stmt
        .query_map([], |row| {
            Ok(Goal {
                id: row.get(0)?,
                title: row.get(1)?,
                goal_type: row.get(2)?,
                parent_id: row.get(3)?,
                status: row.get(4)?,
                target_date: row.get(5)?,
                progress: row.get(6)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    Ok(goals)
}

#[tauri::command]
pub fn create_goal(db: State<Database>, title: String, goal_type: String, parent_id: Option<i64>, target_date: Option<String>) -> Result<i64, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO goals (title, goal_type, parent_id, status, target_date, progress) VALUES (?1, ?2, ?3, 'pending', ?4, 0)",
        rusqlite::params![title, goal_type, parent_id, target_date],
    )
    .map_err(|e| e.to_string())?;
    Ok(conn.last_insert_rowid())
}

#[tauri::command]
pub fn update_goal(db: State<Database>, id: i64, title: String, status: String, progress: f64, target_date: Option<String>) -> Result<(), String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "UPDATE goals SET title = ?1, status = ?2, progress = ?3, target_date = ?4 WHERE id = ?5",
        rusqlite::params![title, status, progress, target_date, id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn delete_goal(db: State<Database>, id: i64) -> Result<(), String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    // Unlink children first
    conn.execute("UPDATE goals SET parent_id = NULL WHERE parent_id = ?1", [id])
        .map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM goals WHERE id = ?1", [id])
        .map_err(|e| e.to_string())?;
    Ok(())
}
