import { invoke } from "@tauri-apps/api/core";

// Auth
export const checkHasPin = () => invoke("check_has_pin");
export const setPin = (pin) => invoke("set_pin", { pin });
export const verifyPin = (pin) => invoke("verify_pin", { pin });

// Projects
export const getProjects = () => invoke("get_projects");
export const createProject = (name, description) => invoke("create_project", { name, description });
export const updateProject = (id, name, description, status) => invoke("update_project", { id, name, description, status });
export const deleteProject = (id) => invoke("delete_project", { id });

// Tasks
export const getTasks = (projectId) => invoke("get_tasks", { projectId });
export const createTask = (projectId, title, priority, dueDate) => invoke("create_task", { projectId, title, priority, dueDate });
export const updateTask = (id, title, done, priority, dueDate) => invoke("update_task", { id, title, done, priority, dueDate });
export const deleteTask = (id) => invoke("delete_task", { id });

// Goals
export const getGoals = () => invoke("get_goals");
export const createGoal = (title, goalType, parentId, targetDate) => invoke("create_goal", { title, goalType, parentId, targetDate });
export const updateGoal = (id, title, status, progress, targetDate) => invoke("update_goal", { id, title, status, progress, targetDate });
export const deleteGoal = (id) => invoke("delete_goal", { id });

// Calendar
export const getEvents = (startDate, endDate) => invoke("get_events", { startDate, endDate });
export const createEvent = (title, startTime, endTime, description) => invoke("create_event", { title, startTime, endTime, description });
export const updateEvent = (id, title, startTime, endTime, description) => invoke("update_event", { id, title, startTime, endTime, description });
export const deleteEvent = (id) => invoke("delete_event", { id });
export const startGoogleAuth = () => invoke("start_google_auth");
export const importGoogleEvents = () => invoke("import_google_events");

// Budget
export const getCategories = () => invoke("get_categories");
export const createCategory = (name, monthlyLimit) => invoke("create_category", { name, monthlyLimit });
export const deleteCategory = (id) => invoke("delete_category", { id });
export const getExpenses = (month) => invoke("get_expenses", { month });
export const createExpense = (categoryId, amount, description, date, entryType) => invoke("create_expense", { categoryId, amount, description, date, entryType });
export const deleteExpense = (id) => invoke("delete_expense", { id });
export const importCsv = (csvContent, columnMapping) => invoke("import_csv", { csvContent, columnMapping });

// Timer
export const getTimeEntries = (date) => invoke("get_time_entries", { date });
export const createTimeEntry = (label, startTime, endTime, duration, date) => invoke("create_time_entry", { label, startTime, endTime, duration, date });
export const deleteTimeEntry = (id) => invoke("delete_time_entry", { id });
export const startTimer = (label) => invoke("start_timer", { label });
export const stopTimer = () => invoke("stop_timer");

// Export
export const exportJson = () => invoke("export_json");
export const exportCsv = (module) => invoke("export_csv", { module: module });

// Notifications
export const getNotificationSettings = () => invoke("get_notification_settings");
export const updateNotificationSettings = (deadlineReminderHours, dailyGoalReminder, timerIntervalMinutes) =>
  invoke("update_notification_settings", { deadlineReminderHours, dailyGoalReminder, timerIntervalMinutes });

// Dashboard
export const getDashboardStats = () => invoke("get_dashboard_stats");
