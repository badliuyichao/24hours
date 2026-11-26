// 颜色小工具：给玻璃环上的弧做上下渐变（上亮下深，像一根有光的玻璃管）。

function parse(hex: string): [number, number, number] | null {
  const m = /^#([0-9a-f]{6})$/i.exec(hex);
  if (!m) return null;
  const n = parseInt(m[1], 16);
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
}

/**
 * 把颜色向白色（t > 0）或黑色（t < 0）混合，t 取 -1 到 1。
 * 不是 #RRGGBB 的值原样返回。
 */
export function tint(hex: string, t: number): string {
  const rgb = parse(hex);
  if (!rgb) return hex;
  const mix = (c: number) => Math.round(t >= 0 ? c + (255 - c) * t : c * (1 + t));
  return `rgb(${mix(rgb[0])}, ${mix(rgb[1])}, ${mix(rgb[2])})`;
}
