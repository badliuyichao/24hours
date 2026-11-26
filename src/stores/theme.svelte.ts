// 外观偏好：跟随系统 / 浅色 / 深色。
//
// 偏好本身存在后端（data.json 的 theme 字段）。这里负责：
//   - 把结果贴到 <html data-theme>，所有样式都靠这个属性切换
//   - 同步窗口主题，让原生标题栏跟着内容变
//   - 「跟随系统」时，系统切换深浅色要立刻跟上
//
// Svelte 5 rune：用 $state 暴露响应式数据，组件 import 后直接用。

import { getCurrentWindow } from "@tauri-apps/api/window";
import { getTheme, saveTheme, systemTheme } from "../api";
import type { ResolvedTheme, ThemePreference } from "../types";

// index.html 的启动脚本也读这个缓存：后端返回之前先按它显示，避免闪一下
const CACHE_KEY = "24hours.theme";

function cachedTheme(): ResolvedTheme {
  try {
    const t = localStorage.getItem(CACHE_KEY);
    if (t === "light" || t === "dark") return t;
  } catch {
    // 读不到本地存储就按系统走
  }
  return systemLooksDark() ? "dark" : "light";
}

function systemLooksDark(): boolean {
  return window.matchMedia("(prefers-color-scheme: dark)").matches;
}

function asPreference(value: unknown): ThemePreference {
  return value === "light" || value === "dark" || value === "system" ? value : "system";
}

class ThemeStore {
  preference = $state<ThemePreference>("system");
  resolved = $state<ResolvedTheme>(cachedTheme());

  private inited = false;
  // 只认最后一次 apply 的结果（快速连点、系统切换和初始化撞在一起时）
  private token = 0;

  /** 启动时调一次：读后端的偏好并应用。重复调用会被忽略。 */
  async init() {
    if (this.inited) return;
    this.inited = true;
    window
      .matchMedia("(prefers-color-scheme: dark)")
      .addEventListener("change", () => {
        if (this.preference === "system") void this.apply();
      });
    try {
      this.preference = asPreference(await getTheme());
    } catch (e) {
      console.error("get_theme failed", e);
    }
    await this.apply();
  }

  async set(preference: ThemePreference) {
    this.preference = preference;
    await this.apply();
    try {
      await saveTheme(preference);
    } catch (e) {
      console.error("save_theme failed", e);
    }
  }

  private async apply() {
    const token = ++this.token;
    const preference = this.preference;
    try {
      // 先把窗口主题设好（或放回系统），再问窗口外观，结果才准
      await getCurrentWindow().setTheme(preference === "system" ? null : preference);
    } catch (e) {
      console.error("set_theme failed", e);
    }
    let resolved: ResolvedTheme = preference === "system" ? "light" : preference;
    if (preference === "system") {
      try {
        resolved = await systemTheme();
      } catch (e) {
        console.error("system_theme failed", e);
        resolved = cachedTheme();
      }
    }
    if (token !== this.token) return;
    this.resolved = resolved;
    document.documentElement.dataset.theme = resolved;
    try {
      localStorage.setItem(CACHE_KEY, resolved);
    } catch {
      // 写不进缓存不影响使用
    }
  }
}

export const theme = new ThemeStore();
