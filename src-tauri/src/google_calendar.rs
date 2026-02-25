use crate::db::Database;
use tauri::State;

// Google Calendar OAuth2 configuration
// Users need to set up their own Google Cloud project and provide client_id/secret
const GOOGLE_AUTH_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
const GOOGLE_TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const GOOGLE_CALENDAR_API: &str = "https://www.googleapis.com/calendar/v3";
const REDIRECT_URI: &str = "http://localhost:8234/callback";

#[tauri::command]
pub async fn start_google_auth(db: State<'_, Database>) -> Result<String, String> {
    // In production, client_id/secret would come from config file
    // For now, return the auth URL that the user would need to visit
    let config_path = dirs::home_dir()
        .ok_or("Cannot find home directory")?
        .join(".productivityhub")
        .join("google_credentials.json");

    if !config_path.exists() {
        return Err(
            "Google credentials not found. Please create ~/.productivityhub/google_credentials.json with your client_id and client_secret.".into()
        );
    }

    let creds: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(&config_path).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;

    let client_id = creds["client_id"]
        .as_str()
        .ok_or("Missing client_id in credentials file")?;

    let auth_url = format!(
        "{}?client_id={}&redirect_uri={}&response_type=code&scope=https://www.googleapis.com/auth/calendar.readonly&access_type=offline",
        GOOGLE_AUTH_URL,
        client_id,
        REDIRECT_URI
    );

    // Start a local server to receive the callback
    let client_secret = creds["client_secret"]
        .as_str()
        .ok_or("Missing client_secret")?
        .to_string();
    let client_id = client_id.to_string();

    // Open the browser
    open::that(&auth_url).map_err(|e| e.to_string())?;

    // Listen for the OAuth callback
    let listener = tokio::net::TcpListener::bind("127.0.0.1:8234")
        .await
        .map_err(|e| e.to_string())?;

    let (stream, _) = listener.accept().await.map_err(|e| e.to_string())?;
    let mut buf = vec![0u8; 4096];
    stream.readable().await.map_err(|e| e.to_string())?;
    let n = stream.try_read(&mut buf).map_err(|e| e.to_string())?;
    let request = String::from_utf8_lossy(&buf[..n]);

    // Extract the code from the query string
    let code = request
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|path| {
            url::form_urlencoded::parse(path.trim_start_matches("/?").trim_start_matches("/callback?").as_bytes())
                .find(|(k, _)| k == "code")
                .map(|(_, v)| v.to_string())
        })
        .ok_or("Failed to get authorization code")?;

    // Send response to browser
    let response = "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\n\r\n<html><body><h2>Authentication successful!</h2><p>You can close this tab.</p></body></html>";
    stream.writable().await.map_err(|e| e.to_string())?;
    stream
        .try_write(response.as_bytes())
        .map_err(|e| e.to_string())?;

    // Exchange code for tokens
    let client = reqwest::Client::new();
    let token_response = client
        .post(GOOGLE_TOKEN_URL)
        .form(&[
            ("code", code.as_str()),
            ("client_id", &client_id),
            ("client_secret", &client_secret),
            ("redirect_uri", REDIRECT_URI),
            ("grant_type", "authorization_code"),
        ])
        .send()
        .await
        .map_err(|e| e.to_string())?;

    let tokens: serde_json::Value = token_response.json().await.map_err(|e| e.to_string())?;

    let access_token = tokens["access_token"]
        .as_str()
        .ok_or("No access token in response")?;
    let refresh_token = tokens["refresh_token"].as_str().unwrap_or("");
    let expires_in = tokens["expires_in"].as_i64().unwrap_or(3600);
    let expires_at = chrono::Utc::now() + chrono::Duration::seconds(expires_in);

    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM google_tokens", [])
        .map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO google_tokens (id, access_token, refresh_token, expires_at) VALUES (1, ?1, ?2, ?3)",
        rusqlite::params![access_token, refresh_token, expires_at.to_rfc3339()],
    )
    .map_err(|e| e.to_string())?;

    Ok("Authenticated successfully".into())
}

#[tauri::command]
pub async fn import_google_events(db: State<'_, Database>) -> Result<i64, String> {
    let (access_token, _refresh_token) = {
        let conn = db.conn.lock().map_err(|e| e.to_string())?;
        let token: String = conn
            .query_row(
                "SELECT access_token FROM google_tokens WHERE id = 1",
                [],
                |row| row.get(0),
            )
            .map_err(|_| "Not authenticated with Google. Please connect first.")?;
        let refresh: Option<String> = conn
            .query_row(
                "SELECT refresh_token FROM google_tokens WHERE id = 1",
                [],
                |row| row.get(0),
            )
            .ok();
        (token, refresh)
    };

    let client = reqwest::Client::new();
    let now = chrono::Utc::now();
    let time_min = (now - chrono::Duration::days(30)).to_rfc3339();
    let time_max = (now + chrono::Duration::days(90)).to_rfc3339();

    let url = format!(
        "{}/calendars/primary/events?timeMin={}&timeMax={}&singleEvents=true&orderBy=startTime&maxResults=250",
        GOOGLE_CALENDAR_API, time_min, time_max
    );

    let response = client
        .get(&url)
        .bearer_auth(&access_token)
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !response.status().is_success() {
        return Err(format!("Google API error: {}", response.status()));
    }

    let data: serde_json::Value = response.json().await.map_err(|e| e.to_string())?;
    let items = data["items"].as_array().ok_or("No events found")?;

    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    let mut count: i64 = 0;

    for item in items {
        let google_id = item["id"].as_str().unwrap_or("").to_string();
        let title = item["summary"].as_str().unwrap_or("Untitled").to_string();
        let start = item["start"]["dateTime"]
            .as_str()
            .or_else(|| item["start"]["date"].as_str())
            .unwrap_or("")
            .to_string();
        let end = item["end"]["dateTime"]
            .as_str()
            .or_else(|| item["end"]["date"].as_str())
            .map(|s| s.to_string());
        let description = item["description"].as_str().map(|s| s.to_string());

        if start.is_empty() || google_id.is_empty() {
            continue;
        }

        // Upsert: update if google_id exists, insert otherwise
        let existing: bool = conn
            .query_row(
                "SELECT COUNT(*) > 0 FROM events WHERE google_id = ?1",
                [&google_id],
                |row| row.get(0),
            )
            .unwrap_or(false);

        if existing {
            conn.execute(
                "UPDATE events SET title = ?1, start_time = ?2, end_time = ?3, description = ?4 WHERE google_id = ?5",
                rusqlite::params![title, start, end, description, google_id],
            )
            .map_err(|e| e.to_string())?;
        } else {
            conn.execute(
                "INSERT INTO events (title, start_time, end_time, description, source, google_id) VALUES (?1, ?2, ?3, ?4, 'google', ?5)",
                rusqlite::params![title, start, end, description, google_id],
            )
            .map_err(|e| e.to_string())?;
        }
        count += 1;
    }

    Ok(count)
}
