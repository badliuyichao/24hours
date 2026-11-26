//! data.json 读写 —— 按天存放的事项（名称 + 颜色 + 时长）与外观偏好。
//!
//! 数据是单个 JSON 文件，结构：
//! ```json
//! { "version": 1, "theme": "system", "days": { "2026-11-26": [ { "id": "…", "name": "睡觉", "color": "#12B5B0", "minutes": 480 } ] } }
//! ```
//! 日期键（`YYYY-MM-DD`）由前端按本地时区生成，这里只校验格式；`days` 用
//! BTreeMap 保存，键按日期有序，取「之前最近一天」直接用 range。
//!
//! 路径：跨平台用户配置目录下的 `24hours/data.json`
//!   - macOS: ~/Library/Application Support/24hours/data.json
//!   - Windows: %APPDATA%\24hours\data.json
//!   - Linux: ~/.config/24hours/data.json
//!
//! 环的规则都在这里：同一天合计不超过 24 小时、时长大于 0、名称非空、颜色尽量不重复。

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

/// 一天的总分钟数：环的整圈。
pub const DAY_MINUTES: u32 = 24 * 60;

/// 事项名称最大长度（字符数）。
const NAME_MAX_CHARS: usize = 40;

/// 可选的外观：跟随系统 / 浅色 / 深色。
pub const THEMES: [&str; 3] = ["system", "light", "dark"];

/// 调色板里的一个颜色。名字只给前端的选择器做提示用。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaletteColor {
    pub name: String,
    pub color: String,
}

/// 调色板：环上各段弧的颜色从这里取，固定 12 色。
///
/// 不用标准色，走现在流行的色系（蒂芙尼蓝、鼠尾草绿、奶油黄……）。
/// **顺序有讲究**：自动配色按这个顺序取，所以列表里挨着的两件事拿到的也是相邻的两项，
/// 相邻两项的色相和明度都要差得开，环上才分得清。
/// 这是唯一的一份——前端的选择器用的也是它（随 DayView 下发）。
pub const PALETTE: [(&str, &str); 12] = [
    ("蒂芙尼蓝", "#12B5B0"),
    ("奶油黄", "#F0C75E"),
    ("薰衣草紫", "#A48FE0"),
    ("鼠尾草绿", "#8FBF9F"),
    ("干枯玫瑰", "#E8899C"),
    ("雾霾蓝", "#6FA8DC"),
    ("焦糖", "#D19A66"),
    ("薄荷绿", "#5ED4B5"),
    ("莓果粉", "#C96BB4"),
    ("橄榄绿", "#93A85D"),
    ("珊瑚橘", "#F08A6B"),
    ("可可", "#8B6B5B"),
];

/// 0.1.x 用过的标准色。启动时把这些颜色换成新调色板（见 `Data::migrate_colors`）。
const LEGACY_PALETTE: [&str; 12] = [
    "#3B82F6",
    "#F59E0B",
    "#10B981",
    "#EF4444",
    "#8B5CF6",
    "#EC4899",
    "#14B8A6",
    "#F97316",
    "#6366F1",
    "#84CC16",
    "#06B6D4",
    "#A855F7",
];

/// 下发给前端的调色板。
pub fn palette() -> Vec<PaletteColor> {
    PALETTE
        .iter()
        .map(|(name, color)| PaletteColor {
            name: (*name).into(),
            color: (*color).into(),
        })
        .collect()
}

/// 用户数据根目录：`<config_dir>/24hours/`。
pub fn data_dir() -> PathBuf {
    let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("24hours")
}

/// data.json 完整路径。
pub fn data_path() -> PathBuf {
    data_dir().join("data.json")
}

/// 一个事项：占环上 `minutes / 1440` 的一段弧。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    pub id: String,
    pub name: String,
    /// `#RRGGBB`。提交时留空表示自动配色（保存时由 `assign_colors` 填上，落盘后一定有值）。
    pub color: String,
    pub minutes: u32,
}

/// data.json 的根：按日期键存放每天的列表，外加外观偏好。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Data {
    #[serde(default)]
    pub version: u32,
    #[serde(default)]
    pub days: BTreeMap<String, Vec<Item>>,
    /// 外观偏好：system / light / dark（见 `THEMES`）。
    #[serde(default = "default_theme")]
    pub theme: String,
}

impl Default for Data {
    fn default() -> Self {
        Self {
            version: 0,
            days: BTreeMap::new(),
            theme: default_theme(),
        }
    }
}

fn default_theme() -> String {
    "system".into()
}

/// 规范化外观偏好：非法值一律回到「跟随系统」。
pub fn normalize_theme(raw: &str) -> String {
    let t = raw.trim().to_ascii_lowercase();
    if THEMES.contains(&t.as_str()) {
        t
    } else {
        default_theme()
    }
}

/// 某一天给前端的视图。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DayView {
    pub day: String,
    pub items: Vec<Item>,
    /// 这一天还没有自己的数据时，内容是从哪一天带出来的。
    pub copied_from: Option<String>,
    /// 是否已落盘（false = 只是展示，改动后才保存）。
    pub persisted: bool,
    /// 调色板，给前端的选择器用。
    pub palette: Vec<PaletteColor>,
}

impl Data {
    /// 启动时加载。文件不存在（首次使用 / 从未保存）→ 空数据；文件损坏 → 把原文件
    /// 挪到 `data.json.corrupt` 留给用户手动找回，再用空数据启动（不覆盖原文件）。
    pub fn load_or_recover(path: &Path) -> Data {
        if !path.exists() {
            return Data::default();
        }
        match Self::load(path) {
            Ok(data) => data,
            Err(e) => {
                let backup = path.with_extension("json.corrupt");
                match fs::rename(path, &backup) {
                    Ok(()) => {
                        eprintln!("data.json 无法解析（{e}），已挪到 {}", backup.display())
                    }
                    Err(e2) => eprintln!("data.json 无法解析（{e}），备份失败：{e2}"),
                }
                Data::default()
            }
        }
    }

    /// 读 data.json；不存在 / 不是合法 JSON / 结构不符都报错。
    pub fn load(path: &Path) -> Result<Data, String> {
        let body = fs::read_to_string(path).map_err(|e| e.to_string())?;
        let mut data: Data = serde_json::from_str(&body).map_err(|e| e.to_string())?;
        data.theme = normalize_theme(&data.theme);
        Ok(data)
    }

    /// 写 data.json：先写临时文件再改名（原子替换，中途崩溃不会留下半个文件）。
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let tmp = path.with_extension("json.tmp");
        fs::write(&tmp, serde_json::to_string_pretty(self)?)?;
        fs::rename(&tmp, path)
    }

    /// 取某一天的视图。这一天没有自己的数据时，带出之前最近一个非空的日子
    /// （只展示，不写入）。
    pub fn day_view(&self, day: &str) -> DayView {
        if let Some(items) = self.days.get(day) {
            return DayView {
                day: day.to_string(),
                items: items.clone(),
                copied_from: None,
                persisted: true,
                palette: palette(),
            };
        }
        // 从近到远找之前最近一个非空的日子
        let source = self
            .days
            .range(..day.to_string())
            .rev()
            .find(|(_, items)| !items.is_empty())
            .map(|(key, items)| (key.clone(), items.clone()));
        let (items, copied_from) = match source {
            Some((key, items)) => (items, Some(key)),
            None => (Vec::new(), None),
        };
        DayView {
            day: day.to_string(),
            items,
            copied_from,
            persisted: false,
            palette: palette(),
        }
    }

    /// 整天列表整体保存到内存：校验通过才写入，落盘由调用方负责。
    pub fn set_day(&mut self, day: &str, items: Vec<Item>) -> Result<DayView, String> {
        validate_day_key(day)?;
        let items = normalize_items(items)?;
        self.days.insert(day.to_string(), items);
        self.version = 1;
        Ok(self.day_view(day))
    }

    /// 把颜色升级到当前调色板（启动时调用一次）：
    ///   - 旧版本存下的标准色（`LEGACY_PALETTE`）视为「自动」，重新分配新调色板的颜色；
    ///   - 其余事项保住自己的颜色，撞色的按 `assign_colors` 的规则改掉。
    ///
    /// 返回是否有改动；调用方据此决定要不要落盘。
    pub fn migrate_colors(&mut self) -> bool {
        let legacy: HashSet<String> = LEGACY_PALETTE
            .iter()
            .map(|c| c.to_ascii_lowercase())
            .collect();
        let mut changed = false;
        for items in self.days.values_mut() {
            for it in items.iter_mut() {
                if legacy.contains(&it.color.to_ascii_lowercase()) {
                    it.color.clear();
                    changed = true;
                }
            }
            changed |= assign_colors(items);
        }
        changed
    }
}

/// 校验日期键：`YYYY-MM-DD`，且是真实存在的日期（前端生成，这里防手改 / 异常输入）。
pub fn validate_day_key(day: &str) -> Result<(), String> {
    let bad = || format!("日期格式不对：{day}（应为 YYYY-MM-DD）");
    let bytes = day.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return Err(bad());
    }
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    let (y, m, d) = (&day[..4], &day[5..7], &day[8..10]);
    if !digits(y) || !digits(m) || !digits(d) {
        return Err(bad());
    }
    let (year, month, date) = (
        y.parse::<u32>().unwrap(),
        m.parse::<u32>().unwrap(),
        d.parse::<u32>().unwrap(),
    );
    if !(1..=12).contains(&month) || date < 1 || date > days_in_month(year, month) {
        return Err(bad());
    }
    Ok(())
}

fn days_in_month(year: u32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ => {
            if is_leap(year) {
                29
            } else {
                28
            }
        }
    }
}

fn is_leap(year: u32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

/// 规范化并校验一天的列表：trim 名称、补生成空 / 重复 id、逐项校验，
/// 最后检查合计不超过 24 小时。错误信息直接给用户看。
pub fn normalize_items(raw: Vec<Item>) -> Result<Vec<Item>, String> {
    let mut seen = HashSet::new();
    let mut out = Vec::with_capacity(raw.len());
    let mut used = 0u32;
    for (i, mut it) in raw.into_iter().enumerate() {
        it.name = it.name.trim().to_string();
        if it.name.is_empty() {
            return Err(format!("第 {} 项还没有填名称", i + 1));
        }
        if it.name.chars().count() > NAME_MAX_CHARS {
            return Err(format!(
                "「{}」的名称太长了（最多 {NAME_MAX_CHARS} 个字）",
                it.name
            ));
        }
        if it.minutes == 0 {
            return Err(format!("「{}」的时长需要大于 0", it.name));
        }
        if it.minutes > DAY_MINUTES {
            return Err(format!("「{}」的时长不能超过 24 小时", it.name));
        }
        // 颜色可以留空（由 assign_colors 自动分配）；填了就必须是 #RRGGBB
        if !it.color.is_empty() {
            if !is_hex_color(&it.color) {
                return Err(format!("「{}」的颜色格式不对", it.name));
            }
            it.color = it.color.to_ascii_uppercase();
        }
        it.id = it.id.trim().to_string();
        if it.id.is_empty() || !seen.insert(it.id.clone()) {
            loop {
                it.id = new_item_id();
                if seen.insert(it.id.clone()) {
                    break;
                }
            }
        }
        if used + it.minutes > DAY_MINUTES {
            let left = DAY_MINUTES - used;
            return Err(if left == 0 {
                format!("「{}」放不下了：24 小时已经分完了", it.name)
            } else {
                format!(
                    "「{}」放不下了：还剩 {}可分配",
                    it.name,
                    format_minutes(left)
                )
            });
        }
        used += it.minutes;
        out.push(it);
    }
    // 颜色规则最后统一处理：填了自动的、撞色的，都在这里定下来
    assign_colors(&mut out);
    Ok(out)
}

/// 给一天的列表分配颜色，尽量让每个事项的颜色都不同：
///   - 没填颜色（自动）的，取调色板里这一天还没用过的第一个颜色；
///   - 与前面事项撞色的，同样换成一个没用过的颜色；用户指定的颜色优先保住；
///   - 调色板用完时（事项超过 12 个）才允许重复，此时取用得最少、
///     且与环上相邻两段都不同的颜色。
///
/// 返回是否有改动。
pub fn assign_colors(items: &mut [Item]) -> bool {
    // 第一遍：定下哪些事项保住自己的颜色。没填、或与前面撞色的，留给第二遍分配。
    let mut owned: HashSet<String> = HashSet::new();
    let mut reassign: Vec<bool> = Vec::with_capacity(items.len());
    for it in items.iter() {
        let c = it.color.to_ascii_lowercase();
        reassign.push(c.is_empty() || !owned.insert(c));
    }
    // 这一天还没用过的颜色，按调色板顺序取
    let mut unused: Vec<&str> = PALETTE
        .iter()
        .map(|(_, color)| *color)
        .filter(|c| !owned.contains(&c.to_ascii_lowercase()))
        .collect();

    let mut changed = false;
    for i in 0..items.len() {
        if !reassign[i] {
            continue;
        }
        let new = match unused.first() {
            Some(c) => {
                let c = (*c).to_string();
                owned.insert(c.to_ascii_lowercase());
                unused.remove(0);
                c
            }
            None => pick_repeating_color(items, i),
        };
        if new != items[i].color {
            items[i].color = new;
            changed = true;
        }
    }
    changed
}

/// 调色板用完后的折中：取当前用得最少的颜色；打平时避开环上相邻的两段
/// （前一段，以及列表最后一项对应的第一段——环是闭合的）。
fn pick_repeating_color(items: &[Item], i: usize) -> String {
    let lower = |s: &str| s.to_ascii_lowercase();
    let mut counts: HashMap<String, usize> = HashMap::new();
    for (j, it) in items.iter().enumerate() {
        if j == i || it.color.is_empty() {
            continue;
        }
        *counts.entry(lower(&it.color)).or_default() += 1;
    }
    let prev = if i > 0 { Some(lower(&items[i - 1].color)) } else { None };
    let next = if i + 1 < items.len() {
        Some(lower(&items[i + 1].color))
    } else {
        Some(lower(&items[0].color))
    };

    let mut best = PALETTE[0].1;
    let mut best_score = usize::MAX;
    for (_, c) in PALETTE {
        let cl = lower(c);
        let mut score = counts.get(&cl).copied().unwrap_or(0) * 4;
        if prev.as_deref() == Some(cl.as_str()) {
            score += 2;
        }
        if next.as_deref() == Some(cl.as_str()) {
            score += 1;
        }
        if score < best_score {
            best_score = score;
            best = c;
        }
    }
    best.to_string()
}

fn is_hex_color(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 7 && b[0] == b'#' && b[1..].iter().all(|c| c.is_ascii_hexdigit())
}

/// 一天的合计分钟数（列表未校验时也不会溢出）。
pub fn total_minutes(items: &[Item]) -> u32 {
    items
        .iter()
        .fold(0u32, |sum, it| sum.saturating_add(it.minutes))
}

/// 「8 小时 30 分」；不足一小时只显示分，整小时只显示小时。
pub fn format_minutes(minutes: u32) -> String {
    let (h, m) = (minutes / 60, minutes % 60);
    match (h, m) {
        (0, m) => format!("{m} 分"),
        (h, 0) => format!("{h} 小时"),
        (h, m) => format!("{h} 小时 {m} 分"),
    }
}

/// 事项稳定 ID：纳秒时间戳（十六进制）+ 进程内序号。手工添加频率极低，
/// 时间戳 + 序号足够避免撞号；删除后不复用。
pub fn new_item_id() -> String {
    static SEQ: AtomicU32 = AtomicU32::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    format!("{nanos:x}{seq:04x}")
}

#[cfg(test)]
mod tests {
    use std::collections::{HashMap, HashSet};
    use std::fs;
    use std::path::PathBuf;

    use super::{
        assign_colors, days_in_month, format_minutes, new_item_id, normalize_items,
        normalize_theme, palette, total_minutes, validate_day_key, Data, DayView, Item,
        DAY_MINUTES, LEGACY_PALETTE, PALETTE, THEMES,
    };

    /// 调色板第 i 项的颜色值（测试里用起来短一点）。
    fn hex(i: usize) -> &'static str {
        PALETTE[i].1
    }

    fn item(id: &str, name: &str, minutes: u32) -> Item {
        Item {
            id: id.into(),
            name: name.into(),
            color: hex(0).into(),
            minutes,
        }
    }

    /// 自动配色的事项（颜色留空）。
    fn auto(id: &str, name: &str) -> Item {
        Item {
            id: id.into(),
            name: name.into(),
            color: String::new(),
            minutes: 60,
        }
    }

    /// 指定了颜色的事项。
    fn painted(id: &str, name: &str, color: &str) -> Item {
        Item {
            id: id.into(),
            name: name.into(),
            color: color.into(),
            minutes: 60,
        }
    }

    fn colors(items: &[Item]) -> Vec<&str> {
        items.iter().map(|i| i.color.as_str()).collect()
    }

    /// 每个测试独占的临时目录里的 data.json；返回路径和清理函数。
    fn temp_file(tag: &str) -> (PathBuf, impl FnOnce()) {
        let dir = std::env::temp_dir().join(format!("hours24-test-{}-{}", std::process::id(), tag));
        fs::create_dir_all(&dir).unwrap();
        let cleanup_dir = dir.clone();
        (
            dir.join("data.json"),
            move || {
                let _ = fs::remove_dir_all(cleanup_dir);
            },
        )
    }

    // ── 调色板 ──

    #[test]
    fn palette_has_twelve_distinct_named_colors() {
        let p = palette();
        assert_eq!(p.len(), 12);
        let set: HashSet<&str> = p.iter().map(|c| c.color.as_str()).collect();
        assert_eq!(set.len(), 12, "颜色不能重复");
        assert!(p.iter().all(|c| c.color.len() == 7 && c.color.starts_with('#')));
        assert!(p.iter().all(|c| !c.name.is_empty()), "每个颜色都有名字");
        assert_eq!(p[0].name, "蒂芙尼蓝");
    }

    #[test]
    fn palette_does_not_overlap_legacy() {
        // 否则迁移时新旧颜色分不清
        for (_, c) in PALETTE {
            assert!(
                !LEGACY_PALETTE.contains(&c),
                "{c} 不能同时出现在新旧调色板里"
            );
        }
    }

    // ── 日期键 ──

    #[test]
    fn day_key_accepts_real_dates() {
        for ok in ["2026-11-26", "2024-02-29", "2000-02-29", "0001-01-01", "9999-12-31"] {
            assert!(validate_day_key(ok).is_ok(), "{ok} 应合法");
        }
    }

    #[test]
    fn day_key_rejects_bad_dates() {
        for bad in [
            "",
            "2026-13-01",
            "2026-00-10",
            "2026-11-00",
            "2026-11-32",
            "2025-02-29",
            "1900-02-29",
            "2026/11/26",
            "2026-11-26x",
            "2026-1-26",
            "abcd-ef-gh",
            "２026-11-26",
        ] {
            assert!(validate_day_key(bad).is_err(), "{bad} 应非法");
        }
    }

    #[test]
    fn leap_year_rules() {
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2000, 2), 29);
        assert_eq!(days_in_month(2025, 2), 28);
        assert_eq!(days_in_month(1900, 2), 28);
        assert_eq!(days_in_month(2026, 4), 30);
    }

    // ── 列表校验 ──

    #[test]
    fn normalize_trims_names_and_fills_ids() {
        let out = normalize_items(vec![
            item("  a  ", "  睡觉 ", 480),
            item("", "工作", 480),
            item("a", "通勤", 90),
        ])
        .unwrap();
        assert_eq!(out[0].id, "a");
        assert_eq!(out[0].name, "睡觉");
        assert!(!out[1].id.is_empty(), "空 id 补生成");
        assert_ne!(out[2].id, "a", "重复 id 重新生成");
        let mut set = HashSet::new();
        assert!(out.iter().all(|i| set.insert(i.id.clone())), "id 必须唯一");
    }

    #[test]
    fn normalize_rejects_bad_items() {
        assert!(normalize_items(vec![item("a", "   ", 60)])
            .unwrap_err()
            .contains("名称"));
        assert!(normalize_items(vec![item("a", "睡觉", 0)])
            .unwrap_err()
            .contains("时长"));

        assert!(normalize_items(vec![item("a", "睡觉", DAY_MINUTES + 1)])
            .unwrap_err()
            .contains("24 小时"));

        let mut bad_color = item("a", "睡觉", 60);
        bad_color.color = "blue".into();
        assert!(normalize_items(vec![bad_color])
            .unwrap_err()
            .contains("颜色"));

        assert!(normalize_items(vec![item("a", &"长".repeat(41), 60)])
            .unwrap_err()
            .contains("太长"));
    }

    #[test]
    fn normalize_rejects_overflow_and_reports_remaining() {
        // 8 + 8 + 7 = 23 小时，再放 2 小时放不下：还剩 1 小时
        let err = normalize_items(vec![
            item("a", "睡觉", 480),
            item("b", "工作", 480),
            item("c", "学习", 420),
            item("d", "娱乐", 120),
        ])
        .unwrap_err();
        assert_eq!(err, "「娱乐」放不下了：还剩 1 小时可分配");

        // 正好 24 小时：允许
        assert!(normalize_items(vec![item("a", "睡觉", 480), item("b", "工作", 960)]).is_ok());

        // 已分满再来一项
        let err = normalize_items(vec![
            item("a", "睡觉", 480),
            item("b", "工作", 960),
            item("c", "娱乐", 30),
        ])
        .unwrap_err();
        assert_eq!(err, "「娱乐」放不下了：24 小时已经分完了");
    }

    // ── 某一天的视图 ──

    #[test]
    fn day_view_returns_saved_day_as_persisted() {
        let mut data = Data::default();
        let view = data
            .set_day("2026-11-26", vec![item("a", "睡觉", 480)])
            .unwrap();
        assert!(view.persisted);
        assert_eq!(view.copied_from, None);
        assert_eq!(view.day, "2026-11-26");

        let view = data.day_view("2026-11-26");
        assert!(view.persisted);
        assert_eq!(view.items, vec![item("a", "睡觉", 480)]);
    }

    #[test]
    fn day_view_copies_nearest_earlier_nonempty_day() {
        let mut data = Data::default();
        data.set_day("2026-11-24", vec![item("a", "睡觉", 480)])
            .unwrap();
        data.set_day(
            "2026-11-26",
            vec![item("b", "工作", 480), item("c", "睡觉", 480)],
        )
        .unwrap();

        // 没有数据的中间一天：带出之前最近一天（11-24），且不算已保存
        let view = data.day_view("2026-11-25");
        assert!(!view.persisted);
        assert_eq!(view.copied_from.as_deref(), Some("2026-11-24"));
        assert_eq!(view.items.len(), 1);
        assert_eq!(view.items[0].name, "睡觉");

        // 之后的日子：带出 11-26
        let view = data.day_view("2026-11-27");
        assert_eq!(view.copied_from.as_deref(), Some("2026-11-26"));
        assert_eq!(view.items.len(), 2);

        // 最早一天之前：没有可带出的
        let view = data.day_view("2026-11-20");
        assert_eq!(view.copied_from, None);
        assert!(view.items.is_empty());

        // 带出只是展示：不改变数据
        assert!(!data.days.contains_key("2026-11-25"));
    }

    #[test]
    fn saved_empty_day_stays_empty_and_is_skipped_as_source() {
        let mut data = Data::default();
        data.set_day("2026-11-24", vec![item("a", "睡觉", 480)])
            .unwrap();
        // 用户把 11-26 清空并保存：这一天就是空的，不再往前带
        let view = data.set_day("2026-11-26", vec![]).unwrap();
        assert!(view.persisted);
        assert!(view.items.is_empty());
        let view = data.day_view("2026-11-26");
        assert!(view.items.is_empty());
        assert_eq!(view.copied_from, None);

        // 11-27 找「之前最近一个非空的日子」→ 跳过空的 11-26，取 11-24
        let view = data.day_view("2026-11-27");
        assert_eq!(view.copied_from.as_deref(), Some("2026-11-24"));
    }

    #[test]
    fn set_day_rejects_bad_input_without_touching_data() {
        let mut data = Data::default();
        assert!(data.set_day("2026-13-01", vec![]).is_err());
        assert!(data
            .set_day("2026-11-26", vec![item("a", "睡觉", 0)])
            .is_err());
        assert!(data.days.is_empty());
        assert_eq!(data.version, 0);
    }

    // ── 文件读写 ──

    #[test]
    fn save_then_load_round_trip() {
        let (path, cleanup) = temp_file("round-trip");
        let mut data = Data::default();
        data.set_day("2026-11-26", vec![item("a", "睡觉", 480)])
            .unwrap();
        data.save(&path).unwrap();

        let loaded = Data::load(&path).unwrap();
        assert_eq!(loaded, data);
        assert_eq!(loaded.version, 1);
        assert!(
            !path.with_extension("json.tmp").exists(),
            "临时文件不残留"
        );
        cleanup();
    }

    #[test]
    fn missing_file_is_not_created_on_startup() {
        let (path, cleanup) = temp_file("missing");
        assert!(Data::load(&path).is_err());
        assert_eq!(Data::load_or_recover(&path), Data::default());
        assert!(!path.exists(), "启动不应凭空创建文件");
        assert!(
            !path.with_extension("json.corrupt").exists(),
            "文件不存在不算损坏，不应产生备份"
        );
        cleanup();
    }

    #[test]
    fn recover_keeps_corrupt_file_as_backup() {
        let (path, cleanup) = temp_file("corrupt");
        fs::write(&path, "{ not json").unwrap();
        let data = Data::load_or_recover(&path);
        assert_eq!(data, Data::default());
        let backup = path.with_extension("json.corrupt");
        assert_eq!(
            fs::read_to_string(&backup).unwrap(),
            "{ not json",
            "原文件内容保留在备份里"
        );
        assert!(!path.exists());
        cleanup();
    }

    // ── 外观偏好 ──

    #[test]
    fn theme_defaults_to_system_and_round_trips() {
        let (path, cleanup) = temp_file("theme");
        let mut data = Data::default();
        assert_eq!(data.theme, "system", "默认跟随系统");
        data.theme = "dark".into();
        data.save(&path).unwrap();
        assert_eq!(Data::load(&path).unwrap().theme, "dark");
        cleanup();
    }

    #[test]
    fn invalid_or_missing_theme_falls_back_to_system() {
        let (path, cleanup) = temp_file("theme-bad");
        fs::write(&path, r##"{"version":1,"days":{},"theme":"neon"}"##).unwrap();
        assert_eq!(Data::load(&path).unwrap().theme, "system");
        fs::write(&path, r##"{"version":1,"days":{}}"##).unwrap();
        assert_eq!(
            Data::load(&path).unwrap().theme,
            "system",
            "旧版本的数据文件没有 theme 字段"
        );
        cleanup();
    }

    #[test]
    fn normalize_theme_accepts_known_values_case_insensitively() {
        assert_eq!(normalize_theme(" Light "), "light");
        assert_eq!(normalize_theme("DARK"), "dark");
        assert_eq!(normalize_theme("system"), "system");
        assert_eq!(normalize_theme(""), "system");
        assert_eq!(normalize_theme("oled"), "system");
        assert_eq!(THEMES, ["system", "light", "dark"]);
    }

    // ── 小工具函数 ──

    #[test]
    fn format_minutes_cases() {
        assert_eq!(format_minutes(0), "0 分");
        assert_eq!(format_minutes(30), "30 分");
        assert_eq!(format_minutes(60), "1 小时");
        assert_eq!(format_minutes(480), "8 小时");
        assert_eq!(format_minutes(510), "8 小时 30 分");
        assert_eq!(format_minutes(1440), "24 小时");
    }

    #[test]
    fn total_minutes_does_not_overflow() {
        let mut huge = item("a", "睡觉", 60);
        huge.minutes = u32::MAX;
        assert_eq!(total_minutes(&[huge, item("b", "工作", 60)]), u32::MAX);
        assert_eq!(total_minutes(&[]), 0);
    }

    #[test]
    fn new_item_id_is_unique() {
        let a = new_item_id();
        let b = new_item_id();
        assert_ne!(a, b, "连续两次生成不应相同");
        assert!(!a.is_empty());
    }

    // ── 与前端的数据格式 ──

    #[test]
    fn wire_format_matches_frontend_types() {
        // 前端 types.ts 里是 copiedFrom / persisted / palette（camelCase），这里确认键名一致
        let view = DayView {
            day: "2026-11-26".into(),
            items: vec![item("a", "睡觉", 480)],
            copied_from: Some("2026-11-25".into()),
            persisted: false,
            palette: palette(),
        };
        let v = serde_json::to_value(&view).unwrap();
        assert_eq!(v["day"], "2026-11-26");
        assert_eq!(v["copiedFrom"], "2026-11-25");
        assert_eq!(v["persisted"], false);
        assert_eq!(v["palette"][0]["name"], "蒂芙尼蓝");
        assert_eq!(v["palette"][0]["color"], hex(0));
        assert_eq!(v["palette"].as_array().unwrap().len(), PALETTE.len());
        assert_eq!(v["items"][0]["name"], "睡觉");
        assert_eq!(v["items"][0]["color"], hex(0));
        assert_eq!(v["items"][0]["minutes"], 480);

        // 前端发来的 JSON 能原样解析（颜色值里带 "#，原始字符串要用两层 #）
        let parsed: Vec<Item> = serde_json::from_str(
            r##"[{"id":"x","name":"工作","color":"#F59E0B","minutes":480}]"##,
        )
        .unwrap();
        assert_eq!(parsed[0].id, "x");
        assert_eq!(parsed[0].name, "工作");
        assert_eq!(parsed[0].minutes, 480);
    }

    // ── 颜色分配 ──

    #[test]
    fn auto_items_get_unused_colors_in_palette_order() {
        let mut items = vec![auto("a", "睡觉"), auto("b", "工作"), auto("c", "通勤")];
        assert!(assign_colors(&mut items));
        assert_eq!(colors(&items), vec![hex(0), hex(1), hex(2)]);
    }

    #[test]
    fn chosen_colors_are_kept_and_skipped() {
        // 第二项指定了第 2 种颜色：自动的两项取第 1、3 种，不会撞上它
        let mut items = vec![auto("a", "睡觉"), painted("b", "工作", hex(1)), auto("c", "通勤")];
        assert!(assign_colors(&mut items));
        assert_eq!(colors(&items), vec![hex(0), hex(1), hex(2)]);
    }

    #[test]
    fn chosen_color_wins_over_earlier_auto_item() {
        // 第一项自动、第二项指定了第 1 种颜色：自动的那项让开，取下一个没用过的
        let mut items = vec![auto("a", "睡觉"), painted("b", "工作", hex(0))];
        assert!(assign_colors(&mut items));
        assert_eq!(colors(&items), vec![hex(1), hex(0)]);
    }

    #[test]
    fn duplicate_colors_are_reassigned() {
        // 早期版本的缺陷：手动选过颜色后，后面每一项都沿用同一个颜色。
        // 第一项（用户选的）保留，撞色的第二项换成没用过的第 1 种。
        let mut items = vec![painted("a", "睡觉", hex(8)), painted("b", "早饭", hex(8))];
        assert!(assign_colors(&mut items));
        assert_eq!(colors(&items), vec![hex(8), hex(0)]);
    }

    #[test]
    fn duplicates_ignore_case() {
        let mut lower = painted("a", "睡觉", hex(0));
        lower.color = hex(0).to_ascii_lowercase();
        let mut items = vec![lower, painted("b", "工作", hex(0))];
        assert!(assign_colors(&mut items));
        assert_ne!(
            items[0].color.to_ascii_lowercase(),
            items[1].color.to_ascii_lowercase()
        );
    }

    #[test]
    fn custom_color_outside_palette_is_kept_and_not_taken() {
        // 手改数据文件带来的自定义颜色也认，而且不会被自动项占用
        let mut items = vec![painted("a", "睡觉", "#123456"), auto("b", "工作")];
        assert!(assign_colors(&mut items));
        assert_eq!(colors(&items), vec!["#123456", hex(0)]);
    }

    #[test]
    fn already_distinct_list_is_left_alone() {
        // 乱序、不按调色板顺序也没关系：只要不重复就不动
        let mut items = vec![painted("a", "睡觉", hex(7)), painted("b", "工作", hex(3))];
        assert!(!assign_colors(&mut items), "不该有改动");
        assert_eq!(colors(&items), vec![hex(7), hex(3)]);
    }

    #[test]
    fn beyond_palette_repeats_least_used_and_avoids_neighbors() {
        // 13 项全自动：前 12 项各不相同，第 13 项只能重复
        let mut items: Vec<Item> = (0..13).map(|i| auto(&format!("i{i}"), "事项")).collect();
        assert!(assign_colors(&mut items));
        let c = colors(&items);
        assert_eq!(
            c.iter().collect::<HashSet<_>>().len(),
            PALETTE.len(),
            "调色板 12 色全部用到"
        );
        assert_ne!(c[12], c[11], "不能和前一段同色");
        assert_ne!(c[12], c[0], "环是闭合的：不能和第一段同色");

        // 恰好一种颜色用了两次，其余各一次
        let mut count: HashMap<&str, usize> = HashMap::new();
        for x in c {
            *count.entry(x).or_default() += 1;
        }
        assert_eq!(count.values().filter(|n| **n == 2).count(), 1);
        assert!(count.values().all(|n| *n <= 2));
    }

    #[test]
    fn normalize_fills_empty_color_and_uppercases() {
        let mut lower = auto("a", "睡觉");
        lower.color = hex(0).to_ascii_lowercase();
        let out = normalize_items(vec![lower, auto("b", "工作")]).unwrap();
        assert_eq!(colors(&out), vec![hex(0), hex(1)]);
    }

    // ── 启动时的颜色升级 ──

    #[test]
    fn migrate_remaps_legacy_colors_in_list_order() {
        // 用户在 0.1.x 存下的两条：一条是手动选的靛蓝，一条是自动的蓝色
        let mut data = Data::default();
        data.days.insert(
            "2026-11-26".into(),
            vec![
                painted("a", "睡觉", LEGACY_PALETTE[8]),
                painted("b", "早饭", LEGACY_PALETTE[0]),
            ],
        );
        assert!(data.migrate_colors());
        assert_eq!(colors(&data.days["2026-11-26"]), vec![hex(0), hex(1)]);
        assert!(!data.migrate_colors(), "升级过一次之后不再有改动");
    }

    #[test]
    fn migrate_keeps_custom_colors_and_fixes_duplicates() {
        let mut data = Data::default();
        // 本来就没问题的一天：不动
        data.days.insert(
            "2026-11-25".into(),
            vec![painted("c", "工作", "#123456"), painted("d", "阅读", hex(3))],
        );
        // 撞色 + 旧标准色混在一起的一天
        data.days.insert(
            "2026-11-26".into(),
            vec![
                painted("a", "睡觉", hex(5)),
                painted("b", "早饭", hex(5)),
                painted("e", "通勤", LEGACY_PALETTE[1]),
            ],
        );

        assert!(data.migrate_colors());
        assert_eq!(colors(&data.days["2026-11-25"]), vec!["#123456", hex(3)]);
        // 第一项保住雾霾蓝；撞色的第二项换成第 1 种；旧标准色那一项换成第 2 种
        assert_eq!(colors(&data.days["2026-11-26"]), vec![hex(5), hex(0), hex(1)]);
    }

    #[test]
    fn day_view_carries_palette() {
        let view = Data::default().day_view("2026-11-26");
        assert_eq!(view.palette, palette());
    }
}
