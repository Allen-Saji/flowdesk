<script>
  import { onMount } from "svelte";
  import { isLocked } from "../stores/app.js";
  import { getNotificationSettings, updateNotificationSettings, exportJson, exportCsv, setPin } from "../utils/tauri.js";

  let deadlineHours = $state(24);
  let dailyGoalReminder = $state(1);
  let timerInterval = $state(25);
  let exportStatus = $state("");
  let newPin = $state("");
  let pinStatus = $state("");

  onMount(async () => {
    try {
      const s = await getNotificationSettings();
      deadlineHours = s.deadline_reminder_hours;
      dailyGoalReminder = s.daily_goal_reminder;
      timerInterval = s.timer_interval_minutes;
    } catch (e) { console.error(e); }
  });

  async function saveNotifications() {
    try { await updateNotificationSettings(deadlineHours, dailyGoalReminder, timerInterval); } catch (e) { console.error(e); }
  }
  async function handleExportJson() {
    try { exportStatus = "Exporting..."; const p = await exportJson(); exportStatus = "Saved to: " + p; } catch (e) { exportStatus = "Error: " + e; }
  }
  async function handleExportCsv(mod) {
    try { exportStatus = `Exporting ${mod}...`; const p = await exportCsv(mod); exportStatus = "Saved to: " + p; } catch (e) { exportStatus = "Error: " + e; }
  }
  async function handleChangePin() {
    if (newPin.length < 4) { pinStatus = "PIN must be at least 4 digits"; return; }
    try { await setPin(newPin); newPin = ""; pinStatus = "PIN updated!"; setTimeout(() => pinStatus = "", 3000); } catch (e) { pinStatus = "Error: " + e; }
  }
</script>

<div class="settings animate-in">
  <div style="margin-bottom:1.5rem;">
    <h1 class="page-title">Settings</h1>
    <p class="page-subtitle">Manage your preferences</p>
  </div>

  <!-- Security -->
  <section class="settings-section">
    <div class="section-header">
      <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="var(--accent)" stroke-width="2" stroke-linecap="round"><rect x="3" y="11" width="18" height="11" rx="2" ry="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/></svg>
      <h2 class="section-title">Security</h2>
    </div>
    <div class="setting-row">
      <div>
        <div class="setting-label">Change PIN</div>
        <div class="setting-desc">Update your lock screen PIN</div>
      </div>
      <div style="display:flex; gap:0.5rem; align-items:center;">
        <input type="password" bind:value={newPin} placeholder="New PIN" maxlength="8" style="width:140px;" />
        <button class="btn-primary" onclick={handleChangePin} style="font-size:0.75rem;">Update</button>
      </div>
    </div>
    {#if pinStatus}
      <p style="font-size:0.75rem; color:var(--success); padding:0 0 0.5rem 0;">{pinStatus}</p>
    {/if}
    <div class="setting-row">
      <div>
        <div class="setting-label">Lock App</div>
        <div class="setting-desc">Return to the lock screen</div>
      </div>
      <button class="btn-secondary" onclick={() => isLocked.set(true)} style="font-size:0.75rem;">Lock Now</button>
    </div>
  </section>

  <!-- Notifications -->
  <section class="settings-section">
    <div class="section-header">
      <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="var(--accent)" stroke-width="2" stroke-linecap="round"><path d="M18 8A6 6 0 0 0 6 8c0 7-3 9-3 9h18s-3-2-3-9"/><path d="M13.73 21a2 2 0 0 1-3.46 0"/></svg>
      <h2 class="section-title">Notifications</h2>
    </div>
    <div class="setting-row">
      <div>
        <div class="setting-label">Deadline reminder</div>
        <div class="setting-desc">Hours before deadline</div>
      </div>
      <input type="number" bind:value={deadlineHours} onchange={saveNotifications} min="1" max="168" style="width:80px; text-align:center;" />
    </div>
    <div class="setting-row">
      <div>
        <div class="setting-label">Daily goal reminder</div>
        <div class="setting-desc">Morning reminder for today's goals</div>
      </div>
      <select bind:value={dailyGoalReminder} onchange={saveNotifications} style="width:80px;">
        <option value={1}>On</option>
        <option value={0}>Off</option>
      </select>
    </div>
    <div class="setting-row">
      <div>
        <div class="setting-label">Timer interval</div>
        <div class="setting-desc">Pomodoro-style timer (minutes)</div>
      </div>
      <input type="number" bind:value={timerInterval} onchange={saveNotifications} min="1" max="120" style="width:80px; text-align:center;" />
    </div>
  </section>

  <!-- Export -->
  <section class="settings-section">
    <div class="section-header">
      <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="var(--accent)" stroke-width="2" stroke-linecap="round"><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="7 10 12 15 17 10"/><line x1="12" y1="15" x2="12" y2="3"/></svg>
      <h2 class="section-title">Data Export</h2>
    </div>
    <div class="export-buttons">
      <button class="btn-primary" onclick={handleExportJson} style="font-size:0.75rem;">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><polyline points="14 2 14 8 20 8"/></svg>
        Full Backup (JSON)
      </button>
      <button class="btn-secondary" onclick={() => handleExportCsv("projects")} style="font-size:0.75rem;">Projects CSV</button>
      <button class="btn-secondary" onclick={() => handleExportCsv("expenses")} style="font-size:0.75rem;">Expenses CSV</button>
      <button class="btn-secondary" onclick={() => handleExportCsv("time_entries")} style="font-size:0.75rem;">Time CSV</button>
      <button class="btn-secondary" onclick={() => handleExportCsv("goals")} style="font-size:0.75rem;">Goals CSV</button>
    </div>
    {#if exportStatus}
      <p style="font-size:0.75rem; color:var(--text-secondary); margin-top:0.75rem;">{exportStatus}</p>
    {/if}
  </section>
</div>

<style>
  .settings { max-width: 640px; }
  .page-title { font-size: 1.5rem; font-weight: 700; letter-spacing: -0.03em; }
  .page-subtitle { font-size: 0.8125rem; color: var(--text-muted); margin-top: 0.25rem; }
  .settings-section {
    background: var(--card-bg);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    padding: 1.25rem;
    margin-bottom: 1rem;
    box-shadow: var(--card-shadow);
  }
  .section-header {
    display: flex;
    align-items: center;
    gap: 0.625rem;
    margin-bottom: 1rem;
    padding-bottom: 0.75rem;
    border-bottom: 1px solid var(--border);
  }
  .section-title {
    font-size: 0.875rem;
    font-weight: 700;
    letter-spacing: -0.02em;
  }
  .setting-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0.625rem 0;
  }
  .setting-row + .setting-row {
    border-top: 1px solid var(--border);
  }
  .setting-label {
    font-size: 0.8125rem;
    font-weight: 600;
  }
  .setting-desc {
    font-size: 0.6875rem;
    color: var(--text-muted);
    margin-top: 0.125rem;
  }
  .export-buttons {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
  }
</style>
