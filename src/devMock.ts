// 浏览器预览的 Tauri IPC mock（preview.html 专用）。
//
// 把 window.__TAURI_INTERNALS__.invoke 整个接管：api.ts / theme.svelte.ts 里的
// invoke 调用全部经这里分发，组件代码零改动。
//
// ⚠️ 只在浏览器里跑（preview.html），绝不进 Tauri 构建。

import type { DayView, Item, PaletteColor, ResolvedTheme, ThemePreference } from "./types";
import { localDayKey } from "./time";

// ── 演示数据 ──

const PALETTE: PaletteColor[] = [
  { name: "蒂芙尼蓝", color: "#12B5B0" },
  { name: "奶油黄", color: "#F0C75E" },
  { name: "薰衣草紫", color: "#A48FE0" },
  { name: "鼠尾草绿", color: "#8FBF9F" },
  { name: "干枯玫瑰", color: "#E8899C" },
  { name: "雾霾蓝", color: "#6FA8DC" },
  { name: "焦糖", color: "#D19A66" },
  { name: "薄荷绿", color: "#5ED4B5" },
  { name: "莓果粉", color: "#C96BB4" },
  { name: "橄榄绿", color: "#93A85D" },
  { name: "珊瑚橘", color: "#F08A6B" },
  { name: "可可", color: "#8B6B5B" },
];

const DEMO_ITEMS: Item[] = [
  { id: "d1", name: "睡觉", color: "#12B5B0", minutes: 480 },
  { id: "d2", name: "工作", color: "#F0C75E", minutes: 480 },
  { id: "d3", name: "通勤", color: "#A48FE0", minutes: 90 },
  { id: "d4", name: "学习", color: "#8FBF9F", minutes: 120 },
  { id: "d5", name: "娱乐", color: "#E8899C", minutes: 120 },
  { id: "d6", name: "吃饭", color: "#6FA8DC", minutes: 90 },
];

let themePref: ThemePreference = "system";
const days = new Map<string, Item[]>([
  [localDayKey(new Date()), DEMO_ITEMS.map((it) => ({ ...it }))],
]);

// 与 model.rs 一致的规则摘要（够演示用；真相源仍是 Rust）。
function view(day: string): DayView {
  const own = days.get(day);
  if (own) {
    return { day, items: own, copiedFrom: null, persisted: true, palette: PALETTE };
  }
  const keys = [...days.keys()].filter((k) => k < day && days.get(k)!.length > 0).sort();
  const source = keys.length ? keys[keys.length - 1] : null;
  return {
    day,
    items: source ? days.get(source)!.map((it) => ({ ...it })) : [],
    copiedFrom: source,
    persisted: false,
    palette: PALETTE,
  };
}

function normalizeItems(day: string, items: Item[]): DayView {
  const used = new Set<string>();
  const out = items.map((it) => {
    const color = it.color ? it.color.toUpperCase() : "";
    if (color) used.add(color);
    return { ...it, color };
  });
  for (const it of out) {
    if (it.color) continue;
    const free = PALETTE.find((p) => !used.has(p.color.toUpperCase()));
    const c = (free ?? PALETTE[0]).color;
    used.add(c);
    it.color = c;
  }
  days.set(day, out);
  return view(day);
}

const DATE_RE = /^\d{4}-\d{2}-\d{2}$/;

// ── 接管 invoke ──

type Cmd = (args: Record<string, unknown>) => unknown;

const commands: Record<string, Cmd> = {
  get_day: ({ day }) => {
    if (typeof day !== "string" || !DATE_RE.test(day)) throw "日期格式不对";
    return view(day);
  },
  save_day: ({ day, items }) => {
    if (typeof day !== "string" || !DATE_RE.test(day)) throw "日期格式不对";
    return normalizeItems(day, (items as Item[]) ?? []);
  },
  get_theme: () => themePref,
  save_theme: ({ theme }) => {
    themePref =
      theme === "light" || theme === "dark" || theme === "system" ? theme : "system";
  },
  system_theme: () =>
    window.matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light",
  open_data_file: () => {
    alert("预览模式没有数据文件");
  },
};

/**
 * 在 window 上安装 mock。必须在组件模块（main.ts / App.svelte）加载之前调用。
 */
export function installTauriPreviewMock(): void {
  const w = window as unknown as {
    __TAURI_INTERNALS__?: { invoke: (cmd: string, args?: Record<string, unknown>) => unknown };
  };
  if (!w.__TAURI_INTERNALS__) w.__TAURI_INTERNALS__ = { invoke: () => undefined };
  w.__TAURI_INTERNALS__.invoke = (cmd: string, args?: Record<string, unknown>) => {
    const handler = commands[cmd];
    if (!handler) throw `预览模式没有实现命令：${cmd}`;
    return handler(args ?? {});
  };
}
