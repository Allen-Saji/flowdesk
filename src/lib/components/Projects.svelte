<script>
  import { onMount } from "svelte";
  import { projects, tasks, selectedProject } from "../stores/projects.js";
  import { getProjects, createProject, deleteProject, getTasks, createTask, updateTask, deleteTask } from "../utils/tauri.js";
  import { formatDate } from "../utils/format.js";

  let showNewProject = $state(false);
  let newName = $state("");
  let newDesc = $state("");
  let showNewTask = $state(false);
  let taskTitle = $state("");
  let taskPriority = $state(0);
  let taskDueDate = $state("");

  onMount(loadProjects);

  async function loadProjects() {
    try { $projects = await getProjects(); } catch (e) { console.error(e); }
  }

  async function selectProject(p) {
    $selectedProject = p;
    try { $tasks = await getTasks(p.id); } catch (e) { console.error(e); }
  }

  async function handleCreateProject() {
    if (!newName.trim()) return;
    try {
      await createProject(newName, newDesc || null);
      newName = ""; newDesc = ""; showNewProject = false;
      await loadProjects();
    } catch (e) { console.error(e); }
  }

  async function handleDeleteProject(id) {
    try {
      await deleteProject(id);
      if ($selectedProject?.id === id) { $selectedProject = null; $tasks = []; }
      await loadProjects();
    } catch (e) { console.error(e); }
  }

  async function handleCreateTask() {
    if (!taskTitle.trim() || !$selectedProject) return;
    try {
      await createTask($selectedProject.id, taskTitle, taskPriority, taskDueDate || null);
      taskTitle = ""; taskPriority = 0; taskDueDate = ""; showNewTask = false;
      $tasks = await getTasks($selectedProject.id);
    } catch (e) { console.error(e); }
  }

  async function toggleTask(task) {
    try {
      await updateTask(task.id, task.title, task.done ? 0 : 1, task.priority, task.due_date);
      $tasks = await getTasks($selectedProject.id);
    } catch (e) { console.error(e); }
  }

  async function handleDeleteTask(id) {
    try {
      await deleteTask(id);
      $tasks = await getTasks($selectedProject.id);
    } catch (e) { console.error(e); }
  }
</script>

<div class="projects-layout animate-in">
  <!-- Sidebar: Project list -->
  <div class="project-list">
    <div class="list-header">
      <h2 class="list-title">Projects</h2>
      <button class="btn-primary" onclick={() => showNewProject = !showNewProject} style="padding:0.375rem 0.75rem; font-size:0.75rem;">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5"><line x1="12" y1="5" x2="12" y2="19"/><line x1="5" y1="12" x2="19" y2="12"/></svg>
        New
      </button>
    </div>

    {#if showNewProject}
      <div class="card new-form">
        <input bind:value={newName} placeholder="Project name" />
        <textarea bind:value={newDesc} placeholder="Description (optional)" rows="2"></textarea>
        <div class="form-actions">
          <button class="btn-primary" onclick={handleCreateProject} style="font-size:0.75rem;">Create</button>
          <button class="btn-secondary" onclick={() => showNewProject = false} style="font-size:0.75rem;">Cancel</button>
        </div>
      </div>
    {/if}

    <div class="project-items">
      {#each $projects as p}
        <button class="project-card" class:active={$selectedProject?.id === p.id} onclick={() => selectProject(p)}>
          <div class="project-name">{p.name}</div>
          {#if p.description}
            <div class="project-desc">{p.description}</div>
          {/if}
          <div class="project-meta">
            <span class="badge" style="background: {p.status === 'active' ? 'var(--success-soft)' : 'var(--bg-tertiary)'}; color: {p.status === 'active' ? 'var(--success)' : 'var(--text-muted)'};">{p.status}</span>
            <span class="meta-date">{formatDate(p.created_at)}</span>
          </div>
        </button>
      {:else}
        <div class="empty-state">
          <p>No projects yet</p>
          <span>Create one to get started</span>
        </div>
      {/each}
    </div>
  </div>

  <!-- Main: Tasks -->
  <div class="task-panel">
    {#if $selectedProject}
      <div class="panel-header">
        <div>
          <h2 class="panel-title">{$selectedProject.name}</h2>
          {#if $selectedProject.description}
            <p class="panel-subtitle">{$selectedProject.description}</p>
          {/if}
        </div>
        <div style="display:flex; gap:0.5rem;">
          <button class="btn-primary" onclick={() => showNewTask = !showNewTask} style="font-size:0.75rem; padding:0.375rem 0.75rem;">
            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5"><line x1="12" y1="5" x2="12" y2="19"/><line x1="5" y1="12" x2="19" y2="12"/></svg>
            Task
          </button>
          <button class="btn-danger" onclick={() => handleDeleteProject($selectedProject.id)} style="font-size:0.75rem; padding:0.375rem 0.75rem;">Delete</button>
        </div>
      </div>

      {#if showNewTask}
        <div class="card new-form" style="margin-bottom:1rem;">
          <div style="display:flex; gap:0.5rem;">
            <input bind:value={taskTitle} placeholder="Task title" style="flex:1;" />
            <select bind:value={taskPriority} style="width:110px;">
              <option value={0}>Normal</option>
              <option value={1}>High</option>
              <option value={2}>Urgent</option>
            </select>
          </div>
          <div style="display:flex; gap:0.5rem; align-items:center;">
            <input type="date" bind:value={taskDueDate} style="flex:1;" />
            <button class="btn-primary" onclick={handleCreateTask} style="font-size:0.75rem;">Add</button>
            <button class="btn-secondary" onclick={() => showNewTask = false} style="font-size:0.75rem;">Cancel</button>
          </div>
        </div>
      {/if}

      <!-- Progress -->
      {@const done = $tasks.filter(t => t.done).length}
      {@const total = $tasks.length}
      {#if total > 0}
        <div class="progress-section">
          <div class="progress-info">
            <span>{done} of {total} completed</span>
            <span class="progress-pct">{Math.round((done/total)*100)}%</span>
          </div>
          <div class="progress-track">
            <div class="progress-fill" style="width:{(done/total)*100}%;"></div>
          </div>
        </div>
      {/if}

      <div class="task-list">
        {#each $tasks as task, i}
          <div class="task-item" style="animation-delay:{i * 30}ms;">
            <button class="task-check" class:checked={task.done} onclick={() => toggleTask(task)}>
              {#if task.done}
                <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3"><polyline points="20 6 9 17 4 12"/></svg>
              {/if}
            </button>
            <div class="task-content">
              <span class="task-title" class:done={task.done}>{task.title}</span>
              {#if task.due_date}
                <span class="task-due">{formatDate(task.due_date)}</span>
              {/if}
            </div>
            {#if task.priority > 0}
              <span class="badge" style="background:{task.priority >= 2 ? 'var(--danger-soft)' : 'var(--warning-soft)'}; color:{task.priority >= 2 ? 'var(--danger)' : 'var(--warning)'};">
                {task.priority >= 2 ? "Urgent" : "High"}
              </span>
            {/if}
            <button class="btn-ghost" onclick={() => handleDeleteTask(task.id)}>
              <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><line x1="18" y1="6" x2="6" y2="18"/><line x1="6" y1="6" x2="18" y2="18"/></svg>
            </button>
          </div>
        {:else}
          <div class="empty-state" style="padding:2rem;">
            <p>No tasks yet</p>
            <span>Add a task to track your progress</span>
          </div>
        {/each}
      </div>
    {:else}
      <div class="empty-panel">
        <svg width="48" height="48" viewBox="0 0 24 24" fill="none" stroke="var(--text-muted)" stroke-width="1" stroke-linecap="round"><path d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z"/></svg>
        <p>Select a project</p>
      </div>
    {/if}
  </div>
</div>

<style>
  .projects-layout {
    display: flex;
    gap: 1.5rem;
    height: calc(100vh - 4rem);
    width: 100%;
    max-width: 100%;
    overflow: hidden;
  }
  .project-list {
    width: 320px;
    flex-shrink: 0;
    display: flex;
    flex-direction: column;
    border-right: 1px solid var(--border);
    padding-right: 1.5rem;
  }
  .list-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 1rem;
  }
  .list-title {
    font-size: 1rem;
    font-weight: 700;
    letter-spacing: -0.02em;
  }
  .new-form {
    padding: 1rem;
    margin-bottom: 0.75rem;
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }
  .new-form input, .new-form textarea, .new-form select {
    width: 100%;
  }
  .form-actions {
    display: flex;
    gap: 0.5rem;
  }
  .project-items {
    flex: 1;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 0.375rem;
  }
  .project-card {
    text-align: left;
    padding: 0.875rem;
    border-radius: var(--radius);
    background: var(--card-bg);
    border: 1px solid var(--border);
    cursor: pointer;
    transition: all var(--transition);
    width: 100%;
  }
  .project-card:hover {
    border-color: var(--accent-medium);
    box-shadow: var(--card-shadow);
  }
  .project-card.active {
    border-color: var(--accent);
    background: var(--accent-soft);
    box-shadow: 0 0 0 3px var(--accent-soft);
  }
  .project-name {
    font-weight: 600;
    font-size: 0.875rem;
    color: var(--text-primary);
  }
  .project-desc {
    font-size: 0.75rem;
    color: var(--text-secondary);
    margin-top: 0.25rem;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .project-meta {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    margin-top: 0.5rem;
  }
  .meta-date {
    font-size: 0.6875rem;
    color: var(--text-muted);
  }
  .task-panel {
    flex: 1;
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .panel-header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    margin-bottom: 1.25rem;
  }
  .panel-title {
    font-size: 1.25rem;
    font-weight: 700;
    letter-spacing: -0.02em;
  }
  .panel-subtitle {
    font-size: 0.8125rem;
    color: var(--text-secondary);
    margin-top: 0.125rem;
  }
  .progress-section {
    margin-bottom: 1.25rem;
  }
  .progress-info {
    display: flex;
    justify-content: space-between;
    font-size: 0.75rem;
    color: var(--text-muted);
    margin-bottom: 0.375rem;
    font-weight: 500;
  }
  .progress-pct { color: var(--success); font-weight: 700; }
  .progress-track {
    height: 6px;
    background: var(--bg-tertiary);
    border-radius: 3px;
    overflow: hidden;
  }
  .progress-fill {
    height: 100%;
    background: linear-gradient(90deg, var(--accent), var(--success));
    border-radius: 3px;
    transition: width 0.4s ease;
  }
  .task-list {
    flex: 1;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 0.375rem;
  }
  .task-item {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    padding: 0.75rem;
    background: var(--card-bg);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    transition: all var(--transition);
    animation: fadeIn 0.3s ease-out backwards;
  }
  .task-item:hover {
    border-color: var(--border-strong);
  }
  .task-check {
    width: 22px;
    height: 22px;
    border-radius: 6px;
    border: 2px solid var(--border-strong);
    background: transparent;
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
    transition: all var(--transition);
    padding: 0;
    color: white;
  }
  .task-check.checked {
    background: var(--success);
    border-color: var(--success);
  }
  .task-content {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 0.125rem;
  }
  .task-title {
    font-size: 0.8125rem;
    font-weight: 500;
  }
  .task-title.done {
    text-decoration: line-through;
    color: var(--text-muted);
  }
  .task-due {
    font-size: 0.6875rem;
    color: var(--text-muted);
  }
  .empty-state {
    text-align: center;
    padding: 2.5rem 1rem;
    color: var(--text-muted);
  }
  .empty-state p {
    font-weight: 600;
    font-size: 0.875rem;
    margin-bottom: 0.25rem;
  }
  .empty-state span {
    font-size: 0.75rem;
  }
  .empty-panel {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    height: 100%;
    gap: 0.75rem;
    color: var(--text-muted);
    font-size: 0.875rem;
    font-weight: 500;
  }
</style>
