<script>
  import { onMount, onDestroy } from "svelte";
  import { timeEntries, activeTimer, elapsed } from "../stores/timer.js";
  import { getTimeEntries, createTimeEntry, deleteTimeEntry, startTimer, stopTimer } from "../utils/tauri.js";
  import { formatDuration, todayISO } from "../utils/format.js";

  let label = $state("");
  let viewDate = $state(todayISO());
  let manualLabel = $state(""); let manualDuration = $state("");
  let showManual = $state(false);
  let interval = null;

  onMount(loadEntries);
  onDestroy(() => { if (interval) clearInterval(interval); });

  async function loadEntries() {
    try { $timeEntries = await getTimeEntries(viewDate); } catch (e) { console.error(e); }
    if ($activeTimer) startTicking();
  }
  function startTicking() {
    if (interval) clearInterval(interval);
    interval = setInterval(() => elapsed.update(v => v + 1), 1000);
  }
  async function handleStart() {
    try {
      const result = await startTimer(label || "Untitled");
      $activeTimer = result; $elapsed = 0; startTicking();
    } catch (e) { console.error(e); }
  }
  async function handleStop() {
    try {
      await stopTimer(); $activeTimer = null; $elapsed = 0;
      if (interval) clearInterval(interval); interval = null;
      await loadEntries();
    } catch (e) { console.error(e); }
  }
  async function handleManualEntry() {
    if (!manualDuration) return;
    const secs = parseInt(manualDuration) * 60;
    try {
      const now = new Date().toISOString();
      await createTimeEntry(manualLabel || "Manual Entry", now, now, secs, todayISO());
      manualLabel = ""; manualDuration = ""; showManual = false;
      await loadEntries();
    } catch (e) { console.error(e); }
  }
  async function handleDelete(id) { try { await deleteTimeEntry(id); await loadEntries(); } catch (e) { console.error(e); } }
  function changeDate(delta) {
    const d = new Date(viewDate); d.setDate(d.getDate() + delta);
    viewDate = d.toISOString().split("T")[0]; loadEntries();
  }

  let totalSeconds = $derived($timeEntries.reduce((s, e) => s + (e.duration || 0), 0));

  // Split elapsed into parts for display
  let hours = $derived(String(Math.floor($elapsed / 3600)).padStart(2, "0"));
  let mins = $derived(String(Math.floor(($elapsed % 3600) / 60)).padStart(2, "0"));
  let secs = $derived(String($elapsed % 60).padStart(2, "0"));
</script>

<div class="timer-page animate-in">
  <div style="display:flex; align-items:center; justify-content:space-between; margin-bottom:1.5rem;">
    <div>
      <h1 class="page-title">Timer</h1>
      <p class="page-subtitle">Track your time</p>
    </div>
    <button class="btn-secondary" onclick={() => showManual = !showManual} style="font-size:0.75rem; padding:0.375rem 0.75rem;">+ Manual</button>
  </div>

  <!-- Timer Display -->
  <div class="timer-card">
    <div class="timer-display">
      <span class="timer-digit">{hours}</span>
      <span class="timer-sep">:</span>
      <span class="timer-digit">{mins}</span>
      <span class="timer-sep">:</span>
      <span class="timer-digit">{secs}</span>
    </div>

    {#if !$activeTimer}
      <div class="timer-controls">
        <input bind:value={label} placeholder="What are you working on?" class="timer-input" />
        <button class="start-btn" onclick={handleStart}>
          <svg width="20" height="20" viewBox="0 0 24 24" fill="currentColor"><polygon points="5 3 19 12 5 21 5 3"/></svg>
          Start
        </button>
      </div>
    {:else}
      <div class="timer-active-label">
        Working on <strong>{$activeTimer.label}</strong>
      </div>
      <button class="stop-btn" onclick={handleStop}>
        <svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor"><rect x="6" y="4" width="4" height="16" rx="1"/><rect x="14" y="4" width="4" height="16" rx="1"/></svg>
        Stop
      </button>
    {/if}
  </div>

  {#if showManual}
    <div class="card" style="padding:1rem; margin-bottom:1rem;">
      <div style="display:flex; gap:0.5rem;">
        <input bind:value={manualLabel} placeholder="Label" style="flex:1;" />
        <input bind:value={manualDuration} type="number" placeholder="Minutes" style="width:120px;" />
        <button class="btn-primary" onclick={handleManualEntry} style="font-size:0.75rem;">Add</button>
        <button class="btn-secondary" onclick={() => showManual = false} style="font-size:0.75rem;">Cancel</button>
      </div>
    </div>
  {/if}

  <!-- Date nav + total -->
  <div class="date-nav">
    <div style="display:flex; align-items:center; gap:0.75rem;">
      <button class="btn-ghost" onclick={() => changeDate(-1)}>
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polyline points="15 18 9 12 15 6"/></svg>
      </button>
      <span style="font-weight:700; font-size:0.875rem;">{viewDate}</span>
      <button class="btn-ghost" onclick={() => changeDate(1)}>
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polyline points="9 18 15 12 9 6"/></svg>
      </button>
    </div>
    <span style="font-size:0.8125rem; color:var(--text-secondary);">
      Total: <strong style="color:var(--accent);">{formatDuration(totalSeconds)}</strong>
    </span>
  </div>

  <!-- Entries -->
  <div style="display:flex; flex-direction:column; gap:0.375rem;">
    {#each $timeEntries as entry, i}
      <div class="entry-row" style="animation-delay:{i * 30}ms;">
        <div class="entry-dot"></div>
        <div style="flex:1; min-width:0;">
          <div style="font-size:0.8125rem; font-weight:500;">{entry.label || "Untitled"}</div>
          <div style="font-size:0.6875rem; color:var(--text-muted);">
            {entry.start_time ? new Date(entry.start_time).toLocaleTimeString([], {hour:'2-digit', minute:'2-digit'}) : ""}
            {#if entry.end_time} → {new Date(entry.end_time).toLocaleTimeString([], {hour:'2-digit', minute:'2-digit'})}{/if}
          </div>
        </div>
        <span class="entry-duration">{formatDuration(entry.duration || 0)}</span>
        <button class="btn-ghost" onclick={() => handleDelete(entry.id)}>
          <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><line x1="18" y1="6" x2="6" y2="18"/><line x1="6" y1="6" x2="18" y2="18"/></svg>
        </button>
      </div>
    {:else}
      <p style="color:var(--text-muted); font-size:0.8125rem; text-align:center; padding:2rem;">No entries for this date</p>
    {/each}
  </div>
</div>

<style>
  .timer-page { max-width: 720px; }
  .page-title { font-size: 1.5rem; font-weight: 700; letter-spacing: -0.03em; }
  .page-subtitle { font-size: 0.8125rem; color: var(--text-muted); margin-top: 0.25rem; }
  .timer-card {
    background: var(--card-bg);
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    padding: 2.5rem 2rem;
    text-align: center;
    margin-bottom: 1.5rem;
    box-shadow: var(--card-shadow);
  }
  .timer-display {
    display: flex;
    align-items: baseline;
    justify-content: center;
    gap: 0.25rem;
    margin-bottom: 1.5rem;
  }
  .timer-digit {
    font-size: 3.5rem;
    font-weight: 800;
    font-variant-numeric: tabular-nums;
    letter-spacing: -0.04em;
    color: var(--text-primary);
    background: var(--bg-tertiary);
    padding: 0.25rem 0.625rem;
    border-radius: 10px;
    min-width: 4.5rem;
    display: inline-block;
  }
  .timer-sep {
    font-size: 2.5rem;
    font-weight: 300;
    color: var(--text-muted);
  }
  .timer-controls {
    display: flex;
    gap: 0.75rem;
    justify-content: center;
    align-items: center;
  }
  .timer-input {
    width: 280px;
    text-align: center;
    border-radius: var(--radius);
    padding: 0.625rem 1rem;
  }
  .start-btn {
    background: var(--success);
    color: white;
    padding: 0.625rem 1.5rem;
    border-radius: var(--radius);
    font-size: 0.875rem;
    font-weight: 700;
    display: flex;
    align-items: center;
    gap: 0.5rem;
    border: none;
    cursor: pointer;
    box-shadow: 0 2px 8px rgba(16,185,129,0.3);
    transition: all var(--transition);
  }
  .start-btn:hover { transform: translateY(-1px); box-shadow: 0 4px 16px rgba(16,185,129,0.35); }
  .stop-btn {
    background: var(--danger);
    color: white;
    padding: 0.625rem 1.5rem;
    border-radius: var(--radius);
    font-size: 0.875rem;
    font-weight: 700;
    display: flex;
    align-items: center;
    gap: 0.5rem;
    border: none;
    cursor: pointer;
    margin: 0 auto;
    box-shadow: 0 2px 8px rgba(239,68,68,0.3);
    transition: all var(--transition);
  }
  .stop-btn:hover { transform: translateY(-1px); box-shadow: 0 4px 16px rgba(239,68,68,0.35); }
  .timer-active-label {
    font-size: 0.8125rem;
    color: var(--text-secondary);
    margin-bottom: 1rem;
  }
  .date-nav {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 1rem;
  }
  .entry-row {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    padding: 0.625rem 0.75rem;
    background: var(--card-bg);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    animation: fadeIn 0.3s ease-out backwards;
    transition: all var(--transition);
  }
  .entry-row:hover { border-color: var(--border-strong); }
  .entry-dot {
    width: 8px; height: 8px; border-radius: 50%;
    background: linear-gradient(135deg, var(--accent), #8b5cf6);
    flex-shrink: 0;
  }
  .entry-duration {
    font-weight: 700;
    font-variant-numeric: tabular-nums;
    font-size: 0.875rem;
    color: var(--accent);
  }
</style>
