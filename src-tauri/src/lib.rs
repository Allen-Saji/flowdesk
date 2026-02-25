pub mod commands;
pub mod db;
pub mod google_calendar;
pub mod models;
pub mod notifications;

use db::Database;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let db = Database::new();

    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_shell::init())
        .manage(db)
        .invoke_handler(tauri::generate_handler![
            // Auth
            commands::auth::check_has_pin,
            commands::auth::set_pin,
            commands::auth::verify_pin,
            // Projects
            commands::projects::get_projects,
            commands::projects::create_project,
            commands::projects::update_project,
            commands::projects::delete_project,
            // Tasks
            commands::tasks::get_tasks,
            commands::tasks::create_task,
            commands::tasks::update_task,
            commands::tasks::delete_task,
            // Goals
            commands::goals::get_goals,
            commands::goals::create_goal,
            commands::goals::update_goal,
            commands::goals::delete_goal,
            // Calendar
            commands::calendar::get_events,
            commands::calendar::create_event,
            commands::calendar::update_event,
            commands::calendar::delete_event,
            // Google Calendar
            google_calendar::start_google_auth,
            google_calendar::import_google_events,
            // Budget
            commands::budget::get_categories,
            commands::budget::create_category,
            commands::budget::delete_category,
            commands::budget::get_expenses,
            commands::budget::create_expense,
            commands::budget::delete_expense,
            commands::budget::import_csv,
            // Timer
            commands::timer::get_time_entries,
            commands::timer::create_time_entry,
            commands::timer::delete_time_entry,
            commands::timer::start_timer,
            commands::timer::stop_timer,
            // Export
            commands::export::export_json,
            commands::export::export_csv,
            // Notifications & Dashboard
            notifications::get_notification_settings,
            notifications::update_notification_settings,
            notifications::get_dashboard_stats,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
