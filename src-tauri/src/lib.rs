//! 24hours · Tauri 后端入口。
//!
//!   - 启动时加载 data.json，托管为全局状态
//!   - 把颜色升级到当前调色板（有改动才落盘）
//!   - 按屏幕大小定好窗口尺寸
//!   - 注册命令（见 commands.rs）
//!
//! 没有托盘、定时器、平台专属逻辑：应用只在用户操作时读写数据。

pub mod commands;
pub mod model;

use std::sync::Mutex;

use tauri::{LogicalSize, Manager};

use model::Data;

/// iPhone 的屏幕比例（宽 / 高），按 iPhone 14 的逻辑分辨率 390×844。
const PHONE_RATIO: f64 = 390.0 / 844.0;
const PHONE_HEIGHT: f64 = 844.0;

/// 标题栏占的高度，Tauri 报的尺寸里不含它。
///
/// 在 macOS 上 `inner_size()` / `outer_size()` 返回的都是整个窗口的高度（含标题栏），
/// `set_size` 设的也是它——网页真正可用的高度要再减去标题栏。
/// Windows 上报的就是网页可用区域，不用补。
#[cfg(target_os = "macos")]
const CHROME_HEIGHT: f64 = 28.0;
#[cfg(not(target_os = "macos"))]
const CHROME_HEIGHT: f64 = 0.0;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let path = model::data_path();
    let mut data = Data::load_or_recover(&path);
    // 旧版本存的是标准色，还可能有撞色：启动时换成当前调色板，环上才分得开
    if data.migrate_colors() {
        if let Err(e) = data.save(&path) {
            eprintln!("升级颜色后保存失败：{e}");
        }
    }
    tauri::Builder::default()
        .manage(Mutex::new(data))
        .invoke_handler(tauri::generate_handler![
            commands::get_day,
            commands::save_day,
            commands::get_theme,
            commands::save_theme,
            commands::system_theme,
            commands::adjust_window_height,
            commands::open_data_file,
        ])
        .setup(|app| {
            // 窗口先隐藏（tauri.conf.json 的 visible:false）：量好尺寸再显示，避免先按旧尺寸出现再跳一下。
            // 位置交给配置里的 center:true，这里不要再动——窗口还没显示时再居中，位置不可靠。
            if let Some(window) = app.get_webview_window("main") {
                size_for_screen(&window);
                let _ = window.show();
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

/// 按 iPhone 14 的尺寸开（网页可用区域 390×844）；屏幕可用高度放不下时等比缩小
/// （前端会按窗口大小整体缩放，界面不重排）。
///
/// 之后用户拖拽缩放时的比例由前端负责：只有网页知道自己真正可用的高度
/// （见 `commands::adjust_window_height`）。
fn size_for_screen(window: &tauri::WebviewWindow) {
    let mut height = PHONE_HEIGHT;
    if let Ok(Some(monitor)) = window.current_monitor() {
        let avail_h = monitor.work_area().size.height as f64 / monitor.scale_factor();
        // 去掉标题栏，上下再各留一点边距
        height = (avail_h - CHROME_HEIGHT - 16.0).clamp(480.0, PHONE_HEIGHT);
    }
    let _ = window.set_size(LogicalSize::new(
        height * PHONE_RATIO,
        height + CHROME_HEIGHT,
    ));
}
