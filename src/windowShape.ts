// 窗口始终保持 iPhone 的屏幕比例（网页可用区域 390×844）。
//
// 只有网页知道自己真正可用的高度（macOS 上标题栏的高度 Tauri 不告诉后端），
// 所以比例由这里把关：用户拖拽缩放后算出高度差多少，让后端补回来；
// 补完会再来一次 resize，这时差值为 0，就此停住，不会来回抖。

import { invoke } from "@tauri-apps/api/core";

export const BASE_WIDTH = 390;
export const BASE_HEIGHT = 844;

let scheduled = false;

/** 窗口大小变化时调用。 */
export function enforcePhoneRatio() {
  if (scheduled) return;
  scheduled = true;
  requestAnimationFrame(() => {
    scheduled = false;
    const target = (window.innerWidth * BASE_HEIGHT) / BASE_WIDTH;
    const diff = target - window.innerHeight;
    if (Math.abs(diff) > 1) {
      invoke("adjust_window_height", { delta: diff }).catch((e) => {
        console.error("adjust_window_height failed", e);
      });
    }
  });
}
