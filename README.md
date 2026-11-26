# 24hours

用一个 24 小时的环，看一天被什么事情占用。

界面是一个手机形状的窗口，分上下两部分：上面一个玻璃质感的环，整圈代表 24 小时；下面添加事项（名称 + 时长），比如「睡觉，8 小时」，环上就按比例填一段颜色。每天各有一份，可以切换日期回看；打开一个还没记过的日子时，会自动带出之前最近一天的事项，改改数字就行。

Tauri 2 + Svelte 5 + TypeScript + Vite 实现，macOS 与 Windows 共用一套代码。

## 特点

- **手机比例的窗口**：默认 390×844（iPhone 14 的尺寸），可缩放但始终保持这个比例。
- **立体环**：环有厚度，彩色色块像凸起的管子压在灰色底槽上；没分配的时间是灰色的，一眼就能和已分配的区分开。
- **流行色配色**：12 种颜色按名字取——蒂芙尼蓝、奶油黄、薰衣草紫、鼠尾草绿、干枯玫瑰、雾霾蓝、焦糖、薄荷绿、莓果粉、橄榄绿、珊瑚橘、可可。每个事项自动分到这一天还没用过的颜色，互不重复。
- **浅色 / 深色**：右上角三档切换，也可以跟随系统。

## 规则

- 同一天所有事项合计不能超过 24 小时；超出时不保存，并提示还剩多少可分配。
- 时长必须大于 0，名称不能为空。
- 可以手动改颜色，但已被其他事项占用的颜色不能选；事项超过 12 个、颜色用完时才会重复。

## 数据

数据只存本机，是一个 JSON 文件：

- macOS：`~/Library/Application Support/24hours/data.json`
- Windows：`%APPDATA%\24hours\data.json`

结构是 `{ "version": 1, "theme": "system", "days": { "2026-11-26": [ { "id": "…", "name": "睡觉", "color": "#12B5B0", "minutes": 480 } ] } }`。界面底部的「数据文件」会用系统默认程序打开它。文件损坏时，应用会把它挪到 `data.json.corrupt` 后用空数据启动，原内容不会被覆盖。

## 开发

```bash
pnpm install      # 装依赖
pnpm tauri dev    # 桌面 dev（热重载）
pnpm check        # svelte-check 类型检查
pnpm build:tauri  # 打包（macOS 产出 .app 与 .dmg，Windows 产出安装包）
```

Rust 单元测试：`cargo test --manifest-path src-tauri/Cargo.toml`。

> 目前只在 macOS 上验证过，Windows 版能编译出安装包但尚未实测，待办见 [todo.md](todo.md)。

开发规范见 [AGENTS.md](AGENTS.md)。
