<script lang="ts">
  import { onMount } from "svelte";
  import { day } from "./stores/day.svelte";
  import { theme } from "./stores/theme.svelte";
  import {
    addDays,
    formatMinutes,
    localDayKey,
    monthDayLabel,
    percentOfDay,
    relativeDayLabel,
    weekdayLabel,
  } from "./time";
  import { openDataFile } from "./api";
  import { BASE_HEIGHT, BASE_WIDTH, enforcePhoneRatio } from "./windowShape";
  import Ring24 from "./components/Ring24.svelte";
  import AddItem from "./components/AddItem.svelte";
  import ItemList from "./components/ItemList.svelte";
  import ThemeToggle from "./components/ThemeToggle.svelte";

  // 悬停高亮与编辑中的事项：环和列表共用
  let hoveredId = $state<string | null>(null);
  let editingId = $state<string | null>(null);

  // 界面按 iPhone 14 的逻辑尺寸 390×844 设计。窗口始终保持 iPhone 的比例，
  // 大小变化时整个界面等比缩放，不重排。
  let scale = $state(1);

  function fit() {
    scale = Math.min(window.innerWidth / BASE_WIDTH, window.innerHeight / BASE_HEIGHT);
  }

  // 「今天」按钮的可用状态要跟着系统日期走，所以每次渲染重新算
  let isToday = $derived(day.day === localDayKey(new Date()));
  let relative = $derived(relativeDayLabel(day.day));
  let total = $derived(day.items.reduce((sum, it) => sum + it.minutes, 0));

  function onResize() {
    fit();
    enforcePhoneRatio();
  }

  onMount(() => {
    onResize();
    window.addEventListener("resize", onResize);
    void theme.init();
    void day.load();
    return () => window.removeEventListener("resize", onResize);
  });

  function go(delta: number) {
    day.load(addDays(day.day, delta));
  }

  function onDatePicked(e: Event) {
    const value = (e.currentTarget as HTMLInputElement).value;
    if (/^\d{4}-\d{2}-\d{2}$/.test(value)) day.load(value);
  }
</script>

<div class="stage">
  <div class="screen aurora" style:--scale={scale}>
    <header class="top">
      <div class="brand-row">
        <div class="brand">
          <span class="logo" aria-hidden="true"></span>
          <span class="title">24hours</span>
          <span class="version">v{__APP_VERSION__}</span>
        </div>
        <ThemeToggle />
      </div>
      <div class="date-row">
        <button class="icon-btn arrow" type="button" title="前一天" aria-label="前一天" disabled={day.loading} onclick={() => go(-1)}>‹</button>
        <input class="date" type="date" value={day.day} onchange={onDatePicked} aria-label="选择日期" />
        <button class="icon-btn arrow" type="button" title="后一天" aria-label="后一天" disabled={day.loading} onclick={() => go(1)}>›</button>
        <span class="day-label">{weekdayLabel(day.day)}{relative ? ` · ${relative}` : ""}</span>
        {#if !isToday}
          <button class="btn chip" type="button" onclick={() => day.load(localDayKey(new Date()))}>今天</button>
        {/if}
      </div>
    </header>

    {#if day.error}
      <div class="error-bar" role="alert">
        <span>{day.error}</span>
        <button class="icon-btn" type="button" aria-label="关闭提示" onclick={() => (day.error = "")}>×</button>
      </div>
    {/if}

    <section class="ring-area">
      <div class="ring-box">
        <Ring24 items={day.items} bind:hoveredId onSelect={(id) => (editingId = id)} />
      </div>
      <p class="copied-note">
        {#if !day.persisted && day.copiedFrom}
          沿用 {monthDayLabel(day.copiedFrom)} 的事项，改动后会保存为这一天
        {/if}
      </p>
    </section>

    <section class="bottom">
      <AddItem />
      <ItemList bind:hoveredId bind:editingId />
      <footer class="total">
        <span>合计</span>
        <strong>{formatMinutes(total)}</strong>
        <span class="muted">/ 24 小时（{percentOfDay(total)}）</span>
        <button class="link" type="button" title="用系统默认程序打开 data.json" onclick={openDataFile}>数据文件</button>
      </footer>
    </section>
  </div>
</div>

<style>
  .stage {
    position: fixed;
    inset: 0;
    background: var(--bg);
  }

  /* 固定 390×844 的画布，居中后整体缩放 */
  .screen {
    position: absolute;
    left: 50%;
    top: 50%;
    width: 390px;
    height: 844px;
    margin: -422px 0 0 -195px;
    transform: scale(var(--scale));
    transform-origin: center center;
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 10px 16px 12px;
    border-radius: 6px;
  }

  .top {
    flex: none;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .brand-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .brand {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  /* 迷你环：与图标同一个形象 */
  .logo {
    width: 18px;
    height: 18px;
    border-radius: 50%;
    background: conic-gradient(
      #12b5b0 0 120deg,
      #f0c75e 120deg 210deg,
      #e8899c 210deg 240deg,
      rgba(120, 135, 160, 0.4) 240deg 360deg
    );
    -webkit-mask: radial-gradient(circle, transparent 0 5px, #000 5.5px);
    mask: radial-gradient(circle, transparent 0 5px, #000 5.5px);
  }

  .title {
    font-size: 15px;
    font-weight: 700;
    letter-spacing: 0.2px;
  }

  .version {
    color: var(--text-muted);
    font-size: 12px;
  }

  .date-row {
    display: flex;
    align-items: center;
    gap: 4px;
  }

  .arrow {
    font-size: 20px;
    line-height: 1;
  }

  .date {
    width: 134px;
    text-align: center;
  }

  .day-label {
    flex: 1 1 auto;
    min-width: 0;
    text-align: center;
    color: var(--text-secondary);
    white-space: nowrap;
  }

  .chip {
    height: 32px;
    padding: 0 12px;
  }

  .error-bar {
    flex: none;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 2px 6px 2px 12px;
    border-radius: 14px;
    background: var(--error-bg);
    color: var(--error-text);
    -webkit-backdrop-filter: blur(16px);
    backdrop-filter: blur(16px);
  }

  .error-bar span {
    flex: 1;
  }

  .error-bar .icon-btn {
    color: inherit;
  }

  .ring-area {
    flex: none;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
  }

  .ring-box {
    width: 330px;
    height: 300px;
  }

  /* 高度留出来：有没有「沿用」提示，下面的位置都不跳 */
  .copied-note {
    margin: 0;
    min-height: 18px;
    font-size: 12px;
    color: var(--text-secondary);
    text-align: center;
  }

  .bottom {
    flex: 1 1 auto;
    min-height: 0;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .total {
    flex: none;
    display: flex;
    align-items: baseline;
    gap: 6px;
    padding: 0 8px;
    color: var(--text-secondary);
    font-size: 13px;
  }

  .total strong {
    color: var(--text-primary);
    font-size: 15px;
    font-variant-numeric: tabular-nums;
  }

  .muted {
    color: var(--text-muted);
    font-size: 12px;
  }

  .link {
    margin-left: auto;
    padding: 0;
    border: none;
    background: transparent;
    color: var(--text-muted);
    font-size: 12px;
    text-decoration: underline;
    text-underline-offset: 3px;
  }

  .link:hover {
    color: var(--text-primary);
  }
</style>
