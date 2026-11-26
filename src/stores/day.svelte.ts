// 选中日期与当日事项的全局状态。
//
// Svelte 5 rune：用 $state 暴露响应式数据，组件 import 后直接用。
// 所有改动都走 commit：把整个列表交给后端校验并保存，后端返回权威结果；
// 保存期间界面上的改动按钮全部禁用，避免两次改动互相覆盖。

import { getDay, saveDay } from "../api";
import { localDayKey } from "../time";
import type { DayView, Item, PaletteColor } from "../types";

class DayStore {
  /** 选中日期（YYYY-MM-DD，本地时区）。 */
  day = $state(localDayKey(new Date()));
  items = $state<Item[]>([]);
  /** 这一天还没保存过时，内容是从哪一天带出来的。 */
  copiedFrom = $state<string | null>(null);
  /** 是否已落盘（false = 只是带出来的展示，改动后才保存）。 */
  persisted = $state(false);
  /** 调色板，由后端随每次数据一起下发。 */
  palette = $state<PaletteColor[]>([]);
  loading = $state(true);
  saving = $state(false);
  /** 给用户看的错误；下一次成功操作时清除。 */
  error = $state("");

  // 只认最后一次 load 的结果：快速切日期时，旧请求的返回不覆盖新日期
  private loadToken = 0;

  /** 切到某一天并加载。 */
  async load(day: string = this.day): Promise<void> {
    const token = ++this.loadToken;
    this.day = day;
    this.loading = true;
    this.error = "";
    try {
      const view = await getDay(day);
      if (token !== this.loadToken) return;
      this.apply(view);
    } catch (e) {
      if (token !== this.loadToken) return;
      this.error = `加载失败：${messageOf(e)}`;
    } finally {
      if (token === this.loadToken) this.loading = false;
    }
  }

  /** 保存整天的列表。失败时列表保持原样，错误写入 error。 */
  async commit(items: Item[]): Promise<boolean> {
    if (this.saving) return false;
    const day = this.day;
    this.saving = true;
    try {
      const view = await saveDay(day, items);
      // 保存期间用户可能切到了别的日子：不覆盖新日子的显示
      if (day === this.day) this.apply(view);
      return true;
    } catch (e) {
      this.error = messageOf(e);
      return false;
    } finally {
      this.saving = false;
    }
  }

  private apply(view: DayView) {
    this.items = view.items;
    this.copiedFrom = view.copiedFrom;
    this.persisted = view.persisted;
    this.palette = view.palette;
    this.error = "";
  }
}

// Tauri 的 invoke 失败时抛的就是后端返回的字符串。
function messageOf(e: unknown): string {
  if (typeof e === "string") return e;
  if (e instanceof Error) return e.message;
  return String(e);
}

export const day = new DayStore();
