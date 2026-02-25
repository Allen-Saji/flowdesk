<script>
  import { isLocked, hasPin } from "../stores/app.js";
  import { setPin, verifyPin } from "../utils/tauri.js";

  let pin = $state("");
  let confirmPin = $state("");
  let error = $state("");
  let isSetup = $derived(!$hasPin);
  let shaking = $state(false);

  async function handleSubmit() {
    error = "";
    if (isSetup) {
      if (pin.length < 4) { error = "PIN must be at least 4 digits"; return; }
      if (pin !== confirmPin) { error = "PINs do not match"; return; }
      try {
        await setPin(pin);
        hasPin.set(true);
        isLocked.set(false);
      } catch (e) { error = "Failed to set PIN: " + e; }
    } else {
      try {
        const valid = await verifyPin(pin);
        if (valid) {
          isLocked.set(false);
        } else {
          error = "Incorrect PIN";
          pin = "";
          shaking = true;
          setTimeout(() => shaking = false, 500);
        }
      } catch (e) { error = "Error: " + e; }
    }
  }

  function handleKeydown(e) {
    if (e.key === "Enter") handleSubmit();
  }
</script>

<div class="lock-screen">
  <div class="lock-bg"></div>
  <div class="lock-card" class:shake={shaking}>
    <div class="lock-logo">
      <img src="/logo.svg" alt="Flowdesk" width="56" height="56" style="border-radius:14px;" />
    </div>
    <h2 class="lock-title">{isSetup ? "Welcome to Flowdesk" : "Welcome back"}</h2>
    <p class="lock-subtitle">
      {isSetup ? "Set a PIN to protect your workspace" : "Enter your PIN to continue"}
    </p>

    <div class="lock-form">
      <input
        type="password"
        bind:value={pin}
        placeholder={isSetup ? "Create PIN" : "Enter PIN"}
        onkeydown={handleKeydown}
        maxlength="8"
        class="pin-input"
      />

      {#if isSetup}
        <input
          type="password"
          bind:value={confirmPin}
          placeholder="Confirm PIN"
          onkeydown={handleKeydown}
          maxlength="8"
          class="pin-input"
        />
      {/if}

      {#if error}
        <p class="lock-error">{error}</p>
      {/if}

      <button class="btn-primary lock-btn" onclick={handleSubmit}>
        {isSetup ? "Get Started" : "Unlock"}
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round"><polyline points="9 18 15 12 9 6"/></svg>
      </button>
    </div>
  </div>
</div>

<style>
  .lock-screen {
    display: flex;
    align-items: center;
    justify-content: center;
    height: 100vh;
    width: 100vw;
    background: var(--bg-primary);
    position: relative;
    overflow: hidden;
  }
  .lock-bg {
    position: absolute;
    inset: 0;
    background:
      radial-gradient(ellipse at 20% 50%, rgba(99,102,241,0.08) 0%, transparent 50%),
      radial-gradient(ellipse at 80% 20%, rgba(139,92,246,0.06) 0%, transparent 50%),
      radial-gradient(ellipse at 50% 80%, rgba(99,102,241,0.04) 0%, transparent 50%);
  }
  .lock-card {
    position: relative;
    background: var(--card-bg);
    border: 1px solid var(--border);
    padding: 2.5rem;
    border-radius: 20px;
    box-shadow: 0 8px 32px rgba(0,0,0,0.06), 0 2px 8px rgba(0,0,0,0.04);
    width: 380px;
    text-align: center;
    animation: fadeIn 0.4s ease-out;
  }
  .lock-logo {
    margin-bottom: 1.25rem;
  }
  .lock-title {
    font-size: 1.25rem;
    font-weight: 700;
    color: var(--text-primary);
    letter-spacing: -0.03em;
    margin-bottom: 0.375rem;
  }
  .lock-subtitle {
    color: var(--text-muted);
    font-size: 0.8125rem;
    margin-bottom: 1.75rem;
  }
  .lock-form {
    display: flex;
    flex-direction: column;
    gap: 0.625rem;
  }
  .pin-input {
    text-align: center;
    font-size: 1.5rem;
    letter-spacing: 0.5rem;
    padding: 0.75rem;
    border-radius: var(--radius);
    background: var(--bg-tertiary);
    border: 1px solid var(--border);
  }
  .pin-input:focus {
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-soft);
  }
  .lock-error {
    color: var(--danger);
    font-size: 0.75rem;
    font-weight: 500;
  }
  .lock-btn {
    padding: 0.75rem;
    font-size: 0.875rem;
    font-weight: 600;
    margin-top: 0.5rem;
    border-radius: var(--radius);
  }
  .shake {
    animation: shake 0.4s ease-in-out;
  }
  @keyframes shake {
    0%, 100% { transform: translateX(0); }
    20%, 60% { transform: translateX(-8px); }
    40%, 80% { transform: translateX(8px); }
  }
</style>
