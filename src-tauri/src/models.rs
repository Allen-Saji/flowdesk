use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Project {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Task {
    pub id: i64,
    pub project_id: i64,
    pub title: String,
    pub done: i32,
    pub priority: i32,
    pub due_date: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Goal {
    pub id: i64,
    pub title: String,
    pub goal_type: String,
    pub parent_id: Option<i64>,
    pub status: String,
    pub target_date: Option<String>,
    pub progress: f64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Event {
    pub id: i64,
    pub title: String,
    pub start_time: String,
    pub end_time: Option<String>,
    pub description: Option<String>,
    pub source: String,
    pub google_id: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct BudgetCategory {
    pub id: i64,
    pub name: String,
    pub monthly_limit: Option<f64>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Expense {
    pub id: i64,
    pub category_id: Option<i64>,
    pub amount: f64,
    pub description: Option<String>,
    pub date: String,
    pub entry_type: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TimeEntry {
    pub id: i64,
    pub label: Option<String>,
    pub start_time: String,
    pub end_time: Option<String>,
    pub duration: Option<i64>,
    pub date: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct NotificationSettings {
    pub id: i64,
    pub deadline_reminder_hours: i64,
    pub daily_goal_reminder: i32,
    pub timer_interval_minutes: i64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DashboardStats {
    pub active_projects: i64,
    pub pending_tasks: i64,
    pub today_goals: i64,
    pub completed_goals_today: i64,
    pub today_hours: i64,
    pub month_expenses: f64,
    pub upcoming_events: i64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TimerState {
    pub label: String,
    pub start_time: String,
}
