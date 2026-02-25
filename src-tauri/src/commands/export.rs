use crate::db::Database;
use std::path::PathBuf;
use tauri::State;

fn export_dir() -> PathBuf {
    let mut path = dirs::home_dir().expect("Cannot find home directory");
    path.push(".productivityhub");
    path.push("exports");
    std::fs::create_dir_all(&path).ok();
    path
}

#[tauri::command]
pub fn export_json(db: State<Database>) -> Result<String, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    let mut data = serde_json::Map::new();

    // Projects
    let mut stmt = conn.prepare("SELECT id, name, description, status, created_at, updated_at FROM projects").map_err(|e| e.to_string())?;
    let projects: Vec<serde_json::Value> = stmt.query_map([], |row| {
        Ok(serde_json::json!({
            "id": row.get::<_, i64>(0)?,
            "name": row.get::<_, String>(1)?,
            "description": row.get::<_, Option<String>>(2)?,
            "status": row.get::<_, String>(3)?,
            "created_at": row.get::<_, String>(4)?,
            "updated_at": row.get::<_, String>(5)?,
        }))
    }).map_err(|e| e.to_string())?.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())?;
    data.insert("projects".into(), serde_json::Value::Array(projects));

    // Tasks
    let mut stmt = conn.prepare("SELECT id, project_id, title, done, priority, due_date FROM tasks").map_err(|e| e.to_string())?;
    let tasks: Vec<serde_json::Value> = stmt.query_map([], |row| {
        Ok(serde_json::json!({
            "id": row.get::<_, i64>(0)?,
            "project_id": row.get::<_, i64>(1)?,
            "title": row.get::<_, String>(2)?,
            "done": row.get::<_, i32>(3)?,
            "priority": row.get::<_, i32>(4)?,
            "due_date": row.get::<_, Option<String>>(5)?,
        }))
    }).map_err(|e| e.to_string())?.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())?;
    data.insert("tasks".into(), serde_json::Value::Array(tasks));

    // Goals
    let mut stmt = conn.prepare("SELECT id, title, goal_type, parent_id, status, target_date, progress FROM goals").map_err(|e| e.to_string())?;
    let goals: Vec<serde_json::Value> = stmt.query_map([], |row| {
        Ok(serde_json::json!({
            "id": row.get::<_, i64>(0)?,
            "title": row.get::<_, String>(1)?,
            "goal_type": row.get::<_, String>(2)?,
            "parent_id": row.get::<_, Option<i64>>(3)?,
            "status": row.get::<_, String>(4)?,
            "target_date": row.get::<_, Option<String>>(5)?,
            "progress": row.get::<_, f64>(6)?,
        }))
    }).map_err(|e| e.to_string())?.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())?;
    data.insert("goals".into(), serde_json::Value::Array(goals));

    // Events
    let mut stmt = conn.prepare("SELECT id, title, start_time, end_time, description, source, google_id FROM events").map_err(|e| e.to_string())?;
    let events: Vec<serde_json::Value> = stmt.query_map([], |row| {
        Ok(serde_json::json!({
            "id": row.get::<_, i64>(0)?,
            "title": row.get::<_, String>(1)?,
            "start_time": row.get::<_, String>(2)?,
            "end_time": row.get::<_, Option<String>>(3)?,
            "description": row.get::<_, Option<String>>(4)?,
            "source": row.get::<_, String>(5)?,
            "google_id": row.get::<_, Option<String>>(6)?,
        }))
    }).map_err(|e| e.to_string())?.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())?;
    data.insert("events".into(), serde_json::Value::Array(events));

    // Expenses
    let mut stmt = conn.prepare("SELECT id, category_id, amount, description, date, entry_type FROM expenses").map_err(|e| e.to_string())?;
    let expenses: Vec<serde_json::Value> = stmt.query_map([], |row| {
        Ok(serde_json::json!({
            "id": row.get::<_, i64>(0)?,
            "category_id": row.get::<_, Option<i64>>(1)?,
            "amount": row.get::<_, f64>(2)?,
            "description": row.get::<_, Option<String>>(3)?,
            "date": row.get::<_, String>(4)?,
            "entry_type": row.get::<_, String>(5)?,
        }))
    }).map_err(|e| e.to_string())?.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())?;
    data.insert("expenses".into(), serde_json::Value::Array(expenses));

    // Time entries
    let mut stmt = conn.prepare("SELECT id, label, start_time, end_time, duration, date FROM time_entries").map_err(|e| e.to_string())?;
    let time_entries: Vec<serde_json::Value> = stmt.query_map([], |row| {
        Ok(serde_json::json!({
            "id": row.get::<_, i64>(0)?,
            "label": row.get::<_, Option<String>>(1)?,
            "start_time": row.get::<_, String>(2)?,
            "end_time": row.get::<_, Option<String>>(3)?,
            "duration": row.get::<_, Option<i64>>(4)?,
            "date": row.get::<_, String>(5)?,
        }))
    }).map_err(|e| e.to_string())?.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())?;
    data.insert("time_entries".into(), serde_json::Value::Array(time_entries));

    let json = serde_json::to_string_pretty(&data).map_err(|e| e.to_string())?;
    let mut path = export_dir();
    let timestamp = chrono::Utc::now().format("%Y%m%d_%H%M%S");
    path.push(format!("backup_{}.json", timestamp));
    std::fs::write(&path, &json).map_err(|e| e.to_string())?;
    Ok(path.to_string_lossy().to_string())
}

#[tauri::command]
pub fn export_csv(db: State<Database>, module: String) -> Result<String, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    let mut path = export_dir();
    let timestamp = chrono::Utc::now().format("%Y%m%d_%H%M%S");
    path.push(format!("{}_{}.csv", module, timestamp));

    let mut wtr = csv::Writer::from_path(&path).map_err(|e| e.to_string())?;

    match module.as_str() {
        "projects" => {
            wtr.write_record(["id", "name", "description", "status", "created_at", "updated_at"]).map_err(|e| e.to_string())?;
            let mut stmt = conn.prepare("SELECT id, name, description, status, created_at, updated_at FROM projects").map_err(|e| e.to_string())?;
            let mut rows = stmt.query([]).map_err(|e| e.to_string())?;
            while let Some(row) = rows.next().map_err(|e| e.to_string())? {
                wtr.write_record(&[
                    row.get::<_, i64>(0).unwrap_or(0).to_string(),
                    row.get::<_, String>(1).unwrap_or_default(),
                    row.get::<_, Option<String>>(2).unwrap_or(None).unwrap_or_default(),
                    row.get::<_, String>(3).unwrap_or_default(),
                    row.get::<_, String>(4).unwrap_or_default(),
                    row.get::<_, String>(5).unwrap_or_default(),
                ]).map_err(|e| e.to_string())?;
            }
        }
        "expenses" => {
            wtr.write_record(["id", "category_id", "amount", "description", "date", "entry_type"]).map_err(|e| e.to_string())?;
            let mut stmt = conn.prepare("SELECT id, category_id, amount, description, date, entry_type FROM expenses").map_err(|e| e.to_string())?;
            let mut rows = stmt.query([]).map_err(|e| e.to_string())?;
            while let Some(row) = rows.next().map_err(|e| e.to_string())? {
                wtr.write_record(&[
                    row.get::<_, i64>(0).unwrap_or(0).to_string(),
                    row.get::<_, Option<i64>>(1).unwrap_or(None).map(|v| v.to_string()).unwrap_or_default(),
                    row.get::<_, f64>(2).unwrap_or(0.0).to_string(),
                    row.get::<_, Option<String>>(3).unwrap_or(None).unwrap_or_default(),
                    row.get::<_, String>(4).unwrap_or_default(),
                    row.get::<_, String>(5).unwrap_or_default(),
                ]).map_err(|e| e.to_string())?;
            }
        }
        "time_entries" => {
            wtr.write_record(["id", "label", "start_time", "end_time", "duration", "date"]).map_err(|e| e.to_string())?;
            let mut stmt = conn.prepare("SELECT id, label, start_time, end_time, duration, date FROM time_entries").map_err(|e| e.to_string())?;
            let mut rows = stmt.query([]).map_err(|e| e.to_string())?;
            while let Some(row) = rows.next().map_err(|e| e.to_string())? {
                wtr.write_record(&[
                    row.get::<_, i64>(0).unwrap_or(0).to_string(),
                    row.get::<_, Option<String>>(1).unwrap_or(None).unwrap_or_default(),
                    row.get::<_, String>(2).unwrap_or_default(),
                    row.get::<_, Option<String>>(3).unwrap_or(None).unwrap_or_default(),
                    row.get::<_, Option<i64>>(4).unwrap_or(None).map(|v| v.to_string()).unwrap_or_default(),
                    row.get::<_, String>(5).unwrap_or_default(),
                ]).map_err(|e| e.to_string())?;
            }
        }
        "goals" => {
            wtr.write_record(["id", "title", "goal_type", "parent_id", "status", "target_date", "progress"]).map_err(|e| e.to_string())?;
            let mut stmt = conn.prepare("SELECT id, title, goal_type, parent_id, status, target_date, progress FROM goals").map_err(|e| e.to_string())?;
            let mut rows = stmt.query([]).map_err(|e| e.to_string())?;
            while let Some(row) = rows.next().map_err(|e| e.to_string())? {
                wtr.write_record(&[
                    row.get::<_, i64>(0).unwrap_or(0).to_string(),
                    row.get::<_, String>(1).unwrap_or_default(),
                    row.get::<_, String>(2).unwrap_or_default(),
                    row.get::<_, Option<i64>>(3).unwrap_or(None).map(|v| v.to_string()).unwrap_or_default(),
                    row.get::<_, String>(4).unwrap_or_default(),
                    row.get::<_, Option<String>>(5).unwrap_or(None).unwrap_or_default(),
                    row.get::<_, f64>(6).unwrap_or(0.0).to_string(),
                ]).map_err(|e| e.to_string())?;
            }
        }
        _ => return Err(format!("Unknown module: {}", module)),
    }

    wtr.flush().map_err(|e| e.to_string())?;
    Ok(path.to_string_lossy().to_string())
}
