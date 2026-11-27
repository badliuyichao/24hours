<script lang="ts">
  import { theme } from "../stores/theme.svelte";
  import type { ThemePreference } from "../types";

  const options: { value: ThemePreference; label: string; icon: "sun" | "system" | "moon" }[] = [
    { value: "light", label: "浅色", icon: "sun" },
    { value: "system", label: "跟随系统", icon: "system" },
    { value: "dark", label: "深色", icon: "moon" },
  ];
</script>

<div class="toggle" role="radiogroup" aria-label="外观">
  {#each options as o (o.value)}
    <button
      type="button"
      role="radio"
      class:active={theme.preference === o.value}
      aria-checked={theme.preference === o.value}
      aria-label={o.label}
      title={o.label}
      onclick={() => theme.set(o.value)}
    >
      {#if o.icon === "sun"}
        <svg viewBox="0 0 24 24" width="16" height="16" aria-hidden="true">
          <circle cx="12" cy="12" r="4" />
          <path d="M12 2.6v2.3M12 19.1v2.3M2.6 12h2.3M19.1 12h2.3M5.4 5.4l1.6 1.6M17 17l1.6 1.6M5.4 18.6 7 17M17 7l1.6-1.6" />
        </svg>
      {:else if o.icon === "moon"}
        <svg viewBox="0 0 24 24" width="16" height="16" aria-hidden="true">
          <path d="M20.2 14.6A8.6 8.6 0 0 1 9.4 3.8a8.6 8.6 0 1 0 10.8 10.8Z" />
        </svg>
      {:else}
        <svg viewBox="0 0 24 24" width="16" height="16" aria-hidden="true">
          <circle cx="12" cy="12" r="8.2" />
          <path class="half" d="M12 3.8a8.2 8.2 0 0 1 0 16.4Z" />
        </svg>
      {/if}
    </button>
  {/each}
</div>

<style>
  /* 选中态是浅薄荷绿药丸 + 深色图标（原型实测 #DBEFE9），不是深绿填充 */
  .toggle {
    flex: none;
    display: inline-flex;
    gap: 2px;
    padding: 3px;
    border: 1px solid var(--border);
    border-radius: 11px;
    background: var(--control-bg);
  }

  button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 40px;
    height: 30px;
    padding: 0;
    border: none;
    border-radius: 8px;
    background: transparent;
    color: var(--text-muted);
    transition:
      background 0.12s ease,
      color 0.12s ease;
  }

  button:hover:not(.active) {
    background: var(--control-hover);
    color: var(--text-secondary);
  }

  button.active {
    background: var(--accent-soft);
    color: var(--text-primary);
  }
</style>
