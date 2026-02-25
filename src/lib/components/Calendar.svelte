<script>
  import { onMount } from "svelte";
  import { events, currentDate } from "../stores/calendar.js";
  import { getEvents, createEvent, deleteEvent, startGoogleAuth, importGoogleEvents } from "../utils/tauri.js";
  import { formatDateTime } from "../utils/format.js";

  let showNew = $state(false);
  let newTitle = $state("");
  let newStart = $state("");
  let newEnd = $state("");
  let newDesc = $state("");
  let googleStatus = $state("");

  let year = $derived(new Date($currentDate).getFullYear());
  let month = $derived(new Date($currentDate).getMonth());

  const monthNames = ["January","February","March","April","May","June","July","August","September","October","November","December"];
  const dayNames = ["Sun","Mon","Tue","Wed","Thu","Fri","Sat"];

  onMount(loadEvents);

  async function loadEvents() {
    try {
      const d = new Date($currentDate);
      const start = new Date(d.getFullYear(), d.getMonth(), 1).toISOString();
      const end = new Date(d.getFullYear(), d.getMonth() + 1, 0, 23, 59, 59).toISOString();
      $events = await getEvents(start, end);
    } catch (e) { console.error(e); }
  }
  async function handleCreate() {
    if (!newTitle.trim() || !newStart) return;
    try {
      await createEvent(newTitle, newStart, newEnd || null, newDesc || null);
      newTitle = ""; newStart = ""; newEnd = ""; newDesc = ""; showNew = false;
      await loadEvents();
    } catch (e) { console.error(e); }
  }
  async function handleDelete(id) {
    try { await deleteEvent(id); await loadEvents(); } catch (e) { console.error(e); }
  }
  async function handleGoogleAuth() {
    try {
      googleStatus = "Authenticating...";
      await startGoogleAuth();
      googleStatus = "Importing...";
      await importGoogleEvents();
      googleStatus = "Import complete!";
      await loadEvents();
      setTimeout(() => googleStatus = "", 3000);
    } catch (e) { googleStatus = "Error: " + e; }
  }
  function prevMonth() { const d = new Date($currentDate); d.setMonth(d.getMonth() - 1); $currentDate = d; loadEvents(); }
  function nextMonth() { const d = new Date($currentDate); d.setMonth(d.getMonth() + 1); $currentDate = d; loadEvents(); }
  function daysInMonth(y, m) { return new Date(y, m + 1, 0).getDate(); }
  function firstDayOfMonth(y, m) { return new Date(y, m, 1).getDay(); }
  function eventsForDay(day) {
    return $events.filter(e => { const d = new Date(e.start_time); return d.getFullYear() === year && d.getMonth() === month && d.getDate() === day; });
  }
  function isToday(day) {
    const now = new Date();
    return now.getFullYear() === year && now.getMonth() === month && now.getDate() === day;
  }
</script>

<div class="calendar-page animate-in">
  <div style="display:flex; align-items:center; justify-content:space-between; margin-bottom:1.5rem;">
    <div>
      <h1 class="page-title">Calendar</h1>
      <p class="page-subtitle">Events and schedule</p>
    </div>
    <div style="display:flex; gap:0.5rem;">
      <button class="btn-secondary" onclick={handleGoogleAuth} style="font-size:0.75rem; padding:0.375rem 0.75rem;">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M1 12s4-8 11-8 11 8 11 8-4 8-11 8-11-8-11-8z"/><circle cx="12" cy="12" r="3"/></svg>
        Google
      </button>
      <button class="btn-primary" onclick={() => showNew = !showNew} style="font-size:0.75rem; padding:0.375rem 0.75rem;">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5"><line x1="12" y1="5" x2="12" y2="19"/><line x1="5" y1="12" x2="19" y2="12"/></svg>
        Event
      </button>
    </div>
  </div>

  {#if googleStatus}
    <div style="background:var(--accent-soft); color:var(--accent); padding:0.5rem 0.875rem; border-radius:var(--radius-sm); margin-bottom:1rem; font-size:0.8125rem; font-weight:500;">
      {googleStatus}
    </div>
  {/if}

  {#if showNew}
    <div class="card" style="padding:1rem; margin-bottom:1rem;">
      <input bind:value={newTitle} placeholder="Event title" style="width:100%; margin-bottom:0.5rem;" />
      <div style="display:flex; gap:0.5rem; margin-bottom:0.5rem;">
        <input type="datetime-local" bind:value={newStart} style="flex:1;" />
        <input type="datetime-local" bind:value={newEnd} style="flex:1;" />
      </div>
      <textarea bind:value={newDesc} placeholder="Description (optional)" rows="2" style="width:100%; margin-bottom:0.5rem;"></textarea>
      <div style="display:flex; gap:0.5rem;">
        <button class="btn-primary" onclick={handleCreate} style="font-size:0.75rem;">Create</button>
        <button class="btn-secondary" onclick={() => showNew = false} style="font-size:0.75rem;">Cancel</button>
      </div>
    </div>
  {/if}

  <!-- Month Nav -->
  <div class="month-nav">
    <button class="btn-ghost" onclick={prevMonth} style="padding:0.375rem 0.625rem;">
      <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polyline points="15 18 9 12 15 6"/></svg>
    </button>
    <h2 class="month-label">{monthNames[month]} {year}</h2>
    <button class="btn-ghost" onclick={nextMonth} style="padding:0.375rem 0.625rem;">
      <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polyline points="9 18 15 12 9 6"/></svg>
    </button>
  </div>

  <!-- Calendar Grid -->
  <div class="cal-grid">
    {#each dayNames as d}
      <div class="cal-day-header">{d}</div>
    {/each}
    {#each Array(firstDayOfMonth(year, month)) as _}
      <div class="cal-cell empty"></div>
    {/each}
    {#each Array(daysInMonth(year, month)) as _, i}
      {@const day = i + 1}
      {@const dayEvents = eventsForDay(day)}
      <div class="cal-cell" class:today={isToday(day)} class:has-events={dayEvents.length > 0}>
        <span class="cal-day-num" class:today={isToday(day)}>{day}</span>
        {#each dayEvents.slice(0, 2) as ev}
          <div class="cal-event" title={ev.title}>{ev.title}</div>
        {/each}
        {#if dayEvents.length > 2}
          <div class="cal-more">+{dayEvents.length - 2}</div>
        {/if}
      </div>
    {/each}
  </div>

  <!-- Event List -->
  {#if $events.length > 0}
    <h3 style="font-size:0.875rem; font-weight:700; margin-top:1.5rem; margin-bottom:0.75rem; letter-spacing:-0.02em;">This Month</h3>
    <div style="display:flex; flex-direction:column; gap:0.375rem; max-height:200px; overflow-y:auto;">
      {#each $events as ev}
        <div class="event-row">
          <div class="event-dot" style="background:{ev.source === 'google' ? '#4285f4' : 'var(--accent)'};"></div>
          <div style="flex:1; min-width:0;">
            <div style="font-size:0.8125rem; font-weight:500;">{ev.title}</div>
            <div style="font-size:0.6875rem; color:var(--text-muted);">
              {formatDateTime(ev.start_time)}
              {#if ev.source === "google"}<span style="color:#4285f4;"> (Google)</span>{/if}
            </div>
          </div>
          {#if ev.source === "local"}
            <button class="btn-ghost" onclick={() => handleDelete(ev.id)}>
              <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><line x1="18" y1="6" x2="6" y2="18"/><line x1="6" y1="6" x2="18" y2="18"/></svg>
            </button>
          {/if}
        </div>
      {/each}
    </div>
  {/if}
</div>

<style>
  .calendar-page { max-width: 960px; }
  .page-title { font-size: 1.5rem; font-weight: 700; letter-spacing: -0.03em; }
  .page-subtitle { font-size: 0.8125rem; color: var(--text-muted); margin-top: 0.25rem; }
  .month-nav {
    display: flex; align-items: center; justify-content: center;
    gap: 1.5rem; margin-bottom: 1rem;
  }
  .month-label { font-size: 1rem; font-weight: 700; letter-spacing: -0.02em; }
  .cal-grid {
    display: grid; grid-template-columns: repeat(7, 1fr);
    gap: 1px; background: var(--border);
    border: 1px solid var(--border); border-radius: var(--radius); overflow: hidden;
  }
  .cal-day-header {
    padding: 0.5rem; text-align: center; font-size: 0.6875rem;
    font-weight: 700; color: var(--text-muted); background: var(--bg-tertiary);
    text-transform: uppercase; letter-spacing: 0.05em;
  }
  .cal-cell {
    min-height: 76px; background: var(--card-bg); padding: 0.25rem;
    position: relative; overflow: hidden;
  }
  .cal-cell.empty { background: var(--bg-tertiary); opacity: 0.5; }
  .cal-cell.today { background: var(--accent-soft); }
  .cal-day-num {
    font-size: 0.6875rem; font-weight: 600; color: var(--text-secondary);
    display: inline-block; margin-bottom: 0.125rem; padding: 0.125rem 0.25rem;
  }
  .cal-day-num.today {
    background: var(--accent); color: white; border-radius: 4px;
  }
  .cal-event {
    font-size: 0.5625rem; padding: 0.0625rem 0.25rem;
    background: var(--accent-soft); color: var(--accent);
    border-radius: 3px; margin-bottom: 1px;
    overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
    font-weight: 500;
  }
  .cal-more { font-size: 0.5625rem; color: var(--text-muted); padding-left: 0.25rem; }
  .event-row {
    display: flex; align-items: center; gap: 0.75rem;
    padding: 0.625rem 0.75rem; background: var(--card-bg);
    border: 1px solid var(--border); border-radius: var(--radius-sm);
  }
  .event-dot {
    width: 8px; height: 8px; border-radius: 50%; flex-shrink: 0;
  }
</style>
