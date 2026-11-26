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
    /** 悬停高亮的事项，与环共用。 */
    hoveredId?: string | null;
    /** 正在行内编辑的事项（点行、点环上的弧都会设置）。 */
    editingId?: string | null;
  } = $props();

  // 编辑中的副本：改的是它，点保存才写回 store。小时 / 分钟拆成两个输入框的值。
  type Draft = Item & { hours: string | number; mins: string | number };
  let draft = $state<Draft | null>(null);
  let nameInput = $state<HTMLInputElement | null>(null);

  const busy = $derived(day.saving || day.loading);

  // editingId 变化（点行、点环上的弧）时建立 / 清除草稿，并把输入框聚焦。
  // 只跟 editingId 走：期间列表变了也不要冲掉正在改的内容。
  $effect(() => {
    const id = editingId;
    if (id === null) {
      draft = null;
      return;
    }
    const source = untrack(() => day.items).find((it) => it.id === id) ?? null;
    draft = source
      ? {
          ...source,
          hours: Math.floor(source.minutes / 60),
          mins: source.minutes % 60,
        }
      : null;
    if (draft) tick().then(() => nameInput?.focus());
  });

  // 切换日期时结束编辑
  $effect(() => {
    void day.day;
    editingId = null;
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

<div class="list glass">
  {#if day.items.length === 0}
    <p class="empty">
      {day.loading ? "加载中…" : "这一天还没有事项，在上面添加第一件事吧。"}
    </p>
  {:else}
    <ul>
      {#each day.items as it, i (it.id)}
        <li
          class="row"
          class:editing={editingId === it.id}
          class:hovered={hoveredId === it.id}
          onmouseenter={() => (hoveredId = it.id)}
          onmouseleave={() => (hoveredId = null)}
          onfocusin={() => (hoveredId = it.id)}
          onfocusout={() => (hoveredId = null)}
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
                <input class="name" bind:this={nameInput} bind:value={draft.name} maxlength="40" disabled={busy} onkeydown={onEditKeydown} />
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
                <input type="number" class="num" bind:value={draft.hours} min="0" max="24" step="1" disabled={busy} onkeydown={onEditKeydown} />
                <span class="unit">小时</span>
                <input type="number" class="num" bind:value={draft.mins} min="0" max="59" step="5" disabled={busy} onkeydown={onEditKeydown} />
                <span class="unit">分</span>
                <button class="btn ghost" type="button" onclick={cancelEdit} disabled={busy}>取消</button>
                <button class="btn primary" type="submit" disabled={busy}>保存</button>
              </div>
            </form>
          {:else}
            <button class="row-btn" type="button" aria-label="编辑「{it.name}」" onclick={() => (editingId = it.id)}>
              <span class="dot" style:background={it.color}></span>
              <span class="name">{it.name}</span>
              <span class="dur">{formatMinutes(it.minutes)}</span>
              <span class="pct">{percentOfDay(it.minutes)}</span>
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
    overflow: auto;
    padding: 6px;
    border-radius: 18px;
    scrollbar-width: thin;
    scrollbar-color: rgba(120, 135, 160, 0.35) transparent;
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .row {
    border-radius: 14px;
    transition: background 0.12s ease;
  }

  .row:hover,
  .row.hovered,
  .row.editing {
    background: var(--row-hover);
  }

  /* 一行就是按钮：点整行进入编辑 */
  .row-btn {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    min-height: 48px;
    padding: 6px 10px;
    border: none;
    border-radius: 14px;
    background: transparent;
    text-align: left;
  }

  .dot {
    flex: none;
    width: 14px;
    height: 14px;
    border-radius: 50%;
    box-shadow:
      inset 0 1px 1px rgba(255, 255, 255, 0.5),
      0 0 0 1px rgba(0, 0, 0, 0.06);
  }

  .name {
    flex: 1 1 auto;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--text-primary);
  }

  .dur,
  .pct {
    flex: none;
    text-align: right;
    font-variant-numeric: tabular-nums;
  }

  .dur {
    min-width: 84px;
    color: var(--text-secondary);
  }

  .pct {
    min-width: 36px;
    color: var(--text-muted);
    font-size: 13px;
  }

  .chev {
    flex: none;
    color: var(--text-muted);
    font-size: 18px;
    line-height: 1;
  }

  .edit {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 6px 8px;
  }

  .line {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .edit .name {
    flex: 1 1 auto;
    min-width: 0;
  }

  .unit {
    flex: none;
    color: var(--text-secondary);
    font-size: 13px;
  }

  .num {
    width: 54px;
    text-align: center;
  }

  .btn.ghost {
    margin-left: auto;
  }

  .empty {
    margin: 0;
    padding: 28px 16px;
    text-align: center;
    color: var(--text-muted);
  }
</style>
