use crate::db::Database;
use crate::models::NotificationSettings;
use tauri::State;

#[tauri::command]
pub fn get_notification_settings(db: State<Database>) -> Result<NotificationSettings, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    conn.query_row(
        "SELECT id, deadline_reminder_hours, daily_goal_reminder, timer_interval_minutes FROM notification_settings WHERE id = 1",
        [],
        |row| {
            Ok(NotificationSettings {
                id: row.get(0)?,
                deadline_reminder_hours: row.get(1)?,
                daily_goal_reminder: row.get(2)?,
                timer_interval_minutes: row.get(3)?,
            })
        },
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_notification_settings(
    db: State<Database>,
    deadline_reminder_hours: i64,
    daily_goal_reminder: i32,
    timer_interval_minutes: i64,
) -> Result<(), String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "UPDATE notification_settings SET deadline_reminder_hours = ?1, daily_goal_reminder = ?2, timer_interval_minutes = ?3 WHERE id = 1",
        rusqlite::params![deadline_reminder_hours, daily_goal_reminder, timer_interval_minutes],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn get_dashboard_stats(db: State<Database>) -> Result<crate::models::DashboardStats, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    let today = chrono::Utc::now().format("%Y-%m-%d").to_string();
    let month = chrono::Utc::now().format("%Y-%m").to_string();

    let active_projects: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM projects WHERE status = 'active'",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);

    let pending_tasks: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM tasks WHERE done = 0",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);

    let today_goals: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM goals WHERE goal_type = 'daily' AND (target_date = ?1 OR target_date IS NULL)",
            [&today],
            |row| row.get(0),
        )
        .unwrap_or(0);

    let completed_goals_today: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM goals WHERE goal_type = 'daily' AND status = 'completed' AND (target_date = ?1 OR target_date IS NULL)",
            [&today],
            |row| row.get(0),
        )
        .unwrap_or(0);

    let today_hours: i64 = conn
        .query_row(
            "SELECT COALESCE(SUM(duration), 0) FROM time_entries WHERE date = ?1",
            [&today],
            |row| row.get(0),
        )
        .unwrap_or(0);

    let month_pattern = format!("{}%", month);
    let month_expenses: f64 = conn
        .query_row(
            "SELECT COALESCE(SUM(amount), 0) FROM expenses WHERE date LIKE ?1 AND entry_type = 'expense'",
            [&month_pattern],
            |row| row.get(0),
        )
        .unwrap_or(0.0);

    let upcoming_events: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM events WHERE start_time >= ?1",
            [&chrono::Utc::now().to_rfc3339()],
            |row| row.get(0),
        )
        .unwrap_or(0);

    Ok(crate::models::DashboardStats {
        active_projects,
        pending_tasks,
        today_goals,
        completed_goals_today,
        today_hours,
        month_expenses,
        upcoming_events,
    })
}
