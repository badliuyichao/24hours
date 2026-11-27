<script lang="ts">
  let {
    value = $bindable(""),
    palette,
    used = [],
    label = "颜色",
    allowAuto = false,
  }: {
    /** 选中的颜色；空串表示自动（仅 allowAuto 时有意义）。 */
    value?: string;
    /** 可选的颜色，来自后端下发的调色板。 */
    palette: { name: string; color: string }[];
    /** 已被其他事项占用的颜色。只要调色板里还有没用过的，这些就不可选。 */
    used?: string[];
    label?: string;
    /** 是否提供「自动」选项。添加行用；编辑已有事项时不提供，避免保存时颜色被换掉。 */
    allowAuto?: boolean;
  } = $props();

  let root = $state<HTMLDivElement | null>(null);
  let open = $state(false);

  const lower = (s: string) => s.toLowerCase();
  const usedSet = $derived(new Set(used.map(lower)));
  // 调色板用完（事项超过 12 个）之前，不允许选已被占用的颜色 → 同一天里颜色不重复
  const hasFree = $derived(palette.some((p) => !usedSet.has(lower(p.color))));
  const taken = (c: string) => hasFree && usedSet.has(lower(c));
  const isAuto = $derived(allowAuto && !value);

  // 点面板外面收起
  function onWindowClick(e: MouseEvent) {
    if (root && !root.contains(e.target as Node)) open = false;
  }
</script>

<svelte:window onclick={onWindowClick} />

<div class="picker" bind:this={root}>
  <button
    type="button"
    class="swatch current"
    class:auto={isAuto}
    style:background={isAuto ? undefined : value}
    title={isAuto ? "自动配色（点开可手动指定）" : `${label}：${value}`}
    aria-label={isAuto ? "自动配色" : `${label}：${value}`}
    aria-expanded={open}
    onclick={() => (open = !open)}
  ></button>
  {#if open}
    <div class="panel" role="group" aria-label="选择{label}">
      {#if allowAuto}
        <button
          type="button"
          class="swatch auto"
          class:active={isAuto}
          title="自动：取这一天还没用过的颜色"
          aria-label="自动配色"
          aria-pressed={isAuto}
          onclick={() => {
            value = "";
            open = false;
          }}
        ></button>
      {/if}
      {#each palette as p (p.color)}
        <button
          type="button"
          class="swatch"
          class:active={!isAuto && lower(p.color) === lower(value)}
          disabled={taken(p.color)}
          style:background={p.color}
          title={taken(p.color) ? `${p.name}（已被其他事项占用）` : `${p.name} ${p.color}`}
          aria-label={p.name}
          onclick={() => {
            value = p.color;
            open = false;
          }}
        ></button>
      {/each}
    </div>
  {/if}
</div>

<style>
  .picker {
    position: relative;
    flex: none;
    display: inline-flex;
  }

  .swatch {
    width: 28px;
    height: 28px;
    padding: 0;
    border: 2px solid var(--card);
    border-radius: 50%;
    box-shadow:
      0 0 0 1px var(--border-strong),
      inset 0 0 0 1px rgba(0, 0, 0, 0.06);
    transition: transform 0.12s ease;
  }

  .swatch:hover:not(:disabled) {
    transform: scale(1.12);
  }

  .swatch:disabled {
    opacity: 0.25;
    cursor: not-allowed;
    box-shadow: none;
  }

  .current {
    cursor: pointer;
  }

  /* 「自动」：彩虹环 */
  .auto {
    background: conic-gradient(
      #12b5b0,
      #f0c75e,
      #e8899c,
      #a48fe0,
      #6fa8dc,
      #8fbf9f,
      #12b5b0
    );
    cursor: pointer;
  }

  .active {
    box-shadow:
      0 0 0 2px var(--card),
      0 0 0 4px var(--accent);
  }

  /* 浮层：实色卡片 + 细边框（平面设计，不用玻璃）。 */
  .panel {
    position: absolute;
    z-index: 20;
    top: calc(100% + 8px);
    left: 0;
    display: grid;
    grid-template-columns: repeat(6, 30px);
    gap: 6px;
    padding: 10px;
    border-radius: 12px;
    background: var(--card);
    border: 1px solid var(--border);
    box-shadow: 0 4px 16px rgba(20, 32, 25, 0.12);
  }

  .panel .swatch {
    width: 30px;
    height: 30px;
  }
</style>
