# Flowdesk

A local-first desktop productivity app built with **Tauri 2.0**, **Svelte 5**, and **SQLite**.

![Tauri](https://img.shields.io/badge/Tauri-2.0-blue?logo=tauri)
![Svelte](https://img.shields.io/badge/Svelte-5-orange?logo=svelte)
![SQLite](https://img.shields.io/badge/SQLite-local-green)
![License](https://img.shields.io/badge/license-MIT-brightgreen)

## Features

- **Project & Task Management** — Create projects, add tasks with priorities and due dates, track completion progress
- **Hierarchical Goals** — Set yearly, monthly, weekly, and daily goals with parent-child relationships and progress tracking
- **Calendar** — Monthly grid view with local events and Google Calendar import via OAuth2
- **Budget Tracker** — Income/expense tracking by category, CSV import, doughnut and bar charts (Chart.js)
- **Time Tracker** — Start/stop timer, manual entries, daily view with date navigation
- **Dashboard** — Aggregated stats across all modules at a glance
- **PIN Lock** — Bcrypt-hashed PIN protection for the app
- **Data Export** — Full JSON backup or per-module CSV export
- **Dark/Light Theme** — Toggle between themes with persistent preference

## Tech Stack

| Layer | Technology |
|-------|-----------|
| Framework | Tauri 2.0 |
| Frontend | Svelte 5, Vite 6, TailwindCSS 4 |
| Backend | Rust |
| Database | SQLite (rusqlite, bundled) |
| Charts | Chart.js |
| Auth | bcrypt |
| Google Calendar | OAuth2 + REST API (reqwest) |

## Prerequisites

- [Rust](https://rustup.rs/) (stable)
- [Node.js](https://nodejs.org/) (v18+)
- System dependencies (Linux):
  ```
  sudo apt install libwebkit2gtk-4.1-dev libsoup-3.0-dev libjavascriptcoregtk-4.1-dev libgtk-3-dev
  ```

## Getting Started

```bash
# Clone the repo
git clone https://github.com/Allen-Saji/flowdesk.git
cd flowdesk

# Install frontend dependencies
npm install

# Run in development mode
npx tauri dev

# Build for production
npx tauri build
```

The app stores data locally at `~/.productivityhub/data.db`.

## Google Calendar Setup

To enable Google Calendar import:

1. Create a project in the [Google Cloud Console](https://console.cloud.google.com/)
2. Enable the Google Calendar API
3. Create OAuth2 credentials (Desktop app type)
4. Save the credentials file to `~/.productivityhub/google_credentials.json`:
   ```json
   {
     "client_id": "your-client-id",
     "client_secret": "your-client-secret"
   }
   ```
5. Click the **Google** button in the Calendar tab to authenticate

## Project Structure

```
flowdesk/
├── src/                        # Svelte frontend
│   ├── App.svelte              # Root component with routing
│   ├── app.css                 # Theme variables and global styles
│   └── lib/
│       ├── components/         # Page components
│       ├── stores/             # Svelte stores per module
│       └── utils/              # Formatters, Tauri bindings
├── src-tauri/                  # Rust backend
│   ├── src/
│   │   ├── db.rs               # SQLite setup and migrations
│   │   ├── models.rs           # Data structs
│   │   ├── commands/           # Tauri command handlers
│   │   ├── google_calendar.rs  # OAuth2 + Calendar API
│   │   └── notifications.rs    # Dashboard stats, notification config
│   └── tauri.conf.json
└── public/
    └── logo.svg
```

## License

MIT
