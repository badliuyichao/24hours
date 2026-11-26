// 与 Rust model.rs 的 serde 结构一一对应（camelCase）。

/** 调色板里的一个颜色；名字只做提示用。 */
export interface PaletteColor {
  name: string;
  /** `#RRGGBB` */
  color: string;
}

/** 一个事项：占环上 minutes / 1440 的一段弧。 */
export interface Item {
  id: string;
  name: string;
  /**
   * `#RRGGBB`。提交时留空表示自动配色，由后端取这一天还没用过的颜色；
   * 后端返回的事项一定有值。
   */
  color: string;
  minutes: number;
}

/** 某一天的数据（get_day / save_day 的返回）。 */
export interface DayView {
  /** `YYYY-MM-DD` */
  day: string;
  items: Item[];
  /** 这一天还没保存过时，内容是从哪一天带出来的。 */
  copiedFrom: string | null;
  /** 是否已落盘（false = 只是带出来的展示）。 */
  persisted: boolean;
  /** 调色板，给选择器用；唯一的一份在 Rust model.rs::PALETTE。 */
  palette: PaletteColor[];
}

/** 外观偏好。 */
export type ThemePreference = "system" | "light" | "dark";

/** 实际生效的外观。 */
export type ResolvedTheme = "light" | "dark";
