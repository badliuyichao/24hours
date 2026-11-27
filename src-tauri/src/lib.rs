//! 24hours · Tauri 后端入口。
//!
//!   - 启动时加载 data.json，托管为全局状态
//!   - 把颜色升级到当前调色板（有改动才落盘）
//!   - 在第一帧之前对齐原生窗口的外观（标题栏）
//!   - 注册命令（见 commands.rs）
//!
//! 没有托盘、定时器、平台专属逻辑：应用只在用户操作时读写数据。
//!
//! 0.5.0 起窗口是普通桌面窗口（默认 620×720，320–900 自由缩放），
//! 不再维持手机比例：布局由前端按宽度自适应（宽窗双列、窄窗上下堆叠）。

pub mod commands;
pub mod model;

use std::sync::Mutex;

use tauri::{Manager, Theme};

use model::Data;

/// 外观偏好 → 原生窗口主题。「跟随系统」用 None（放回系统外观）。
/// 单独提成函数是为了可测：映射错了会出现标题栏和内容割裂。
fn window_theme_for(preference: &str) -> Option<Theme> {
    match model::normalize_theme(preference) {
        s if s == "light" => Some(Theme::Light),
        s if s == "dark" => Some(Theme::Dark),
        _ => None,
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let path = model::data_path();
    let mut data = Data::load_or_recover(&path);
    // 旧版本存的是标准色，还可能有撞色：启动时换成新调色板，环上才分得开
    if data.migrate_colors() {
        if let Err(e) = data.save(&path) {
            eprintln!("升级颜色后保存失败：{e}");
        }
    }
    // 启动时应用到原生窗口的外观偏好（在 data 移入 manage 之前取出；
    // 见 setup 里的说明）。
    let theme_preference = model::normalize_theme(&data.theme);
    tauri::Builder::default()
        .manage(Mutex::new(data))
        .invoke_handler(tauri::generate_handler![
            commands::get_day,
            commands::save_day,
            commands::get_theme,
            commands::save_theme,
            commands::system_theme,
            commands::open_data_file,
        ])
        .setup(move |app| {
            // 窗口先隐藏（tauri.conf.json 的 visible:false）：尺寸 / 外观都就绪再显示。
            // 位置交给配置里的 center:true，这里不要再动——窗口还没显示时再居中，位置不可靠。
            if let Some(window) = app.get_webview_window("main") {
                // 在第一帧之前把保存的外观偏好应用到原生窗口。
                // 只靠前端 setTheme 赶不上首帧：webview 起来之前标题栏先按系统外观渲染，
                // 系统深色 + 偏好浅色时会出现一条深色标题栏配浅色内容（0.3.0 在 macOS 27 上实测）。
                // set_theme 出错只影响标题栏颜色，不阻止启动。
                if let Err(e) = window.set_theme(window_theme_for(&theme_preference)) {
                    eprintln!("启动应用外观失败：{e}");
                }
                let _ = window.show();
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::window_theme_for;

    #[test]
    fn theme_preference_maps_to_native_theme() {
        assert_eq!(window_theme_for("light"), Some(tauri::Theme::Light));
        assert_eq!(window_theme_for("dark"), Some(tauri::Theme::Dark));
        // 跟随系统：放回系统外观，而不是猜一个方向
        assert_eq!(window_theme_for("system"), None);
        // data.json 手改出的非法值回到跟随系统，不会把标题栏带向错误的一边
        assert_eq!(window_theme_for("neon"), None);
    }
}
