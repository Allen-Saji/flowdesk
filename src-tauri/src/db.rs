use rusqlite::Connection;
use std::path::PathBuf;
use std::sync::Mutex;

pub struct Database {
    pub conn: Mutex<Connection>,
}

impl Database {
    pub fn new() -> Self {
        let db_path = get_db_path();
        std::fs::create_dir_all(db_path.parent().unwrap()).ok();
        let conn = Connection::open(&db_path).expect("Failed to open database");
        let db = Database {
            conn: Mutex::new(conn),
        };
        db.run_migrations();
        db
    }

    fn run_migrations(&self) {
        let conn = self.conn.lock().unwrap();
        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS auth (
                id INTEGER PRIMARY KEY,
                pin_hash TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS projects (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                description TEXT,
                status TEXT DEFAULT 'active',
                created_at TEXT,
                updated_at TEXT
            );

            CREATE TABLE IF NOT EXISTS tasks (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                project_id INTEGER REFERENCES projects(id) ON DELETE CASCADE,
                title TEXT NOT NULL,
                done INTEGER DEFAULT 0,
                priority INTEGER DEFAULT 0,
                due_date TEXT
            );

            CREATE TABLE IF NOT EXISTS goals (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                title TEXT NOT NULL,
                goal_type TEXT NOT NULL,
                parent_id INTEGER REFERENCES goals(id) ON DELETE SET NULL,
                status TEXT DEFAULT 'pending',
                target_date TEXT,
                progress REAL DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS events (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                title TEXT NOT NULL,
                start_time TEXT NOT NULL,
                end_time TEXT,
                description TEXT,
                source TEXT DEFAULT 'local',
                google_id TEXT
            );

            CREATE TABLE IF NOT EXISTS budget_categories (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                monthly_limit REAL
            );

            CREATE TABLE IF NOT EXISTS expenses (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                category_id INTEGER REFERENCES budget_categories(id),
                amount REAL NOT NULL,
                description TEXT,
                date TEXT NOT NULL,
                entry_type TEXT DEFAULT 'expense'
            );

            CREATE TABLE IF NOT EXISTS time_entries (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                label TEXT,
                start_time TEXT NOT NULL,
                end_time TEXT,
                duration INTEGER,
                date TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS notification_settings (
                id INTEGER PRIMARY KEY,
                deadline_reminder_hours INTEGER DEFAULT 24,
                daily_goal_reminder INTEGER DEFAULT 1,
                timer_interval_minutes INTEGER DEFAULT 25
            );

            INSERT OR IGNORE INTO notification_settings (id, deadline_reminder_hours, daily_goal_reminder, timer_interval_minutes)
            VALUES (1, 24, 1, 25);

            CREATE TABLE IF NOT EXISTS google_tokens (
                id INTEGER PRIMARY KEY,
                access_token TEXT NOT NULL,
                refresh_token TEXT,
                expires_at TEXT
            );

            CREATE TABLE IF NOT EXISTS active_timer (
                id INTEGER PRIMARY KEY,
                label TEXT NOT NULL,
                start_time TEXT NOT NULL
            );
            ",
        )
        .expect("Failed to run migrations");
    }
}

fn get_db_path() -> PathBuf {
    let mut path = dirs::home_dir().expect("Cannot find home directory");
    path.push(".productivityhub");
    path.push("data.db");
    path
}
