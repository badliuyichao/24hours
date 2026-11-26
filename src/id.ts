// 事项 ID：时间戳 + 随机串。只需在一天内唯一；后端对空 / 重复的 id 会补生成。
export function newId(): string {
  return `${Date.now().toString(36)}${Math.random().toString(36).slice(2, 8)}`;
}
