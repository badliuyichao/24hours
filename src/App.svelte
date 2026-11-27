<script lang="ts">
  import { onMount } from "svelte";
  import { day } from "./stores/day.svelte";
  import { theme } from "./stores/theme.svelte";
  import {
    addDays,
    DAY_MINUTES,
    formatMinutes,
    localDayKey,
    monthDayLabel,
    relativeDayLabel,
    weekdayLabel,
  } from "./time";
  import { openDataFile } from "./api";
  import Ring24 from "./components/Ring24.svelte";
  import AddItem from "./components/AddItem.svelte";
  import ItemList from "./components/ItemList.svelte";
  import ThemeToggle from "./components/ThemeToggle.svelte";

  // 悬停高亮与编辑中的事项：环和列表共用
  let hoveredId = $state<string | null>(null);
  let editingId = $state<string | null>(null);

  // 「今天」按钮的可用状态要跟着系统日期走，所以每次渲染重新算
  let isToday = $derived(day.day === localDayKey(new Date()));
  let relative = $derived(relativeDayLabel(day.day));
  let total = $derived(day.items.reduce((sum, it) => sum + it.minutes, 0));

  function go(delta: number) {
    day.load(addDays(day.day, delta));
  }

  function onDatePicked(e: Event) {
    const value = (e.currentTarget as HTMLInputElement).value;
    if (/^\d{4}-\d{2}-\d{2}$/.test(value)) day.load(value);
  }

  // 键盘：← → 切日期（输入框聚焦时不抢）
  function onKeydown(e: KeyboardEvent) {
    const el = e.target as HTMLElement | null;
    if (el && (el.tagName === "INPUT" || el.tagName === "TEXTAREA" || el.isContentEditable)) return;
    if (e.key === "ArrowLeft") go(-1);
    else if (e.key === "ArrowRight") go(1);
  }

  onMount(() => {
    void theme.init();
    void day.load();
  });
</script>

<svelte:window onkeydown={onKeydown} />

<div class="app">
  <header class="datebar">
    <div class="date-group">
      <button class="nav-btn" type="button" title="前一天" aria-label="前一天" disabled={day.loading} onclick={() => go(-1)}>‹</button>
      <input class="date num" type="date" value={day.day} onchange={onDatePicked} aria-label="选择日期" />
      <button class="nav-btn" type="button" title="后一天" aria-label="后一天" disabled={day.loading} onclick={() => go(1)}>›</button>
    </div>
    <span class="day-label">{weekdayLabel(day.day)}{relative ? ` · ${relative}` : ""}</span>
    {#if !isToday}
      <button class="btn chip" type="button" onclick={() => day.load(localDayKey(new Date()))}>今天</button>
    {/if}
    <span class="flex-spacer"></span>
    <ThemeToggle />
  </header>

  {#if day.error}
    <div class="error-bar" role="alert">
      <span>{day.error}</span>
      <button class="icon-btn" type="button" aria-label="关闭提示" onclick={() => (day.error = "")}>×</button>
    </div>
  {/if}

  {#if !day.persisted && day.copiedFrom}
    <p class="copied-note">沿用 {monthDayLabel(day.copiedFrom)} 的事项，改动后会保存为这一天</p>
  {/if}

  <main class="content">
    <section class="card overview">
      <h2 class="card-title">时间分配</h2>
      <div class="overview-body">
        <div class="ring-box">
          <Ring24 items={day.items} bind:hoveredId onSelect={(id) => (editingId = id)} />
        </div>
        <div class="vsep" aria-hidden="true"></div>
        <div class="legend">
          <div class="stat">
            <span class="stat-label">已分配</span>
            <strong class="stat-value num">{formatMinutes(total)}</strong>
          </div>
          <div class="stat">
            <span class="stat-label">剩余</span>
            <strong class="stat-value-secondary num">{formatMinutes(DAY_MINUTES - total)}</strong>
          </div>
        </div>
      </div>
    </section>

    <AddItem />

    <section class="card list-card">
      <h2 class="card-title">活动明细</h2>
      <ItemList bind:hoveredId bind:editingId />
    </section>
  </main>

  <footer class="page-footer">
    <span class="total-line">合计 <strong class="num">{formatMinutes(total)}</strong> <span class="muted">/ 24 小时</span></span>
    <button class="link" type="button" title="用系统默认程序打开 data.json" onclick={openDataFile}>数据文件</button>
  </footer>
</div>

<style>
  .app {
    min-height: 100%;
    display: flex;
    flex-direction: column;
    background: var(--bg);
    /* 桌面参考宽度 600–640：以 620 为目标，窗口更窄时内容流式收缩。 */
    width: 100%;
    max-width: 640px;
    margin: 0 auto;
    padding: 12px 20px 10px;
  }

  /* 日期行：连体分段条（‹│日期│›）+ 状态文本 + 主题控件 */
  .datebar {
    flex: none;
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 12px;
    padding-bottom: 20px;
  }

  .date-group {
    flex: none;
    display: inline-flex;
    align-items: stretch;
    border: 1px solid var(--border-strong);
    border-radius: 10px;
    background: var(--control-bg);
    overflow: hidden;
  }

  .nav-btn {
    flex: none;
    width: 40px;
    border: none;
    background: transparent;
    color: var(--text-secondary);
    font-size: 18px;
    line-height: 1;
    transition: background 0.12s ease, color 0.12s ease;
  }

  .nav-btn:hover:not(:disabled) {
    background: var(--control-hover);
    color: var(--text-primary);
  }

  .date {
    width: 158px;
    height: 36px;
    border: none;
    border-left: 1px solid var(--border-strong);
    border-right: 1px solid var(--border-strong);
    border-radius: 0;
    background: transparent;
    text-align: center;
  }

  .date:focus {
    box-shadow: none;
    background: var(--control-hover);
  }

  .day-label {
    color: var(--text-primary);
    font-size: 14px;
    white-space: nowrap;
  }

  .chip {
    height: 30px;
    padding: 0 12px;
    border-radius: 8px;
    font-size: 13px;
  }

  .flex-spacer {
    flex: 1 1 auto;
    min-width: 12px;
  }

  .error-bar {
    flex: none;
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 12px;
    padding: 6px 10px 6px 14px;
    border: 1px solid var(--error-border);
    border-radius: 10px;
    background: var(--error-bg);
    color: var(--error-text);
    font-size: 13px;
  }

  .error-bar span {
    flex: 1;
    min-width: 0;
  }

  .copied-note {
    flex: none;
    margin: 0 0 12px;
    font-size: 13px;
    color: var(--text-secondary);
  }

  .content {
    flex: 1 1 auto;
    min-height: 0;
    display: flex;
    flex-direction: column;
    gap: 18px;
  }

  /* ── 时间分配卡片：环 │ 细分隔线 │ 已分配 / 剩余 ── */
  .overview {
    flex: none;
  }

  .card-title {
    margin: 0;
    padding: 16px 20px 12px;
    color: var(--text-primary);
    font-size: 19px;
    font-weight: 700;
    letter-spacing: 0.2px;
  }

  .overview-body {
    display: flex;
    align-items: center;
    gap: 26px;
    padding: 2px 20px 18px;
  }

  .ring-box {
    flex: none;
    width: 208px;
    height: 208px;
  }

  .vsep {
    flex: none;
    width: 1px;
    align-self: stretch;
    margin: 10px 0;
    background: var(--separator);
  }

  .legend {
    flex: 1 1 auto;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 22px;
  }

  .stat {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .stat-label {
    color: var(--text-primary);
    font-size: 15px;
    font-weight: 500;
  }

  .stat-value {
    color: var(--text-primary);
    font-size: 30px;
    font-weight: 700;
    line-height: 1.1;
    letter-spacing: -0.02em;
  }

  .stat-value-secondary {
    color: var(--text-primary);
    font-size: 21px;
    font-weight: 600;
    line-height: 1.1;
  }

  .list-card {
    flex: 1 1 auto;
    min-height: 140px;
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  /* 页脚在页面背景上（卡片外），同原型 */
  .page-footer {
    flex: none;
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 12px;
    padding: 14px 4px 6px;
    color: var(--text-primary);
    font-size: 15px;
  }

  .total-line strong {
    font-size: 17px;
    font-weight: 700;
  }

  .muted {
    color: var(--text-muted);
    font-size: 13px;
  }

  .link {
    padding: 0;
    border: none;
    background: transparent;
    color: var(--accent);
    font-size: 13px;
    text-decoration: underline;
    text-underline-offset: 3px;
  }

  .link:hover {
    color: var(--accent-hover);
  }

  .link:focus-visible {
    outline-offset: 1px;
  }

  /* 窄窗（< 560 逻辑像素）：概览改上下布局，环居中，统计并排 */
  @media (max-width: 559px) {
    .app {
      padding: 10px 16px 10px;
    }

    .datebar {
      padding-bottom: 14px;
      gap: 8px;
    }

    .content {
      gap: 14px;
    }

    .overview-body {
      flex-direction: column;
      gap: 14px;
    }

    .ring-box {
      width: 180px;
      height: 180px;
    }

    .vsep {
      display: none;
    }

    .legend {
      flex-direction: row;
      justify-content: center;
      gap: 32px;
    }

    .stat-value {
      font-size: 24px;
    }

    .stat-value-secondary {
      font-size: 18px;
    }
  }
</style>
