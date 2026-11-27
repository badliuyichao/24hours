<script lang="ts">
  import ColorPicker from "./ColorPicker.svelte";
  import { day } from "../stores/day.svelte";
  import { joinMinutes } from "../time";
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

  async function submit(e: SubmitEvent) {
    e.preventDefault();
    if (busy) return;
    const trimmed = name.trim();
    if (!trimmed) {
      day.error = "请填写活动名称";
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

<form class="add card" onsubmit={submit}>
  <h2 class="card-title">添加活动</h2>
  <div class="body">
    <div class="line">
      <ColorPicker
        bind:value={color}
        palette={day.palette}
        used={day.items.map((it) => it.color)}
        allowAuto
        label="新活动的颜色"
      />
      <input
        class="name"
        bind:this={nameInput}
        bind:value={name}
        placeholder="活动名称"
        maxlength="40"
        disabled={busy}
      />
    </div>
    <div class="line">
      <input type="number" class="num num-input" bind:value={hours} min="0" max="24" step="1" placeholder="0" aria-label="小时" disabled={busy} />
      <span class="unit">小时</span>
      <input type="number" class="num num-input" bind:value={minutes} min="0" max="59" step="1" placeholder="0" aria-label="分钟" disabled={busy} />
      <span class="unit">分</span>
      <span class="flex-spacer"></span>
      <button class="btn primary add-btn" type="submit" disabled={busy}>＋ 添加</button>
    </div>
  </div>
</form>

<style>
  .body {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 2px 20px 18px;
  }

  .line {
    display: flex;
    align-items: center;
    gap: 10px;
    flex-wrap: wrap;
  }

  .name {
    flex: 1 1 200px;
    min-width: 0;
  }

  .unit {
    flex: none;
    color: var(--text-secondary);
    font-size: 14px;
    white-space: nowrap;
  }

  .num-input {
    width: 96px;
    text-align: center;
  }

  .flex-spacer {
    flex: 1 1 auto;
  }

  .add-btn {
    flex: none;
    min-width: 104px;
    font-size: 15px;
  }
</style>
