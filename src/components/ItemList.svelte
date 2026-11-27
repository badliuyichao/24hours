<script lang="ts">
  import { tick, untrack } from "svelte";
  import ColorPicker from "./ColorPicker.svelte";
  import { day } from "../stores/day.svelte";
  import { formatMinutes, joinMinutes, percentOfDay } from "../time";
  import type { Item } from "../types";

  let {
    hoveredId = $bindable(null),
    editingId = $bindable(null),
  }: {
    /** 悬停高亮的活动，与环共用。 */
    hoveredId?: string | null;
    /** 正在行内编辑的活动（点行、点环上的弧都会设置）。 */
    editingId?: string | null;
  } = $props();

  // 编辑中的副本：改的是它，点保存才写回 store。小时 / 分钟拆成两个输入框的值。
  type Draft = Item & { hours: string | number; mins: string | number };
  let draft = $state<Draft | null>(null);
  let nameInput = $state<HTMLInputElement | null>(null);

  const busy = $derived(day.saving || day.loading);

  // 记住上次见过的日期：切日期时即使事项被「沿用」带出同样的 id，也要结束编辑。
  let lastDay: string | null = null;

  // editingId / day.day 变化时维护编辑草稿：
  //   - 点行、点环上的弧（editingId 变）→ 建立草稿并聚焦输入框
  //   - 切换日期（day.day 变）→ 结束编辑（草稿不跨日）
  // ⚠️ effect 里绝不能读 draft 再写 draft（哪怕只在 if 里读）：
  //   同一个 effect 读写同一个 $state 会无限自触发
  //   （effect_update_depth_exceeded；0.3.0 里累积 63 条 JS Error 的根因）。
  //   所以全部经局部变量 nextDraft，effect 只写不读 draft。
  $effect(() => {
    const id = editingId;
    const dayChanged = lastDay !== null && lastDay !== day.day;
    lastDay = day.day;
    if (id === null || id === undefined) {
      draft = null;
      return;
    }
    if (dayChanged) {
      // 赋值 editingId 会重跑本 effect，那次走上面的清空分支，不会循环
      editingId = null;
      return;
    }
    const source = untrack(() => day.items).find((it) => it.id === id) ?? null;
    const nextDraft: Draft | null = source
      ? {
          ...source,
          hours: Math.floor(source.minutes / 60),
          mins: source.minutes % 60,
        }
      : null;
    draft = nextDraft;
    if (nextDraft) tick().then(() => nameInput?.focus());
    // 草稿找不到来源（行被删）：结束编辑，editingId 不悬空
    if (!nextDraft) editingId = null;
  });

  function cancelEdit() {
    editingId = null;
  }

  async function saveEdit() {
    const d = draft;
    if (!d || busy) return;
    const name = d.name.trim();
    if (!name) {
      day.error = "名称不能为空";
      return;
    }
    const minutes = joinMinutes(d.hours, d.mins);
    if (minutes <= 0) {
      day.error = `请填写「${name}」的时长`;
      return;
    }
    const next = day.items.map((it) =>
      it.id === d.id ? { id: it.id, name, color: d.color, minutes } : it,
    );
    if (await day.commit(next)) editingId = null;
  }

  function move(index: number, delta: -1 | 1) {
    if (busy) return;
    const target = index + delta;
    if (target < 0 || target >= day.items.length) return;
    const next = [...day.items];
    [next[index], next[target]] = [next[target], next[index]];
    day.commit(next);
  }

  function remove(id: string) {
    if (busy) return;
    if (editingId === id) editingId = null;
    day.commit(day.items.filter((it) => it.id !== id));
  }

  function onEditKeydown(e: KeyboardEvent) {
    if (e.key === "Escape") {
      e.preventDefault();
      cancelEdit();
    }
  }
</script>

<div class="list">
  {#if day.items.length === 0}
    <p class="empty">
      {day.loading ? "加载中…" : "这一天还没有活动，在上面添加第一件事吧。"}
    </p>
  {:else}
    <ul class="rows">
      {#each day.items as it, i (it.id)}
        <li
          class="row"
          class:editing={editingId === it.id}
          onmouseenter={() => (hoveredId = it.id)}
          onmouseleave={() => (hoveredId = null)}
        >
          {#if editingId === it.id && draft}
            {@const d = draft}
            <form
              class="edit"
              onsubmit={(e) => {
                e.preventDefault();
                saveEdit();
              }}
            >
              <div class="line">
                <ColorPicker
                  bind:value={draft.color}
                  palette={day.palette}
                  used={day.items.filter((x) => x.id !== d.id).map((x) => x.color)}
                  label="{d.name} 的颜色"
                />
                <input class="name" bind:this={nameInput} bind:value={draft.name} maxlength="40" disabled={busy} onkeydown={onEditKeydown} aria-label="活动名称" />
                <button class="icon-btn" type="button" title="上移" aria-label="上移" disabled={busy || i === 0} onclick={() => move(i, -1)}>
                  <svg viewBox="0 0 24 24" width="15" height="15" aria-hidden="true"><path d="M12 19V5M5.5 11.5 12 5l6.5 6.5" /></svg>
                </button>
                <button class="icon-btn" type="button" title="下移" aria-label="下移" disabled={busy || i === day.items.length - 1} onclick={() => move(i, 1)}>
                  <svg viewBox="0 0 24 24" width="15" height="15" aria-hidden="true"><path d="M12 5v14M5.5 12.5 12 19l6.5-6.5" /></svg>
                </button>
                <button class="icon-btn danger" type="button" title="删除" aria-label="删除「{d.name}」" disabled={busy} onclick={() => remove(d.id)}>
                  <svg viewBox="0 0 24 24" width="15" height="15" aria-hidden="true"><path d="M4 7h16M9.5 7V4.6h5V7M6.4 7l.8 12.4h9.6L17.6 7M10 10.8v5.4M14 10.8v5.4" /></svg>
                </button>
              </div>
              <div class="line">
                <input type="number" class="num num-input" bind:value={draft.hours} min="0" max="24" step="1" disabled={busy} onkeydown={onEditKeydown} aria-label="小时" />
                <span class="unit">时</span>
                <input type="number" class="num num-input" bind:value={draft.mins} min="0" max="59" step="5" disabled={busy} onkeydown={onEditKeydown} aria-label="分钟" />
                <span class="unit">分</span>
                <button class="btn ghost" type="button" onclick={cancelEdit} disabled={busy}>取消</button>
                <button class="btn primary" type="submit" disabled={busy}>保存</button>
              </div>
            </form>
          {:else}
            <button class="row-btn" type="button" aria-label="查看「{it.name}」详情" title="{it.name} · {formatMinutes(it.minutes)}" onclick={() => (editingId = it.id)}>
              <span class="dot" style:background={it.color}></span>
              <span class="name">{it.name}</span>
              <span class="dur num">{formatMinutes(it.minutes)}</span>
              <span class="pct num">{percentOfDay(it.minutes)}</span>
              <span class="chev" aria-hidden="true">›</span>
            </button>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .list {
    flex: 1 1 auto;
    min-height: 0;
    /* 横向不该有内容；溢出一律藏掉。纵向滚动，细滚动条。 */
    overflow-x: hidden;
    overflow-y: auto;
    scrollbar-width: thin;
  }

  ul.rows {
    margin: 0;
    padding: 0 20px 10px;
    list-style: none;
  }

  .row + .row {
    border-top: 1px solid var(--separator);
  }

  /* 一行就是按钮：点整行进编辑。行内元素用 grid 分列对齐时长与百分比。 */
  .row-btn {
    display: grid;
    grid-template-columns: 24px minmax(0, 1fr) 96px 52px 18px;
    align-items: center;
    gap: 14px;
    width: 100%;
    min-height: 46px;
    padding: 4px 6px;
    border: none;
    border-radius: 8px;
    background: transparent;
    text-align: left;
    transition: background 0.12s ease;
  }

  .row:hover .row-btn,
  .row.editing .row-btn {
    background: var(--row-hover);
  }

  .dot {
    width: 22px;
    height: 22px;
    border-radius: 50%;
    box-shadow: inset 0 0 0 1px rgba(0, 0, 0, 0.08);
  }

  .name {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--text-primary);
    font-size: 14px;
  }

  .dur,
  .pct {
    text-align: right;
  }

  .dur {
    color: var(--text-primary);
    font-size: 14px;
  }

  .pct {
    color: var(--text-secondary);
    font-size: 13px;
  }

  .chev {
    color: var(--text-muted);
    font-size: 17px;
    line-height: 1;
    text-align: center;
  }

  .empty {
    margin: 0;
    padding: 28px 16px;
    text-align: center;
    color: var(--text-muted);
    font-size: 13px;
  }

  .edit {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 8px 6px;
    max-width: 100%;
  }

  .line {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
  }

  .edit .name {
    flex: 1 1 160px;
    min-width: 0;
  }

  .unit {
    flex: none;
    color: var(--text-secondary);
    font-size: 13px;
  }

  .num-input {
    width: 56px;
    text-align: center;
  }

  .btn.ghost {
    margin-left: auto;
  }

  /* 窄窗：明细列收窄，百分比仍右对齐 */
  @media (max-width: 559px) {
    .row-btn {
      grid-template-columns: 20px minmax(0, 1fr) 84px 44px 16px;
      gap: 10px;
    }
  }
</style>
