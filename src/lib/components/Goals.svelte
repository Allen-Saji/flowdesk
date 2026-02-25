<script>
  import { onMount } from "svelte";
  import { goals } from "../stores/goals.js";
  import { getGoals, createGoal, updateGoal, deleteGoal } from "../utils/tauri.js";

  let showNew = $state(false);
  let newTitle = $state("");
  let newType = $state("daily");
  let newParentId = $state(null);
  let newTargetDate = $state("");
  let filterType = $state("all");

  const goalTypes = ["yearly", "monthly", "weekly", "daily"];

  onMount(loadGoals);

  async function loadGoals() {
    try { $goals = await getGoals(); } catch (e) { console.error(e); }
  }
  async function handleCreate() {
    if (!newTitle.trim()) return;
    try {
      await createGoal(newTitle, newType, newParentId, newTargetDate || null);
      newTitle = ""; newParentId = null; newTargetDate = ""; showNew = false;
      await loadGoals();
    } catch (e) { console.error(e); }
  }
  async function handleToggleStatus(goal) {
    const next = goal.status === "completed" ? "pending" : "completed";
    try {
      await updateGoal(goal.id, goal.title, next, next === "completed" ? 100 : 0, goal.target_date);
      await loadGoals();
    } catch (e) { console.error(e); }
  }
  async function handleDelete(id) {
    try { await deleteGoal(id); await loadGoals(); } catch (e) { console.error(e); }
  }
  function getChildren(parentId) { return $goals.filter(g => g.parent_id === parentId); }
  function filtered() {
    const top = $goals.filter(g => !g.parent_id);
    return filterType === "all" ? top : top.filter(g => g.goal_type === filterType);
  }
  function typeColor(type) {
    const map = { yearly: "#6366f1", monthly: "#8b5cf6", weekly: "#06b6d4", daily: "#10b981" };
    return map[type] || "#6b7280";
  }
</script>

<div class="goals-page animate-in">
  <div class="page-header" style="display:flex; align-items:center; justify-content:space-between; margin-bottom:1.5rem;">
    <div>
      <h1 class="page-title">Goals</h1>
      <p class="page-subtitle">Track your objectives at every level</p>
    </div>
    <button class="btn-primary" onclick={() => showNew = !showNew} style="font-size:0.75rem; padding:0.375rem 0.75rem;">
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5"><line x1="12" y1="5" x2="12" y2="19"/><line x1="5" y1="12" x2="19" y2="12"/></svg>
      New Goal
    </button>
  </div>

  <!-- Filter chips -->
  <div style="display:flex; gap:0.375rem; margin-bottom:1.25rem; flex-wrap:wrap;">
    {#each ["all", ...goalTypes] as t}
      <button
        onclick={() => filterType = t}
        class="filter-chip"
        class:active={filterType === t}
      >
        {t === "all" ? "All" : t.charAt(0).toUpperCase() + t.slice(1)}
      </button>
    {/each}
  </div>

  {#if showNew}
    <div class="card" style="padding:1rem; margin-bottom:1rem;">
      <input bind:value={newTitle} placeholder="Goal title" style="width:100%; margin-bottom:0.5rem;" />
      <div style="display:flex; gap:0.5rem; margin-bottom:0.5rem;">
        <select bind:value={newType} style="flex:1;">
          {#each goalTypes as t}<option value={t}>{t.charAt(0).toUpperCase() + t.slice(1)}</option>{/each}
        </select>
        <select bind:value={newParentId} style="flex:1;">
          <option value={null}>No parent</option>
          {#each $goals as g}<option value={g.id}>{g.title} ({g.goal_type})</option>{/each}
        </select>
        <input type="date" bind:value={newTargetDate} style="flex:1;" />
      </div>
      <div style="display:flex; gap:0.5rem;">
        <button class="btn-primary" onclick={handleCreate} style="font-size:0.75rem;">Create</button>
        <button class="btn-secondary" onclick={() => showNew = false} style="font-size:0.75rem;">Cancel</button>
      </div>
    </div>
  {/if}

  <div class="goals-tree">
    {#each filtered() as goal}
      {@render goalItem(goal, 0)}
    {:else}
      <div class="empty-state">
        <p style="font-weight:600; font-size:0.875rem; color:var(--text-muted);">No goals yet</p>
        <span style="font-size:0.75rem; color:var(--text-muted);">Set goals to stay on track</span>
      </div>
    {/each}
  </div>
</div>

{#snippet goalItem(goal, depth)}
  <div style="margin-left:{depth * 1.5}rem; margin-bottom:0.375rem;">
    <div class="goal-item">
      <button class="task-check" class:checked={goal.status === "completed"} onclick={() => handleToggleStatus(goal)}>
        {#if goal.status === "completed"}
          <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3"><polyline points="20 6 9 17 4 12"/></svg>
        {/if}
      </button>
      <div style="flex:1; min-width:0;">
        <div style="display:flex; align-items:center; gap:0.5rem;">
          <span class:done={goal.status === "completed"} style="font-size:0.8125rem; font-weight:500;">{goal.title}</span>
          <span class="badge" style="background:{typeColor(goal.goal_type)}15; color:{typeColor(goal.goal_type)};">
            {goal.goal_type}
          </span>
        </div>
        {#if goal.target_date}
          <div style="font-size:0.6875rem; color:var(--text-muted); margin-top:0.125rem;">Target: {goal.target_date}</div>
        {/if}
        <div class="goal-progress">
          <div class="goal-progress-fill" style="width:{goal.progress}%; background:{typeColor(goal.goal_type)};"></div>
        </div>
      </div>
      <button class="btn-ghost" onclick={() => handleDelete(goal.id)}>
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><line x1="18" y1="6" x2="6" y2="18"/><line x1="6" y1="6" x2="18" y2="18"/></svg>
      </button>
    </div>
    {#each getChildren(goal.id) as child}
      {@render goalItem(child, depth + 1)}
    {/each}
  </div>
{/snippet}

<style>
  .goals-page { max-width: 960px; }
  .page-title { font-size: 1.5rem; font-weight: 700; letter-spacing: -0.03em; }
  .page-subtitle { font-size: 0.8125rem; color: var(--text-muted); margin-top: 0.25rem; }
  .filter-chip {
    padding: 0.375rem 0.875rem;
    border-radius: 9999px;
    font-size: 0.75rem;
    font-weight: 600;
    border: 1px solid var(--border);
    background: var(--card-bg);
    color: var(--text-secondary);
    cursor: pointer;
    transition: all var(--transition);
  }
  .filter-chip:hover { border-color: var(--accent-medium); color: var(--accent); }
  .filter-chip.active {
    background: var(--accent-soft);
    border-color: var(--accent);
    color: var(--accent);
  }
  .goals-tree { display: flex; flex-direction: column; }
  .goal-item {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    padding: 0.75rem;
    background: var(--card-bg);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    transition: all var(--transition);
  }
  .goal-item:hover { border-color: var(--border-strong); }
  .task-check {
    width: 22px; height: 22px; border-radius: 6px;
    border: 2px solid var(--border-strong); background: transparent;
    cursor: pointer; display: flex; align-items: center; justify-content: center;
    flex-shrink: 0; transition: all var(--transition); padding: 0; color: white;
  }
  .task-check.checked { background: var(--success); border-color: var(--success); }
  .done { text-decoration: line-through; color: var(--text-muted) !important; }
  .goal-progress {
    margin-top: 0.375rem; height: 4px; background: var(--bg-tertiary);
    border-radius: 2px; overflow: hidden;
  }
  .goal-progress-fill { height: 100%; border-radius: 2px; transition: width 0.4s ease; }
  .empty-state { text-align: center; padding: 3rem 1rem; }
</style>
