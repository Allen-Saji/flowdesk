<script>
  import { onMount } from "svelte";
  import { currentPage, isLocked, hasPin, theme } from "./lib/stores/app.js";
  import { checkHasPin } from "./lib/utils/tauri.js";
  import Sidebar from "./lib/components/Sidebar.svelte";
  import Dashboard from "./lib/components/Dashboard.svelte";
  import Projects from "./lib/components/Projects.svelte";
  import Goals from "./lib/components/Goals.svelte";
  import Calendar from "./lib/components/Calendar.svelte";
  import Budget from "./lib/components/Budget.svelte";
  import Timer from "./lib/components/Timer.svelte";
  import Settings from "./lib/components/Settings.svelte";
  import PinLock from "./lib/components/PinLock.svelte";

  const pages = {
    dashboard: Dashboard,
    projects: Projects,
    goals: Goals,
    calendar: Calendar,
    budget: Budget,
    timer: Timer,
    settings: Settings,
  };

  let ready = $state(false);

  onMount(async () => {
    // Apply saved theme
    const saved = localStorage.getItem("theme") || "light";
    theme.set(saved);

    try {
      const pinExists = await checkHasPin();
      hasPin.set(pinExists);
      if (!pinExists) {
        isLocked.set(true); // show setup screen
      }
    } catch {
      hasPin.set(false);
      isLocked.set(true);
    }
    ready = true;
  });
</script>

{#if ready}
  {#if $isLocked}
    <PinLock />
  {:else}
    <Sidebar />
    <main style="flex:1; overflow-y:auto; overflow-x:hidden; background:var(--bg-primary); padding:2rem 2.5rem; min-width:0;">
      {#each Object.entries(pages) as [name, Component]}
        {#if $currentPage === name}
          <Component />
        {/if}
      {/each}
    </main>
  {/if}
{/if}
