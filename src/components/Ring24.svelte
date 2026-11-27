<script lang="ts">
  import type { Item } from "../types";
  import { DAY_MINUTES, percentOfDay } from "../time";

  // 平面环形图（0.5.x，对照原型校准）：
  //   - 纯色弧段按真实分钟数占整圈（1440 = 360°），活动顺序与列表一致
  //   - 厚环：线宽约为外径的 1/5（原型实测比例 63/310 ≈ 0.20）
  //   - 弧段之间留 2° 细缝（并按弧长下限保护，很短的弧不被切没）
  //   - 未分配时间是低对比度中性色底槽
  //   - 圆心是整数分配比例（81% 这样的显示值；非零不足 1% 显示 1%）
  //
  // 交互保留：悬停或点弧段与列表行互相联动（hoveredId / onSelect）。

  let {
    items,
    hoveredId = $bindable(null),
    onSelect,
  }: {
    items: Item[];
    /** 悬停高亮的活动，与下方列表共用。 */
    hoveredId?: string | null;
    /** 点了某段弧（让列表进入该行的编辑状态）。 */
    onSelect: (id: string) => void;
  } = $props();

  // viewBox 单位即 px（ring-box 208）。
  const SIZE = 208;
  const CX = SIZE / 2;
  const CY = SIZE / 2;
  /** 弧段中心线半径。外缘 = R + STROKE/2 = 97，内孔半径 = 59。 */
  const R = 78;
  const STROKE = 38;
  const HOVER_STROKE = 43;
  const TAU = Math.PI * 2;
  /** 弧段之间的视觉缝隙（度）。极短弧段时收缩到不超过弧长的 1/3，避免切没。 */
  const GAP_DEG = 2;

  const f = (n: number) => n.toFixed(2);

  // 角度约定：0 在 12 点方向，顺时针。
  const pt = (a: number): [number, number] => [
    CX + R * Math.sin(a),
    CY - R * Math.cos(a),
  ];

  /** a1 → a2 的圆弧路径（顺时针）。 */
  function arcPath(a1: number, a2: number): string {
    const [x1, y1] = pt(a1);
    const [x2, y2] = pt(a2);
    const large = a2 - a1 > Math.PI ? 1 : 0;
    return `M ${f(x1)} ${f(y1)} A ${R} ${R} 0 ${large} 1 ${f(x2)} ${f(y2)}`;
  }

  let total = $derived(items.reduce((sum, it) => sum + it.minutes, 0));

  let segments = $derived.by(() => {
    let before = 0;
    return items.map((it) => {
      const start = (before / DAY_MINUTES) * 360;
      const sweepDeg = (it.minutes / DAY_MINUTES) * 360;
      before += it.minutes;
      const gap = Math.min(GAP_DEG, sweepDeg / 3 || 0);
      const a1 = ((start + gap / 2) * Math.PI) / 180;
      const a2 = ((start + sweepDeg - gap / 2) * Math.PI) / 180;
      const [x1, y1] = pt(a1);
      const [x2, y2] = pt(a2);
      const large = a2 - a1 > Math.PI ? 1 : 0;
      const d =
        a2 - a1 < 0.0001
          ? ""
          : `M ${f(x1)} ${f(y1)} A ${R} ${R} 0 ${large} 1 ${f(x2)} ${f(y2)}`;
      return { id: it.id, name: it.name, color: it.color, d, minutes: it.minutes };
    });
  });

  // 圆心显示的整数百分比（非零不足 1% 显示 1%，比 0% 诚实）
  const centerPct = $derived(
    total === 0 ? 0 : Math.max(1, Math.round((total / DAY_MINUTES) * 100)),
  );

  const dimmed = (id: string) => hoveredId !== null && hoveredId !== id;
</script>

<div class="ring">
  <svg viewBox="0 0 {SIZE} {SIZE}" role="img" aria-label={`已分配 ${percentOfDay(total)}`}>
    <!-- 底槽：未分配时间，低对比度中性色 -->
    <circle cx={CX} cy={CY} r={R} fill="none" class="track" stroke-width={STROKE} />
    <!-- 活动弧段：按真实分钟数，顺序与颜色和列表一致 -->
    {#each segments as seg (seg.id)}
      {#if seg.d}
        <path
          class="seg"
          class:dim={dimmed(seg.id)}
          d={seg.d}
          stroke={seg.color}
          stroke-width={hoveredId === seg.id ? HOVER_STROKE : STROKE}
          fill="none"
          tabindex="0"
          role="button"
          aria-label={`编辑「${seg.name}」（${percentOfDay(seg.minutes)}）`}
          onclick={() => onSelect(seg.id)}
          onkeydown={(e) => {
            if (e.key === "Enter" || e.key === " ") {
              e.preventDefault();
              onSelect(seg.id);
            }
          }}
          onmouseenter={() => (hoveredId = seg.id)}
          onmouseleave={() => (hoveredId = null)}
          onfocus={() => (hoveredId = seg.id)}
          onblur={() => (hoveredId = null)}
        />
      {/if}
    {/each}
  </svg>

  <!-- 圆心：整数分配比例 -->
  <div class="center" aria-hidden="true">
    <strong class="pct num">{centerPct}%</strong>
  </div>
</div>

<style>
  .ring {
    position: relative;
    width: 100%;
    height: 100%;
  }

  svg {
    display: block;
    width: 100%;
    height: 100%;
  }

  .track {
    stroke: var(--chart-track);
  }

  .seg {
    cursor: pointer;
    outline: none;
    transition:
      opacity 0.12s ease,
      stroke-width 0.12s ease;
  }

  .seg:hover,
  .seg:focus-visible {
    stroke-width: 43px;
  }

  .seg.dim {
    opacity: 0.35;
  }

  /* 圆心的整数百分比：环图的关键指标 */
  .center {
    position: absolute;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    pointer-events: none;
  }

  .pct {
    color: var(--text-primary);
    font-size: 36px;
    font-weight: 700;
    letter-spacing: -0.02em;
  }
</style>
