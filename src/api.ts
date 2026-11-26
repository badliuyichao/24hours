// 封装 Tauri IPC，给组件一个干净的接口。

import { invoke } from "@tauri-apps/api/core";
import type { DayView, Item, ResolvedTheme, ThemePreference } from "./types";

// ── 事项 ──

// 取某一天的事项。这一天没有数据时，后端会带出之前最近一天的内容（不落盘）。
export function getDay(day: string): Promise<DayView> {
  return invoke<DayView>("get_day", { day });
}

// 整天列表整体保存；后端校验（合计不超过 24 小时等）通过才落盘，返回权威结果。
export function saveDay(day: string, items: Item[]): Promise<DayView> {
  return invoke<DayView>("save_day", { day, items });
}

// 用系统默认程序打开 data.json。
export function openDataFile(): Promise<void> {
  return invoke("open_data_file");
}

// ── 外观 ──

export function getTheme(): Promise<ThemePreference> {
  return invoke<ThemePreference>("get_theme");
}

export function saveTheme(theme: ThemePreference): Promise<void> {
  return invoke("save_theme", { theme });
}

// 窗口当前的深浅色（窗口没有手动指定主题时，就是系统的外观）。
export function systemTheme(): Promise<ResolvedTheme> {
  return invoke<ResolvedTheme>("system_theme");
}
