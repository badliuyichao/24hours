<script lang="ts">
  import ColorPicker from "./ColorPicker.svelte";
  import { day } from "../stores/day.svelte";
  import { DAY_MINUTES, formatMinutes, joinMinutes } from "../time";
  import { newId } from "../id";

  let nameInput = $state<HTMLInputElement | null>(null);
  let name = $state("");
  // 数字输入框：空着时是 ""，填了是数字
  let hours = $state<string | number>("");
  let minutes = $state<string | number>("");
  // 空串 = 自动配色：后端取这一天还没用过的颜色。
  // 手动选的颜色只对正在添加的这一件事生效，添加完回到自动，下一件事不会跟着撞色。
  let color = $state("");

  const busy = $derived(day.saving || day.loading);
  const total = $derived(day.items.reduce((sum, it) => sum + it.minutes, 0));

  async function submit(e: SubmitEvent) {
    e.preventDefault();
    if (busy) return;
    const trimmed = name.trim();
    if (!trimmed) {
      day.error = "请填写事项名称";
      nameInput?.focus();
      return;
    }
    const minutesTotal = joinMinutes(hours, minutes);
    if (minutesTotal <= 0) {
      day.error = `请填写「${trimmed}」的时长`;
      return;
    }
    const ok = await day.commit([
      ...day.items,
      { id: newId(), name: trimmed, color, minutes: minutesTotal },
    ]);
    if (ok) {
      name = "";
      hours = "";
      minutes = "";
      color = "";
      nameInput?.focus();
    }
  }
</script>

<form class="add glass" onsubmit={submit}>
  <div class="line">
    <ColorPicker
      bind:value={color}
      palette={day.palette}
      used={day.items.map((it) => it.color)}
      allowAuto
      label="新事项的颜色"
    />
    <input
      class="name"
      bind:this={nameInput}
      bind:value={name}
      placeholder="添加一件事，比如：睡觉"
      maxlength="40"
      disabled={busy}
    />
    <button class="btn primary" type="submit" disabled={busy}>添加</button>
  </div>
  <div class="line">
    <span class="lbl">时长</span>
    <input type="number" class="num" bind:value={hours} min="0" max="24" step="1" placeholder="8" disabled={busy} />
    <span class="unit">小时</span>
    <input type="number" class="num" bind:value={minutes} min="0" max="59" step="5" placeholder="0" disabled={busy} />
    <span class="unit">分</span>
    <span class="left">还能分 {formatMinutes(DAY_MINUTES - total)}</span>
  </div>
</form>

<style>
  .add {
    flex: none;
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px;
    border-radius: 18px;
  }

  .line {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .name {
    flex: 1 1 auto;
    min-width: 0;
  }

  .lbl,
  .unit,
  .left {
    flex: none;
    color: var(--text-secondary);
    font-size: 13px;
    white-space: nowrap;
  }

  .left {
    flex: 1 1 auto;
    min-width: 0;
    margin-left: auto;
    color: var(--text-muted);
    font-size: 12px;
    text-align: right;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .num {
    width: 56px;
    text-align: center;
  }
</style>
