<script>
  import { onMount } from "svelte";
  import { getDashboardStats } from "../utils/tauri.js";

  let stats = $state(null);

  onMount(async () => {
    try {
      stats = await getDashboardStats();
    } catch {
      stats = { active_projects: 0, pending_tasks: 0, today_goals: 0, completed_goals_today: 0, today_hours: 0, month_expenses: 0, upcoming_events: 0 };
    }
  });

  const cards = $derived(stats ? [
    { label: "Active Projects", value: stats.active_projects, icon: "📂", color: "var(--accent)", bg: "var(--accent-soft)" },
    { label: "Pending Tasks", value: stats.pending_tasks, icon: "📋", color: "var(--warning)", bg: "var(--warning-soft)" },
    { label: "Today's Goals", value: `${stats.completed_goals_today}/${stats.today_goals}`, icon: "🎯", color: "var(--success)", bg: "var(--success-soft)" },
    { label: "Hours Today", value: `${(stats.today_hours / 3600).toFixed(1)}h`, icon: "⏱", color: "var(--accent)", bg: "var(--accent-soft)" },
    { label: "Monthly Spend", value: `$${stats.month_expenses.toFixed(0)}`, icon: "💰", color: "var(--danger)", bg: "var(--danger-soft)" },
    { label: "Upcoming Events", value: stats.upcoming_events, icon: "📅", color: "var(--accent)", bg: "var(--accent-soft)" },
  ] : []);
</script>

<div class="dashboard animate-in">
  <div class="page-header">
    <div>
      <h1 class="page-title">Dashboard</h1>
      <p class="page-subtitle">Your productivity overview</p>
    </div>
  </div>

  {#if stats}
    <div class="stats-grid">
      {#each cards as card, i}
        <div class="stat-card" style="animation-delay: {i * 50}ms;">
          <div class="stat-icon" style="background: {card.bg}; color: {card.color};">
            {card.icon}
          </div>
          <div class="stat-info">
            <span class="stat-value" style="color: {card.color};">{card.value}</span>
            <span class="stat-label">{card.label}</span>
          </div>
        </div>
      {/each}
    </div>
  {:else}
    <div class="loading">
      <div class="loading-dot"></div>
      <div class="loading-dot"></div>
      <div class="loading-dot"></div>
    </div>
  {/if}
</div>

<style>
  .dashboard { max-width: 960px; }
  .page-header { margin-bottom: 2rem; }
  .page-title {
    font-size: 1.5rem;
    font-weight: 700;
    letter-spacing: -0.03em;
    color: var(--text-primary);
  }
  .page-subtitle {
    font-size: 0.8125rem;
    color: var(--text-muted);
    margin-top: 0.25rem;
  }
  .stats-grid {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 1rem;
  }
  .stat-card {
    display: flex;
    align-items: center;
    gap: 1rem;
    padding: 1.25rem;
    background: var(--card-bg);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    box-shadow: var(--card-shadow);
    animation: fadeIn 0.4s ease-out backwards;
    transition: all var(--transition);
  }
  .stat-card:hover {
    box-shadow: var(--card-shadow-hover);
    transform: translateY(-2px);
  }
  .stat-icon {
    width: 44px;
    height: 44px;
    border-radius: 12px;
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 1.25rem;
    flex-shrink: 0;
  }
  .stat-info {
    display: flex;
    flex-direction: column;
  }
  .stat-value {
    font-size: 1.5rem;
    font-weight: 700;
    letter-spacing: -0.02em;
    line-height: 1.2;
  }
  .stat-label {
    font-size: 0.75rem;
    color: var(--text-muted);
    font-weight: 500;
    margin-top: 0.125rem;
  }
  .loading {
    display: flex;
    gap: 0.5rem;
    justify-content: center;
    padding: 3rem;
  }
  .loading-dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--accent);
    animation: pulse 1.2s infinite;
  }
  .loading-dot:nth-child(2) { animation-delay: 0.2s; }
  .loading-dot:nth-child(3) { animation-delay: 0.4s; }
</style>
