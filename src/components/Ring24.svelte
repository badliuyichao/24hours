<script lang="ts">
  import type { Item } from "../types";
  import { DAY_MINUTES, formatMinutes, formatShort } from "../time";
  import { tint } from "../color";
  import { theme } from "../stores/theme.svelte";

  let {
    items,
    hoveredId = $bindable(null),
    onSelect,
  }: {
    items: Item[];
    /** 悬停高亮的事项，与下方列表共用。 */
    hoveredId?: string | null;
    /** 点了某段弧（让列表进入该行的编辑状态）。 */
    onSelect: (id: string) => void;
  } = $props();

  // 几何：viewBox 的单位就是显示用的 px。
  // 环是一个略扁的椭圆（竖向压到 86%），下半圈再露出一截向下的侧壁，
  // 看起来就是一个有厚度的立体环。
  const W = 330;
  const H = 300;
  const CX = 165;
  const CY = 146;
  const RX_OUT = 120;
  const RX_IN = 88;
  const SQUASH = 0.86;
  const RY_OUT = RX_OUT * SQUASH;
  const RY_IN = RX_IN * SQUASH;
  /** 侧壁在画面上露出的高度。 */
  const DEPTH = 14;
  // 相邻两段之间留的缝（按环的中线上的弧长算）
  const GAP = 2.5 / ((RX_OUT + RX_IN) / 2);
  /** 外侧标注离外沿的距离：斜方向上文字是斜着顶到环的，要多让开一些。 */
  const labelPad = (a: number) => 18 + 20 * Math.abs(Math.sin(2 * a));
  // 弧够长才在外侧标名称（2 小时 = 30°），太窄的看下方列表
  const LABEL_MIN_MINUTES = 120;
  const LABEL_MAX_CHARS = 5;
  const TAU = Math.PI * 2;

  const dark = $derived(theme.resolved === "dark");
  // 未分配的部分是中性灰，和彩色的弧拉开
  const trackBase = $derived(dark ? "#4C5462" : "#ADB5C0");

  type Stop = [offset: number, color: string];

  // 灰色底槽的截面：两条边暗、中间略亮，是一根没有颜色的管子
  const trackStops = $derived.by(() => {
    const inner = (RX_IN + 3) / (RX_OUT - 3);
    return [
      [inner, tint(trackBase, -0.26)],
      [inner + 0.06, tint(trackBase, -0.04)],
      [0.87, tint(trackBase, 0.1)],
      [0.95, tint(trackBase, -0.04)],
      [1, tint(trackBase, -0.22)],
    ] as Stop[];
  });

  const f = (n: number) => n.toFixed(2);
  const pt = (a: number, rx: number, ry: number): [number, number] => [
    CX + rx * Math.sin(a),
    CY - ry * Math.cos(a),
  ];
  const ry = (rx: number) => rx * SQUASH;

  /** 环上 a1 → a2 这一段的上表面（角度从 12 点方向顺时针算）。 */
  function facePath(a1: number, a2: number): string {
    const [x1o, y1o] = pt(a1, RX_OUT, RY_OUT);
    const [x2o, y2o] = pt(a2, RX_OUT, RY_OUT);
    const [x1i, y1i] = pt(a1, RX_IN, RY_IN);
    const [x2i, y2i] = pt(a2, RX_IN, RY_IN);
    const large = a2 - a1 > Math.PI ? 1 : 0;
    return `M ${f(x1o)} ${f(y1o)} A ${RX_OUT} ${f(RY_OUT)} 0 ${large} 1 ${f(x2o)} ${f(y2o)} L ${f(x2i)} ${f(y2i)} A ${RX_IN} ${f(RY_IN)} 0 ${large} 0 ${f(x1i)} ${f(y1i)} Z`;
  }

  /** 整圈的环形路径：外圈和内圈同向，要配合 evenodd 才是环而不是圆盘。 */
  function fullRing(rxOut: number, rxIn: number): string {
    const ryOut = ry(rxOut);
    const ryIn = ry(rxIn);
    return (
      `M ${f(CX - rxOut)} ${f(CY)} a ${rxOut} ${f(ryOut)} 0 1 0 ${2 * rxOut} 0 a ${rxOut} ${f(ryOut)} 0 1 0 ${-2 * rxOut} 0 ` +
      `M ${f(CX - rxIn)} ${f(CY)} a ${rxIn} ${f(ryIn)} 0 1 0 ${2 * rxIn} 0 a ${rxIn} ${f(ryIn)} 0 1 0 ${-2 * rxIn} 0 Z`
    );
  }

  /** 一条弧和它向下平移 DEPTH 之后围成的带子——这就是侧壁。 */
  function wallPath(a1: number, a2: number, rx: number): string {
    const r = ry(rx);
    const [x1, y1] = pt(a1, rx, r);
    const [x2, y2] = pt(a2, rx, r);
    const large = a2 - a1 > Math.PI ? 1 : 0;
    return `M ${f(x1)} ${f(y1)} A ${rx} ${f(r)} 0 ${large} 1 ${f(x2)} ${f(y2)} L ${f(x2)} ${f(y2 + DEPTH)} A ${rx} ${f(r)} 0 ${large} 0 ${f(x1)} ${f(y1 + DEPTH)} Z`;
  }

  // 底槽比色块窄一圈，色块像架在槽上
  const track = fullRing(RX_OUT - 3, RX_IN + 3);
  // 让径向渐变跟着椭圆压扁
  const squash = `translate(0 ${f(CY * (1 - SQUASH))}) scale(1 ${SQUASH})`;

  let segments = $derived.by(() => {
    let before = 0;
    const innerFrac = RX_IN / RX_OUT;
    return items.map((it) => {
      const start = (before / DAY_MINUTES) * TAU;
      const sweep = (it.minutes / DAY_MINUTES) * TAU;
      const halfGap = Math.min(GAP / 2, sweep / 3);
      const a1 = start + halfGap;
      const a2 = start + sweep - halfGap;
      // 外侧壁只在下半圈朝向观者；内侧壁只在上半圈、透过中间的孔才看得见
      const w1 = Math.max(a1, Math.PI / 2);
      const w2 = Math.min(a2, (3 * Math.PI) / 2);
      const i1 = Math.max(a1, -Math.PI / 2);
      const i2 = Math.min(a2, Math.PI / 2);
      const mid = start + sweep / 2;
      const c = Math.cos(mid);
      const s = Math.sin(mid);
      const seg = {
        id: it.id,
        face: facePath(a1, a2),
        wall: w1 < w2 ? wallPath(w1, w2, RX_OUT) : "",
        innerWall: i1 < i2 ? wallPath(i1, i2, RX_IN) : "",
        // 上表面的截面：两条边暗，靠外约 1/3 处最亮，像一根鼓起来的管子
        faceStops: [
          [innerFrac, tint(it.color, -0.4)],
          [innerFrac + 0.05, tint(it.color, 0.02)],
          [0.87, tint(it.color, 0.26)],
          [0.95, tint(it.color, -0.02)],
          [1, tint(it.color, -0.34)],
        ] as Stop[],
        wallTop: tint(it.color, -0.38),
        wallBottom: tint(it.color, -0.6),
        innerWallColor: tint(it.color, -0.46),
        label:
          it.minutes >= LABEL_MIN_MINUTES
            ? {
                x: CX + (RX_OUT + labelPad(mid)) * s,
                // 下半圈的标注要让开露出来的侧壁
                y: CY - (RY_OUT + labelPad(mid)) * c + DEPTH * Math.max(0, -c),
                name:
                  it.name.length > LABEL_MAX_CHARS
                    ? `${it.name.slice(0, LABEL_MAX_CHARS)}…`
                    : it.name,
                time: formatShort(it.minutes),
              }
            : null,
      };
      before += it.minutes;
      return seg;
    });
  });

  const dimmed = (id: string) => hoveredId !== null && hoveredId !== id;

  let total = $derived(items.reduce((sum, it) => sum + it.minutes, 0));
  let left = $derived(DAY_MINUTES - total);
</script>

<div class="ring">
  <svg viewBox="0 0 {W} {H}" role="img" aria-label="24 小时的分配情况">
    <defs>
      <filter
        id="ring-blur"
        x="-30%"
        y="-30%"
        width="160%"
        height="160%"
        color-interpolation-filters="sRGB"
      >
        <feGaussianBlur stdDeviation="12" />
      </filter>

      <!-- 底槽（灰） -->
      <radialGradient
        id="ring-track"
        gradientUnits="userSpaceOnUse"
        cx={CX}
        cy={CY}
        r={RX_OUT - 3}
        gradientTransform={squash}
      >
        {#each trackStops as [offset, color] (offset)}
          <stop {offset} stop-color={color} />
        {/each}
      </radialGradient>
      <linearGradient
        id="ring-track-light"
        gradientUnits="userSpaceOnUse"
        x1="0"
        y1={CY - RY_OUT}
        x2="0"
        y2={CY + RY_OUT}
      >
        <stop offset="0" stop-color="#fff" stop-opacity={dark ? 0.14 : 0.28} />
        <stop offset="0.55" stop-color="#000" stop-opacity="0" />
        <stop offset="1" stop-color="#000" stop-opacity={dark ? 0.32 : 0.1} />
      </linearGradient>

      <!-- 色块上表面的光照：上方受光，下方背光；描边同理 -->
      <linearGradient
        id="ring-light"
        gradientUnits="userSpaceOnUse"
        x1="0"
        y1={CY - RY_OUT}
        x2="0"
        y2={CY + RY_OUT}
      >
        <stop offset="0" stop-color="#fff" stop-opacity={dark ? 0.34 : 0.5} />
        <stop offset="0.42" stop-color="#fff" stop-opacity={dark ? 0.08 : 0.12} />
        <stop offset="0.62" stop-color="#000" stop-opacity="0" />
        <stop offset="1" stop-color="#000" stop-opacity={dark ? 0.26 : 0.2} />
      </linearGradient>
      <linearGradient
        id="ring-edge"
        gradientUnits="userSpaceOnUse"
        x1="0"
        y1={CY - RY_OUT}
        x2="0"
        y2={CY + RY_OUT}
      >
        <stop offset="0" stop-color="#fff" stop-opacity={dark ? 0.5 : 0.85} />
        <stop offset="0.5" stop-color="#fff" stop-opacity="0.12" />
        <stop offset="1" stop-color="#000" stop-opacity="0.3" />
      </linearGradient>

      {#each segments as seg (seg.id)}
        <radialGradient
          id="ring-face-{seg.id}"
          gradientUnits="userSpaceOnUse"
          cx={CX}
          cy={CY}
          r={RX_OUT}
          gradientTransform={squash}
        >
          {#each seg.faceStops as [offset, color] (offset)}
            <stop {offset} stop-color={color} />
          {/each}
        </radialGradient>
        <linearGradient
          id="ring-wall-{seg.id}"
          gradientUnits="userSpaceOnUse"
          x1="0"
          y1={CY}
          x2="0"
          y2={CY + RY_OUT + DEPTH}
        >
          <stop offset="0" stop-color={seg.wallTop} />
          <stop offset="1" stop-color={seg.wallBottom} />
        </linearGradient>
      {/each}
    </defs>

    <!-- 投影 -->
    <path
      d={track}
      transform="translate(0 10)"
      fill={dark ? "rgba(0,0,0,.5)" : "rgba(40,60,90,.2)"}
      fill-rule="evenodd"
      filter="url(#ring-blur)"
    />

    <!-- 底槽：没分配的时间 -->
    <path d={track} fill="url(#ring-track)" fill-rule="evenodd" />
    <path d={track} fill="url(#ring-track-light)" fill-rule="evenodd" />

    <!-- 侧壁：先画，上表面压在上面 -->
    {#each segments as seg (seg.id)}
      {#if seg.innerWall}
        <path d={seg.innerWall} fill={seg.innerWallColor} pointer-events="none" />
      {/if}
      {#if seg.wall}
        <path d={seg.wall} fill={`url(#ring-wall-${seg.id})`} pointer-events="none" />
      {/if}
    {/each}

    <!-- 上表面：从 12 点方向顺时针，按列表顺序排 -->
    {#each segments as seg (seg.id)}
      <path
        class="seg"
        class:dim={dimmed(seg.id)}
        d={seg.face}
        fill={`url(#ring-face-${seg.id})`}
        tabindex="0"
        role="button"
        aria-label="编辑这段弧对应的事项"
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
      <path
        class="seg-light"
        class:dim={dimmed(seg.id)}
        d={seg.face}
        fill="url(#ring-light)"
        stroke="url(#ring-edge)"
        stroke-width="1.25"
        stroke-linejoin="round"
        pointer-events="none"
      />
    {/each}

    <!-- 外侧标注 -->
    {#each segments as seg (seg.id)}
      {#if seg.label}
        <text class="label-name" x={seg.label.x} y={seg.label.y - 8} text-anchor="middle" dominant-baseline="central">
          {seg.label.name}
        </text>
        <text class="label-time" x={seg.label.x} y={seg.label.y + 10} text-anchor="middle" dominant-baseline="central">
          {seg.label.time}
        </text>
      {/if}
    {/each}
  </svg>

  <!-- 圆心：一小片玻璃镜片 -->
  <div class="center glass">
    <span class="caption">{total === 0 ? "24 小时" : "已分配"}</span>
    <strong class="total">{total === 0 ? "还没分配" : formatMinutes(total)}</strong>
    <span class="left">
      {total === 0
        ? "在下方添加事项"
        : left === 0
          ? "已分满 24 小时"
          : `剩余 ${formatMinutes(left)}`}
    </span>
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
    overflow: visible;
  }

  .seg {
    cursor: pointer;
    outline: none;
    transition:
      opacity 0.12s ease,
      filter 0.12s ease;
  }

  .seg:hover,
  .seg:focus-visible {
    filter: brightness(1.12) drop-shadow(0 0 5px rgba(255, 255, 255, 0.4));
  }

  .seg.dim,
  .seg-light.dim {
    opacity: 0.45;
  }

  .seg-light {
    transition: opacity 0.12s ease;
  }

  text {
    font-family: inherit;
    pointer-events: none;
    user-select: none;
    /* 描一圈半透明的底色，压在彩色背景上也读得清 */
    paint-order: stroke;
    stroke: var(--label-halo);
    stroke-width: 3px;
    stroke-linejoin: round;
  }

  .label-name {
    fill: var(--text-primary);
    font-size: 13px;
    font-weight: 600;
  }

  .label-time {
    fill: var(--text-secondary);
    font-size: 11px;
  }

  /* 跟着环一起压扁的椭圆镜片，摆在中间的孔里（位置和环心一致）。
     比孔小一圈：上方留出内壁，下方留出孔里透出的背景。 */
  .center {
    position: absolute;
    left: 165px;
    top: 146px;
    width: 150px;
    height: 120px;
    margin: -60px 0 0 -75px;
    border-radius: 50%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 1px;
    pointer-events: none;
    text-align: center;
  }

  .caption {
    color: var(--text-muted);
    font-size: 12px;
  }

  .total {
    color: var(--text-primary);
    font-size: 22px;
    font-weight: 700;
    line-height: 1.2;
    font-variant-numeric: tabular-nums;
  }

  .left {
    color: var(--text-secondary);
    font-size: 12px;
    font-variant-numeric: tabular-nums;
  }
</style>
