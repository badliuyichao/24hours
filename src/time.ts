// 纯函数：分钟 ↔ 文字、日期键。无状态，方便复用。

/** 一天的分钟数：环的整圈。 */
export const DAY_MINUTES = 24 * 60;

/** 「8 小时 30 分」；整小时省略分，不足一小时只显示分。与 Rust model.rs::format_minutes 一致。 */
export function formatMinutes(total: number): string {
  const h = Math.floor(total / 60);
  const m = total % 60;
  if (h === 0) return `${m} 分`;
  if (m === 0) return `${h} 小时`;
  return `${h} 小时 ${m} 分`;
}

/** 紧凑写法「8h30m」，用在空间小的地方（环上的标注）。 */
export function formatShort(total: number): string {
  const h = Math.floor(total / 60);
  const m = total % 60;
  if (h === 0) return `${m}m`;
  if (m === 0) return `${h}h`;
  return `${h}h${m}m`;
}

/** 占 24 小时的百分比，四舍五入到整数；大于 0 但不足 1% 显示「<1%」。 */
export function percentOfDay(total: number): string {
  const pct = (total / DAY_MINUTES) * 100;
  if (pct > 0 && pct < 1) return "<1%";
  return `${Math.round(pct)}%`;
}

/** 小时 + 分钟两个输入框的值 → 总分钟。空值按 0，负数与小数向下取整。 */
export function joinMinutes(
  hours: string | number | null | undefined,
  minutes: string | number | null | undefined,
): number {
  const h = Math.max(0, Math.floor(Number(hours) || 0));
  const m = Math.max(0, Math.floor(Number(minutes) || 0));
  return h * 60 + m;
}

/** 本地日期 → `YYYY-MM-DD`（与 Rust 校验的格式一致）。 */
export function localDayKey(d: Date): string {
  const p = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}`;
}

/** `YYYY-MM-DD` → 本地零点的 Date。 */
export function parseDayKey(key: string): Date {
  const [y, m, d] = key.split("-").map(Number);
  return new Date(y, m - 1, d);
}

export function addDays(key: string, delta: number): string {
  const d = parseDayKey(key);
  d.setDate(d.getDate() + delta);
  return localDayKey(d);
}

const WEEKDAYS = ["周日", "周一", "周二", "周三", "周四", "周五", "周六"];

/** 「2026年11月26日 周四」。 */
export function formatDayLabel(key: string): string {
  return `${key.replaceAll("-", "/")} ${weekdayLabel(key)}`;
}

/** 「周四」。 */
export function weekdayLabel(key: string): string {
  return WEEKDAYS[parseDayKey(key).getDay()];
}

/** 「11月26日」。 */
export function monthDayLabel(key: string): string {
  const d = parseDayKey(key);
  return `${d.getMonth() + 1}月${d.getDate()}日`;
}

/** 相对今天的叫法：今天 / 昨天 / 明天；其他日子返回 null。 */
export function relativeDayLabel(
  key: string,
  todayKey = localDayKey(new Date()),
): string | null {
  if (key === todayKey) return "今天";
  if (key === addDays(todayKey, -1)) return "昨天";
  if (key === addDays(todayKey, 1)) return "明天";
  return null;
}
