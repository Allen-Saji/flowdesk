<script>
  import { onMount, onDestroy } from "svelte";
  import { categories, expenses } from "../stores/budget.js";
  import { getCategories, createCategory, deleteCategory, getExpenses, createExpense, deleteExpense, importCsv } from "../utils/tauri.js";
  import { formatCurrency, todayISO } from "../utils/format.js";
  import Chart from "chart.js/auto";

  let showNewCategory = $state(false);
  let catName = $state(""); let catLimit = $state("");
  let showNewExpense = $state(false);
  let expCategoryId = $state(""); let expAmount = $state(""); let expDesc = $state("");
  let expDate = $state(todayISO()); let expType = $state("expense");
  let currentMonth = $state(new Date().toISOString().slice(0, 7));
  let showCsvImport = $state(false); let csvContent = $state("");
  let pieCanvas = $state(null); let barCanvas = $state(null);
  let pieChart = null; let barChart = null;

  onMount(loadData);
  onDestroy(() => { pieChart?.destroy(); barChart?.destroy(); });

  async function loadData() {
    try {
      $categories = await getCategories();
      $expenses = await getExpenses(currentMonth);
      setTimeout(updateCharts, 100);
    } catch (e) { console.error(e); }
  }

  function updateCharts() {
    const catTotals = {};
    $expenses.filter(e => e.entry_type === "expense").forEach(e => {
      const cat = $categories.find(c => c.id === e.category_id);
      catTotals[cat?.name || "Other"] = (catTotals[cat?.name || "Other"] || 0) + e.amount;
    });
    const colors = ["#6366f1","#8b5cf6","#06b6d4","#10b981","#f59e0b","#ef4444","#ec4899","#14b8a6"];

    if (pieCanvas) {
      pieChart?.destroy();
      pieChart = new Chart(pieCanvas, {
        type: "doughnut",
        data: {
          labels: Object.keys(catTotals),
          datasets: [{ data: Object.values(catTotals), backgroundColor: colors, borderWidth: 0, borderRadius: 4 }],
        },
        options: { responsive: true, cutout: "65%", plugins: { legend: { position: "bottom", labels: { padding: 16, usePointStyle: true, pointStyle: "circle", font: { size: 11 } } } } },
      });
    }
    if (barCanvas) {
      barChart?.destroy();
      barChart = new Chart(barCanvas, {
        type: "bar",
        data: {
          labels: $categories.map(c => c.name),
          datasets: [
            { label: "Budget", data: $categories.map(c => c.monthly_limit || 0), backgroundColor: "rgba(99,102,241,0.15)", borderColor: "#6366f1", borderWidth: 1.5, borderRadius: 6 },
            { label: "Actual", data: $categories.map(c => $expenses.filter(e => e.category_id === c.id && e.entry_type === "expense").reduce((s, e) => s + e.amount, 0)), backgroundColor: "rgba(239,68,68,0.15)", borderColor: "#ef4444", borderWidth: 1.5, borderRadius: 6 },
          ],
        },
        options: { responsive: true, scales: { y: { beginAtZero: true, grid: { color: "rgba(0,0,0,0.04)" } }, x: { grid: { display: false } } }, plugins: { legend: { labels: { usePointStyle: true, pointStyle: "circle", font: { size: 11 } } } } },
      });
    }
  }

  async function handleCreateCategory() {
    if (!catName.trim()) return;
    try { await createCategory(catName, parseFloat(catLimit) || null); catName = ""; catLimit = ""; showNewCategory = false; await loadData(); } catch (e) { console.error(e); }
  }
  async function handleCreateExpense() {
    if (!expAmount || !expCategoryId) return;
    try { await createExpense(parseInt(expCategoryId), parseFloat(expAmount), expDesc, expDate, expType); expAmount = ""; expDesc = ""; showNewExpense = false; await loadData(); } catch (e) { console.error(e); }
  }
  async function handleDeleteExpense(id) { try { await deleteExpense(id); await loadData(); } catch (e) { console.error(e); } }
  async function handleCsvImport() {
    if (!csvContent.trim()) return;
    try { await importCsv(csvContent, { date: 0, amount: 1, description: 2, category: 3 }); csvContent = ""; showCsvImport = false; await loadData(); } catch (e) { console.error(e); }
  }
  function changeMonth(delta) {
    const [y, m] = currentMonth.split("-").map(Number);
    const d = new Date(y, m - 1 + delta, 1);
    currentMonth = d.toISOString().slice(0, 7); loadData();
  }

  let totalExp = $derived($expenses.filter(e => e.entry_type === "expense").reduce((s, e) => s + e.amount, 0));
  let totalInc = $derived($expenses.filter(e => e.entry_type === "income").reduce((s, e) => s + e.amount, 0));
</script>

<div class="budget-page animate-in">
  <div style="display:flex; align-items:center; justify-content:space-between; margin-bottom:1.5rem;">
    <div>
      <h1 class="page-title">Budget</h1>
      <p class="page-subtitle">Track income and expenses</p>
    </div>
    <div style="display:flex; gap:0.5rem;">
      <button class="btn-secondary" onclick={() => showCsvImport = !showCsvImport} style="font-size:0.75rem; padding:0.375rem 0.75rem;">CSV</button>
      <button class="btn-secondary" onclick={() => showNewCategory = !showNewCategory} style="font-size:0.75rem; padding:0.375rem 0.75rem;">+ Category</button>
      <button class="btn-primary" onclick={() => showNewExpense = !showNewExpense} style="font-size:0.75rem; padding:0.375rem 0.75rem;">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5"><line x1="12" y1="5" x2="12" y2="19"/><line x1="5" y1="12" x2="19" y2="12"/></svg>
        Entry
      </button>
    </div>
  </div>

  <!-- Month + Summary -->
  <div class="summary-bar">
    <div style="display:flex; align-items:center; gap:0.75rem;">
      <button class="btn-ghost" onclick={() => changeMonth(-1)}>
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polyline points="15 18 9 12 15 6"/></svg>
      </button>
      <span style="font-weight:700; font-size:0.875rem;">{currentMonth}</span>
      <button class="btn-ghost" onclick={() => changeMonth(1)}>
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polyline points="9 18 15 12 9 6"/></svg>
      </button>
    </div>
    <div style="display:flex; gap:1.5rem; font-size:0.8125rem;">
      <span>Income <strong style="color:var(--success);">{formatCurrency(totalInc)}</strong></span>
      <span>Expenses <strong style="color:var(--danger);">{formatCurrency(totalExp)}</strong></span>
      <span>Net <strong style="color:{totalInc - totalExp >= 0 ? 'var(--success)' : 'var(--danger)'};">{formatCurrency(totalInc - totalExp)}</strong></span>
    </div>
  </div>

  {#if showCsvImport}
    <div class="card" style="padding:1rem; margin-bottom:1rem;">
      <p style="font-size:0.75rem; color:var(--text-muted); margin-bottom:0.5rem;">Paste CSV (date, amount, description, category):</p>
      <textarea bind:value={csvContent} rows="4" style="width:100%; font-family:monospace; font-size:0.75rem; margin-bottom:0.5rem;"></textarea>
      <div style="display:flex; gap:0.5rem;">
        <button class="btn-primary" onclick={handleCsvImport} style="font-size:0.75rem;">Import</button>
        <button class="btn-secondary" onclick={() => showCsvImport = false} style="font-size:0.75rem;">Cancel</button>
      </div>
    </div>
  {/if}
  {#if showNewCategory}
    <div class="card" style="padding:1rem; margin-bottom:1rem;">
      <div style="display:flex; gap:0.5rem;">
        <input bind:value={catName} placeholder="Category name" style="flex:1;" />
        <input bind:value={catLimit} type="number" placeholder="Monthly limit" style="width:140px;" />
        <button class="btn-primary" onclick={handleCreateCategory} style="font-size:0.75rem;">Add</button>
        <button class="btn-secondary" onclick={() => showNewCategory = false} style="font-size:0.75rem;">Cancel</button>
      </div>
    </div>
  {/if}
  {#if showNewExpense}
    <div class="card" style="padding:1rem; margin-bottom:1rem;">
      <div style="display:flex; gap:0.5rem; margin-bottom:0.5rem;">
        <select bind:value={expCategoryId} style="flex:1;">
          <option value="">Category</option>
          {#each $categories as c}<option value={c.id}>{c.name}</option>{/each}
        </select>
        <select bind:value={expType} style="width:120px;">
          <option value="expense">Expense</option>
          <option value="income">Income</option>
        </select>
      </div>
      <div style="display:flex; gap:0.5rem;">
        <input bind:value={expAmount} type="number" step="0.01" placeholder="Amount" style="width:120px;" />
        <input bind:value={expDesc} placeholder="Description" style="flex:1;" />
        <input type="date" bind:value={expDate} style="width:150px;" />
        <button class="btn-primary" onclick={handleCreateExpense} style="font-size:0.75rem;">Add</button>
        <button class="btn-secondary" onclick={() => showNewExpense = false} style="font-size:0.75rem;">Cancel</button>
      </div>
    </div>
  {/if}

  <!-- Charts -->
  <div class="charts-grid">
    <div class="card chart-card">
      <h3 class="chart-title">By Category</h3>
      <canvas bind:this={pieCanvas}></canvas>
    </div>
    <div class="card chart-card">
      <h3 class="chart-title">Budget vs Actual</h3>
      <canvas bind:this={barCanvas}></canvas>
    </div>
  </div>

  <!-- Entries -->
  <h3 style="font-size:0.875rem; font-weight:700; margin-top:1.5rem; margin-bottom:0.75rem; letter-spacing:-0.02em;">Entries</h3>
  <div style="display:flex; flex-direction:column; gap:0.375rem; max-height:260px; overflow-y:auto;">
    {#each $expenses as exp}
      <div class="expense-row">
        <div class="expense-indicator" style="background:{exp.entry_type === 'income' ? 'var(--success)' : 'var(--danger)'};">
          {exp.entry_type === "income" ? "+" : "-"}
        </div>
        <div style="flex:1; min-width:0;">
          <div style="font-size:0.8125rem; font-weight:500;">{exp.description || "No description"}</div>
          <div style="font-size:0.6875rem; color:var(--text-muted);">
            {exp.date} · {$categories.find(c => c.id === exp.category_id)?.name || "—"}
          </div>
        </div>
        <span style="font-weight:700; font-size:0.875rem; font-variant-numeric:tabular-nums; color:{exp.entry_type === 'income' ? 'var(--success)' : 'var(--danger)'};">
          {formatCurrency(exp.amount)}
        </span>
        <button class="btn-ghost" onclick={() => handleDeleteExpense(exp.id)}>
          <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><line x1="18" y1="6" x2="6" y2="18"/><line x1="6" y1="6" x2="18" y2="18"/></svg>
        </button>
      </div>
    {:else}
      <p style="color:var(--text-muted); font-size:0.8125rem; text-align:center; padding:1.5rem;">No entries this month</p>
    {/each}
  </div>
</div>

<style>
  .budget-page { max-width: 960px; }
  .page-title { font-size: 1.5rem; font-weight: 700; letter-spacing: -0.03em; }
  .page-subtitle { font-size: 0.8125rem; color: var(--text-muted); margin-top: 0.25rem; }
  .summary-bar {
    display: flex; align-items: center; justify-content: space-between;
    padding: 0.75rem 1rem; background: var(--card-bg);
    border: 1px solid var(--border); border-radius: var(--radius);
    margin-bottom: 1rem;
  }
  .charts-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 1rem; }
  .chart-card { padding: 1.25rem; }
  .chart-title { font-size: 0.8125rem; font-weight: 700; margin-bottom: 0.75rem; letter-spacing: -0.02em; }
  .expense-row {
    display: flex; align-items: center; gap: 0.75rem;
    padding: 0.625rem 0.75rem; background: var(--card-bg);
    border: 1px solid var(--border); border-radius: var(--radius-sm);
    transition: all var(--transition);
  }
  .expense-row:hover { border-color: var(--border-strong); }
  .expense-indicator {
    width: 24px; height: 24px; border-radius: 6px;
    display: flex; align-items: center; justify-content: center;
    font-size: 0.75rem; font-weight: 700; color: white; flex-shrink: 0;
  }
</style>
