//! Tauri commands：前端 ↔ data.json 的唯一通道。
//!
//!   - get_day / save_day：某一天的事项（整天列表整体保存）
//!   - get_theme / save_theme / system_theme：外观偏好
//!   - adjust_window_height：用户拖拽缩放后把窗口拉回 iPhone 比例
//!   - open_data_file：用系统默认程序打开 data.json
//!
//! 保存走「克隆 → 改 → 落盘 → 替换」：落盘失败时内存不变，前后端不会各说各话。
//! 命令函数只是薄包装，逻辑在 read_* / write_* 函数里（便于单元测试）。

use std::path::Path;
use std::sync::Mutex;

use tauri::{LogicalSize, State};

use crate::model::{self, Data, DayView, Item};

#[tauri::command]
pub fn get_day(day: String, data: State<'_, Mutex<Data>>) -> Result<DayView, String> {
    read_day(&data, &day)
}

#[tauri::command]
pub async fn save_day(
    day: String,
    items: Vec<Item>,
    data: State<'_, Mutex<Data>>,
) -> Result<DayView, String> {
    write_day(&data, &model::data_path(), &day, items)
}

#[tauri::command]
pub fn get_theme(data: State<'_, Mutex<Data>>) -> String {
    read_theme(&data)
}

#[tauri::command]
pub async fn save_theme(
    theme: String,
    data: State<'_, Mutex<Data>>,
) -> Result<(), String> {
    write_theme(&data, &model::data_path(), &theme)
}

/// 窗口当前的深浅色。前端在「跟随系统」时先把窗口主题放回系统，再来问，
/// 拿到的就是系统的外观。
#[tauri::command]
pub fn system_theme(window: tauri::WebviewWindow) -> Result<String, String> {
    match window.theme() {
        Ok(tauri::Theme::Dark) => Ok("dark".to_string()),
        Ok(_) => Ok("light".to_string()),
        Err(e) => Err(e.to_string()),
    }
}

/// 把窗口高度调整 `delta`（逻辑像素）。前端在用户拖拽缩放后调用，把窗口拉回 iPhone 比例：
/// 只有网页知道自己真正可用的高度，所以由前端算出差多少，这里只负责改。
#[tauri::command]
pub fn adjust_window_height(delta: f64, window: tauri::WebviewWindow) -> Result<(), String> {
    if !delta.is_finite() || delta.abs() > 2000.0 {
        return Ok(());
    }
    if window.is_fullscreen().unwrap_or(false) {
        return Ok(());
    }
    let scale = window.scale_factor().map_err(|e| e.to_string())?;
    let size = window.inner_size().map_err(|e| e.to_string())?;
    let width = size.width as f64 / scale;
    let height = size.height as f64 / scale;
    window
        .set_size(LogicalSize::new(width, height + delta))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn open_data_file() -> Result<(), String> {
    open_data_file_at(&model::data_path())
}

/// 取某一天的视图（这一天没有数据时带出之前最近一天，不落盘）。
pub fn read_day(data: &Mutex<Data>, day: &str) -> Result<DayView, String> {
    model::validate_day_key(day)?;
    let data = data.lock().map_err(|_| "数据被占用，请重试".to_string())?;
    Ok(data.day_view(day))
}

/// 整天列表整体保存：先在副本上校验并落盘，成功后才替换内存。
pub fn write_day(
    data: &Mutex<Data>,
    path: &Path,
    day: &str,
    items: Vec<Item>,
) -> Result<DayView, String> {
    let mut data = data.lock().map_err(|_| "数据被占用，请重试".to_string())?;
    let mut next = data.clone();
    let view = next.set_day(day, items)?;
    next.save(path).map_err(|e| format!("保存失败：{e}"))?;
    *data = next;
    Ok(view)
}

/// 读外观偏好；读不到按「跟随系统」。
pub fn read_theme(data: &Mutex<Data>) -> String {
    data.lock()
        .map(|data| data.theme.clone())
        .unwrap_or_else(|_| "system".into())
}

/// 保存外观偏好（非法值会被规范成 system），同样先落盘再替换内存。
pub fn write_theme(data: &Mutex<Data>, path: &Path, theme: &str) -> Result<(), String> {
    let theme = model::normalize_theme(theme);
    let mut data = data.lock().map_err(|_| "数据被占用，请重试".to_string())?;
    let mut next = data.clone();
    next.theme = theme;
    next.version = 1;
    next.save(path).map_err(|e| format!("保存失败：{e}"))?;
    *data = next;
    Ok(())
}

/// 用系统默认程序打开 data.json。
pub fn open_data_file_at(path: &Path) -> Result<(), String> {
    // 还没保存过任何数据时文件不存在：先写一份空的，系统默认程序才有东西可开。
    if !path.exists() {
        Data::default()
            .save(path)
            .map_err(|e| format!("创建数据文件失败：{e}"))?;
    }
    open::that(path).map_err(|e| format!("打开失败：{e}"))
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::sync::Mutex;

    use super::{read_day, read_theme, write_day, write_theme, Item, Data};

    fn item(id: &str, name: &str, minutes: u32) -> Item {
        Item {
            id: id.into(),
            name: name.into(),
            color: String::new(),
            minutes,
        }
    }

    /// 每个测试独占的临时目录；返回 data.json 路径和清理函数。
    fn temp_file(tag: &str) -> (PathBuf, impl FnOnce()) {
        let dir = std::env::temp_dir().join(format!("hours24-cmd-test-{}-{}", std::process::id(), tag));
        fs::create_dir_all(&dir).unwrap();
        let cleanup_dir = dir.clone();
        (
            dir.join("data.json"),
            move || {
                let _ = fs::remove_dir_all(cleanup_dir);
            },
        )
    }

    #[test]
    fn write_then_read_goes_through_memory_and_disk() {
        let (path, cleanup) = temp_file("ok");
        let data = Mutex::new(Data::default());

        let view = write_day(&data, &path, "2026-11-26", vec![item("a", "睡觉", 480)]).unwrap();
        assert!(view.persisted);
        assert!(path.exists(), "落盘后才算成功");

        // 内存已替换：第二天能带出这一天
        let view = read_day(&data, "2026-11-27").unwrap();
        assert_eq!(view.copied_from.as_deref(), Some("2026-11-26"));

        // 磁盘内容与内存一致
        let on_disk = Data::load(&path).unwrap();
        assert_eq!(on_disk.days["2026-11-26"][0].name, "睡觉");
        cleanup();
    }

    #[test]
    fn rejected_save_changes_neither_memory_nor_disk() {
        let (path, cleanup) = temp_file("reject");
        let data = Mutex::new(Data::default());
        write_day(&data, &path, "2026-11-26", vec![item("a", "睡觉", 480)]).unwrap();
        let before = fs::read(&path).unwrap();

        // 合计超过 24 小时：报错给用户看，内存和磁盘都不动，也不留下临时文件
        let err = write_day(
            &data,
            &path,
            "2026-11-26",
            vec![item("a", "睡觉", 480), item("b", "工作", 960), item("c", "娱乐", 30)],
        )
        .unwrap_err();
        assert!(err.contains("放不下了"), "{err}");
        assert_eq!(fs::read(&path).unwrap(), before, "磁盘内容不应变化");
        assert!(!path.with_extension("json.tmp").exists(), "临时文件不残留");
        let view = read_day(&data, "2026-11-26").unwrap();
        assert_eq!(view.items.len(), 1);

        // 日期键非法：同样不落盘
        assert!(write_day(&data, &path, "2026-13-01", vec![]).is_err());
        {
            let guard = data.lock().unwrap();
            assert!(!guard.days.contains_key("2026-13-01"));
        }
        cleanup();
    }

    #[test]
    fn invalid_first_save_creates_no_file() {
        let (path, cleanup) = temp_file("nofile");
        let data = Mutex::new(Data::default());
        assert!(write_day(&data, &path, "2026-11-26", vec![item("a", "睡觉", 0)]).is_err());
        assert!(!path.exists(), "校验失败不应创建文件");
        cleanup();
    }

    #[test]
    fn disk_failure_keeps_memory_unchanged() {
        let (path, cleanup) = temp_file("io");
        let data = Mutex::new(Data::default());
        // 让父目录创建失败：用一个同名文件挡住目录
        let blocker = path.parent().unwrap().join("blocked");
        fs::write(&blocker, "not a dir").unwrap();
        let bad_path = blocker.join("data.json");

        let err = write_day(&data, &bad_path, "2026-11-26", vec![item("a", "睡觉", 480)]).unwrap_err();
        assert!(err.starts_with("保存失败"), "{err}");
        {
            let guard = data.lock().unwrap();
            assert!(guard.days.is_empty(), "落盘失败时内存不变");
        }
        cleanup();
    }

    #[test]
    fn read_day_rejects_bad_day_key() {
        let data = Mutex::new(Data::default());
        assert!(read_day(&data, "not-a-date").is_err());
    }

    #[test]
    fn theme_is_saved_normalized_and_persisted() {
        let (path, cleanup) = temp_file("theme");
        let data = Mutex::new(Data::default());
        assert_eq!(read_theme(&data), "system");

        write_theme(&data, &path, "dark").unwrap();
        assert_eq!(read_theme(&data), "dark");
        assert_eq!(Data::load(&path).unwrap().theme, "dark", "落盘后才算成功");

        // 非法值不报错，回到跟随系统
        write_theme(&data, &path, "neon").unwrap();
        assert_eq!(read_theme(&data), "system");
        cleanup();
    }

    #[test]
    fn theme_write_failure_keeps_memory_unchanged() {
        let (path, cleanup) = temp_file("theme-io");
        let data = Mutex::new(Data::default());
        let blocker = path.parent().unwrap().join("blocked");
        fs::write(&blocker, "not a dir").unwrap();

        assert!(write_theme(&data, &blocker.join("data.json"), "dark").is_err());
        assert_eq!(read_theme(&data), "system", "落盘失败时内存不变");
        cleanup();
    }
}
