use crate::db::Database;
use crate::models::{BudgetCategory, Expense};
use std::collections::HashMap;
use tauri::State;

#[tauri::command]
pub fn get_categories(db: State<Database>) -> Result<Vec<BudgetCategory>, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare("SELECT id, name, monthly_limit FROM budget_categories ORDER BY name")
        .map_err(|e| e.to_string())?;
    let cats = stmt
        .query_map([], |row| {
            Ok(BudgetCategory {
                id: row.get(0)?,
                name: row.get(1)?,
                monthly_limit: row.get(2)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    Ok(cats)
}

#[tauri::command]
pub fn create_category(db: State<Database>, name: String, monthly_limit: Option<f64>) -> Result<i64, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO budget_categories (name, monthly_limit) VALUES (?1, ?2)",
        rusqlite::params![name, monthly_limit],
    )
    .map_err(|e| e.to_string())?;
    Ok(conn.last_insert_rowid())
}

#[tauri::command]
pub fn delete_category(db: State<Database>, id: i64) -> Result<(), String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM budget_categories WHERE id = ?1", [id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn get_expenses(db: State<Database>, month: String) -> Result<Vec<Expense>, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    let pattern = format!("{}%", month);
    let mut stmt = conn
        .prepare("SELECT id, category_id, amount, description, date, entry_type FROM expenses WHERE date LIKE ?1 ORDER BY date DESC")
        .map_err(|e| e.to_string())?;
    let expenses = stmt
        .query_map([&pattern], |row| {
            Ok(Expense {
                id: row.get(0)?,
                category_id: row.get(1)?,
                amount: row.get(2)?,
                description: row.get(3)?,
                date: row.get(4)?,
                entry_type: row.get(5)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    Ok(expenses)
}

#[tauri::command]
pub fn create_expense(db: State<Database>, category_id: i64, amount: f64, description: Option<String>, date: String, entry_type: String) -> Result<i64, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO expenses (category_id, amount, description, date, entry_type) VALUES (?1, ?2, ?3, ?4, ?5)",
        rusqlite::params![category_id, amount, description, date, entry_type],
    )
    .map_err(|e| e.to_string())?;
    Ok(conn.last_insert_rowid())
}

#[tauri::command]
pub fn delete_expense(db: State<Database>, id: i64) -> Result<(), String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM expenses WHERE id = ?1", [id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn import_csv(db: State<Database>, csv_content: String, column_mapping: HashMap<String, usize>) -> Result<i64, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(false)
        .from_reader(csv_content.as_bytes());

    let date_col = column_mapping.get("date").copied().unwrap_or(0);
    let amount_col = column_mapping.get("amount").copied().unwrap_or(1);
    let desc_col = column_mapping.get("description").copied().unwrap_or(2);

    let mut count: i64 = 0;
    for result in reader.records() {
        let record = result.map_err(|e| e.to_string())?;
        let date = record.get(date_col).unwrap_or("").trim().to_string();
        let amount: f64 = record
            .get(amount_col)
            .unwrap_or("0")
            .trim()
            .parse()
            .unwrap_or(0.0);
        let desc = record.get(desc_col).unwrap_or("").trim().to_string();

        if amount != 0.0 && !date.is_empty() {
            let entry_type = if amount >= 0.0 { "expense" } else { "income" };
            conn.execute(
                "INSERT INTO expenses (amount, description, date, entry_type) VALUES (?1, ?2, ?3, ?4)",
                rusqlite::params![amount.abs(), desc, date, entry_type],
            )
            .map_err(|e| e.to_string())?;
            count += 1;
        }
    }
    Ok(count)
}
