<script>
  import { theme } from "../stores/app.js";

  function toggle() {
    theme.update((t) => (t === "light" ? "dark" : "light"));
  }
</script>

<button class="theme-btn" onclick={toggle}>
  <span class="theme-track" class:dark={$theme === "dark"}>
    <span class="theme-thumb" class:dark={$theme === "dark"}>
      {$theme === "light" ? "☀️" : "🌙"}
    </span>
  </span>
  <span class="theme-label">{$theme === "light" ? "Light" : "Dark"}</span>
</button>

<style>
  .theme-btn {
    display: flex;
    align-items: center;
    gap: 0.625rem;
    padding: 0.5rem 0.625rem;
    border-radius: 10px;
    border: none;
    background: rgba(255,255,255,0.04);
    color: var(--sidebar-text);
    cursor: pointer;
    font-size: 0.75rem;
    width: 100%;
    transition: background 0.15s;
  }
  .theme-btn:hover {
    background: rgba(255,255,255,0.08);
  }
  .theme-track {
    width: 36px;
    height: 20px;
    background: rgba(255,255,255,0.1);
    border-radius: 10px;
    position: relative;
    transition: background 0.2s;
    flex-shrink: 0;
  }
  .theme-track.dark {
    background: var(--accent);
  }
  .theme-thumb {
    position: absolute;
    left: 2px;
    top: 2px;
    width: 16px;
    height: 16px;
    border-radius: 50%;
    background: #1e1b4b;
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 0.5rem;
    transition: transform 0.2s;
  }
  .theme-thumb.dark {
    transform: translateX(16px);
  }
  .theme-label {
    font-weight: 500;
  }
</style>
