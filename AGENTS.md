# 24hours — 一天的 24 小时环

用一个环看一天被什么占用：上面是 24 小时的立体环，下面添加事项（名称 + 时长），每个事项按比例占一段弧。每天一份，可回看。
窗口是 iPhone 的比例（390×844）。Tauri 2 + Svelte 5 + TypeScript + Vite 跨平台实现。

> 本文件是项目开发规范的唯一来源。`CLAUDE.md` 仅负责引用本文件，
> 规则更新统一修改 `AGENTS.md`，不要在多个说明文件中重复维护。

## 开发规则

- **每次改动都要考虑多平台支持**。本项目面向 macOS 与 Windows，任何代码 / 脚本 / 配置改动都必须在两个平台上行为正确：
  - 路径不硬编码分隔符或绝对目录：Rust 侧一律走 `model::data_path()`，前端不碰文件。
  - 脚本命令在 `cmd.exe`（Win）与 `sh`（mac）都要能跑（`&&` 两者都支持；避免 bash-only 语法）。
  - 平台差异用 `#[cfg(target_os = ...)]`（Rust）或 `process.platform`（Node）显式分支。目前唯一的平台差异是 `lib.rs` 里 macOS 的标题栏高度常量，**尽量不要再加**——这是以后接鸿蒙最省事的前提。
  - 本机无法验证的平台（如本机为 mac 时改了 Windows 相关逻辑），在提交说明里标注「未在某平台实测」，并记一条到 `todo.md`。
- **逻辑放 Rust，前端只渲染**：环的规则（合计不超过 24 小时、时长大于 0、名称非空、沿用哪一天、颜色分配）全部在 `src-tauri/src/model.rs`，并有单元测试覆盖。外观偏好也存在 Rust。前端不要重复实现这些规则，只做输入框的基本检查和错误展示。
- **界面按 390×844 设计，不做响应式重排**：不要用 `vw` / `vh` 或媒体查询适配屏幕。窗口大小变化时由 `App.svelte` 把整块界面等比缩放（`.screen` 固定 390×844，`transform: scale()`），所以组件里可以放心用固定的 px。
- **玻璃效果的实现约定**（见「外观」）：面板统一用 `app.css` 的 `.glass` 类；立体环是 `Ring24.svelte` 里用 SVG 手绘的。不要在 SVG 元素上用 `backdrop-filter`（WebKit 不支持），也不要把 `mask` 和 `backdrop-filter` 叠在同一个元素上（各引擎行为不一致）——需要异形的玻璃就用 SVG 裁剪 + 模糊来画。
- **每次改动都要维护版本号**：升 `package.json` 的 `version`（见「版本管理」）。

## TODO 清单（todo.md）

无法在本机立即确认的事项（如 Windows 实测），或改动产生的后续待办，记录在仓库根目录的 `todo.md`。

**格式约定**：

- 用 Markdown 任务列表：`- [ ]` 未完成、`- [x]` 已完成（完成后改标记并注明日期）。
- 分组：「🔬 无法在本机确认」（需对应平台验证）、「🧹 其他待办」（非阻塞）。
- 每项写清三段：**背景**（为什么产生）、**验证/操作方法**（怎么做）、**完成判据**（怎样算完成）。

**维护**：完成一项就把 `[ ]` 改 `[x]` 并补日期；不要长期保留过时条目。

## 技术栈

- **前端**：Svelte 5（runes）+ TypeScript + Vite 6，目标 `es2021`。纯 Svelte，无路由、无 UI 库、无图表库；环用 SVG 画（`Ring24.svelte`）。
- **后端**：Rust + Tauri 2，零插件。依赖只有 `serde` / `serde_json` / `dirs` / `open`。
- **存储**：用户配置目录下的单个 JSON 文件（`24hours/data.json`），按日期键存放每天的列表，外加外观偏好：

  ```json
  { "version": 1, "theme": "system", "days": { "2026-11-26": [ { "id": "…", "name": "睡觉", "color": "#12B5B0", "minutes": 480 } ] } }
  ```

  - macOS：`~/Library/Application Support/24hours/data.json`；Windows：`%APPDATA%\24hours\data.json`。
  - 写入是临时文件 + 改名（原子替换）。文件损坏时挪到 `data.json.corrupt` 再用空数据启动，原内容不覆盖。
  - 日期键 `YYYY-MM-DD` 由前端按本地时区生成，Rust 校验格式。
- **命令**（`commands.rs`，共七个）：`get_day` / `save_day`（某一天的事项）、`get_theme` / `save_theme` / `system_theme`（外观）、`adjust_window_height`（拖拽缩放后把窗口拉回比例）、`open_data_file`。

## 核心规则（改之前先看）

- **环**：整圈 = 24 小时 = 1440 分钟，从 12 点方向顺时针，按列表顺序排；没分配的时间是灰色底槽，和彩色的色块区分开。占 2 小时以上的弧才在外侧标名称。
- **一天的事务规则**（`model.rs::normalize_items`）：名称非空且不超过 40 个字；时长大于 0 且不超过 24 小时；合计不超过 24 小时，超出时的提示写明还剩多少；空 / 重复的 id 自动补生成。
- **沿用之前最近一天**（`model.rs::day_view`）：这一天没有自己的数据时，带出之前最近一个**非空**的日子，`persisted=false`、`copiedFrom=来源日期`。只是展示，不写入；用户改动后才通过 `save_day` 保存为这一天的数据。用户主动清空并保存的日子算「有数据」，保持为空。
- **保存方式**：前端每次改动都把**整天的列表**整体交给 `save_day`（克隆 → 校验 → 落盘 → 替换内存）。落盘失败时内存不变。保存期间所有改动按钮禁用，避免两次改动互相覆盖。
- **颜色**（`model.rs::PALETTE` / `assign_colors`）：调色板固定 12 色，每色带名字，走现在流行的色系（蒂芙尼蓝、奶油黄、薰衣草紫……），**不用标准色**。
  - **唯一的一份在 Rust**，随 `DayView.palette`（`[{ name, color }]`）下发给前端的选择器，前端不要自己再定义一份。
  - **顺序有讲究**：自动配色按这个顺序取，列表里挨着的两件事拿到的就是相邻的两项，所以相邻两项的色相和明度都要差得开。
  - 提交时 `color` 留空 = 自动，取调色板里这一天还没用过的第一个颜色；填了就保住（`#RRGGBB`，统一转大写）。
  - 与前面事项撞色的，同样换成一个没用过的颜色——所以同一天里颜色不重复。
  - 事项超过 12 个、调色板用完时才允许重复：取用得最少的颜色，并避开环上相邻的两段（环是闭合的，最后一项挨着第一段）。
  - 前端只负责两件事：添加行默认发空串（界面上是彩虹色的「自动」）；选择器把已被其他事项占用的颜色禁用（调色板用完后放开）。**不要在前端算「下一个该用哪个颜色」**——0.1.0 就是因为前端记了一个「用户手动选过」的状态，导致手动选色之后每一件事都撞色。
  - 启动时 `lib.rs` 调 `Data::migrate_colors`（有改动才落盘）：旧版本存下的标准色（`LEGACY_PALETTE`）视为自动、换成新调色板；其余撞色的改掉。以后再换调色板，把旧的颜色值加进 `LEGACY_PALETTE` 就会自动迁移。
- **窗口比例**：网页可用区域 宽 : 高 = 390 : 844（iPhone 14）。
  - 启动时的尺寸由 `lib.rs::size_for_screen` 定（屏幕可用高度放不下就等比缩小）。
  - 用户拖拽缩放时的比例由**前端**把关（`windowShape.ts::enforcePhoneRatio`）：算出高度差多少，调 `adjust_window_height` 让后端补回来；补完会再来一次 resize，差值为 0 就停。后端不要自己去算比例，原因见下。
  - ⚠️ 在 macOS 上，Tauri 的 `inner_size()` / `outer_size()` / `bounds()` 返回的都是**整个窗口的高度**（含标题栏那一条），`set_size` 设的也是它——后端拿不到网页真正可用的高度。所以启动时要加上标题栏高度（`lib.rs::CHROME_HEIGHT`，macOS 28，Windows 0），之后靠前端量。0.2.0 就栽在这里：配置写 844，网页实际只有 817，界面上多出两条边。
  - 窗口位置交给 `tauri.conf.json` 的 `center: true`。**不要在 setup 里再调 `window.center()`**：窗口还没显示时它算出来的位置不可靠，0.2.0 试过一次直接把窗口放到了屏幕外面。
  - `tauri.conf.json` 里 min / max 尺寸在 macOS 上同样含标题栏，所以 `maxHeight` 比「480 宽对应的高度」大一些；改比例时要一起改。
- **外观**（`stores/theme.svelte.ts`）：三档——浅色 / 跟随系统 / 深色，偏好存 data.json 的 `theme`（`system` / `light` / `dark`，非法值回到 `system`）。
  - 样式全部靠 `<html data-theme="light|dark">` 切换（`app.css` 里两套 CSS 变量）。
  - 窗口主题同步设置（`setTheme`），原生标题栏跟着内容变。「跟随系统」时先把窗口主题放回系统，再用 `system_theme` 问后端当前外观——直接读 `prefers-color-scheme` 会在刚从手动切回系统时读到旧值。
  - `index.html` 里有一段启动脚本：先按 `localStorage` 里的缓存（或系统外观）贴上 `data-theme`，等后端返回再校正，避免启动时闪一下别的颜色。缓存只是启动用的，后端才是真相源。

## 外观实现

- **背景**：`.aurora`（`app.css`）是几团柔和的颜色，玻璃面板从里面透出色彩。深浅色各一套 `--blob-*`。
- **玻璃面板**：`.glass` 类 = 背景模糊 + 提饱和、斜向的乳白 / 烟灰渐变、顶边内侧高光、柔和投影；`::before` 是一圈「高光边」（左上亮、右下暗）。同时写了 `-webkit-` 前缀，macOS 14 的 WKWebView 需要它。
- **立体环**（`Ring24.svelte`，纯 SVG，画在 330×300 的框里）。它是一个略扁的椭圆环（竖向压到 86%，`SQUASH`），像从斜上方看一个有厚度的环：
  - **灰色底槽**（没分配的时间）：整圈的环形路径（`fullRing`，外圈和内圈同向，要配合 `fill-rule="evenodd"`），比色块窄一圈。颜色是中性灰（`trackBase`，深浅色各一个），和彩色的色块拉开。截面是「两条边暗、中间略亮」的管子。
  - **彩色色块**（已分配）：每段三条路径——
    - 上表面 `facePath`（外弧顺时针、内弧逆时针围成），填**径向**渐变（每段一个 `radialGradient`，用 `gradientTransform` 跟着椭圆压扁）：两条边暗、靠外约 1/3 处最亮，像一根鼓起来的管子。
    - 外侧壁 `wallPath`：外沿的弧和它向下平移 `DEPTH` 围成的带子，**只在下半圈**露出来；颜色更深，越往下越暗。
    - 内侧壁：同理画在内沿，**只在上半圈**、透过中间的孔才看得见。
    - 上表面再叠一层竖向的光照（上方受光、下方背光，`ring-light`）和一圈描边（`ring-edge`）。
  - 侧壁先画、上表面后画。色块之间留一条缝（`GAP`，按中线弧长算），侧壁跟着一起留。
  - 角度约定：0 在 12 点方向，顺时针增加；`pt(a, rx, ry)` 把角度换算成椭圆上的点。
  - 圆心是一小片椭圆形的 `.glass`（比孔小一圈，上方留出内壁）。它的位置写死成环心的坐标（`165, 146`），改几何时要一起改。
  - 外侧标注只给 2 小时以上的弧。斜方向上文字是斜着顶到环的，所以离外沿的距离随角度变（`labelPad`）；下半圈的标注还要让开侧壁。
  - 深浅色只影响光照的强弱和底槽的灰度，色块的颜色是事项自己的。

## 目录结构

```
src/                         前端
  App.svelte                 主壳：390×844 的画布（整体缩放）+ 日期栏 + 环 + 添加行 + 列表 + 合计
  components/
    Ring24.svelte            24 小时玻璃环（SVG）
    AddItem.svelte           添加卡片（名称 / 小时 / 分钟 / 颜色 / 还能分多少）
    ItemList.svelte          当日列表：点一行进入编辑（改时长、选色、上移下移、删除）
    ColorPicker.svelte       调色板选色（含「自动」）
    ThemeToggle.svelte       浅色 / 跟随系统 / 深色
  stores/day.svelte.ts       选中日期与当日事项（加载 / 保存）
  stores/theme.svelte.ts     外观偏好
  api.ts                     封装 Tauri IPC
  types.ts                   与 Rust serde 结构对应的类型
  time.ts                    分钟 ↔ 文字、日期键
  color.ts                   颜色明暗（给弧做渐变）
  id.ts                      事项 id 生成
  windowShape.ts             窗口保持 iPhone 比例（拖拽缩放后由前端量差值、让后端补）
src-tauri/
  src/
    lib.rs                   入口：加载数据、升级颜色、按屏幕定窗口尺寸、注册命令
    commands.rs              七个命令
    model.rs                 数据模型、校验、沿用逻辑、调色板与颜色分配、外观偏好、读写（含单元测试）
  tauri.conf.json            Tauri 配置（窗口、bundle、identifier）
  capabilities/default.json  窗口能力（含 set-theme）
  icons/source.svg           图标源文件；改完跑 `pnpm tauri icon src-tauri/icons/source.svg`
scripts/
  sync-version.mjs           版本号同步（package.json → tauri.conf.json + Cargo.toml）
```

## 常用命令

```bash
pnpm install                                     # 装依赖
pnpm dev                                         # 前端 dev（仅 web，端口 1420；没有 Tauri IPC，只能看布局）
pnpm tauri dev                                   # 桌面 dev（热重载）
pnpm check                                       # svelte-check 类型检查
cargo test --manifest-path src-tauri/Cargo.toml  # Rust 单元测试
pnpm build:tauri                                 # 打包
pnpm sync-version                                # 手动同步版本号
```

查 cargo 的退出码时不要接 `| tail`（管道会吞掉退出码）：先重定向到文件再 `echo $?`。

## 构建与打包

`pnpm build:tauri` 产物：

- macOS：`src-tauri/target/release/bundle/macos/24hours.app` 与 `bundle/dmg/24hours_<ver>_<架构>.dmg`（Intel 机器上是 `x64`，Apple Silicon 上是 `aarch64`；要出一个两种芯片都能跑的包，用 `pnpm tauri build --target universal-apple-darwin`）
- Windows：NSIS 安装包与 MSI（WiX 语系为 `zh-CN`）

### 构建环境前提

- **macOS**：Xcode Command Line Tools（clang）。
- **Windows**（沿用 aistatus 的经验，本项目未实测，见 `todo.md`）：
  - 必须用 MSVC 工具链 `stable-x86_64-pc-windows-msvc`；gnu 工具链下 `cdylib` 导出符号数会撞 GNU ld 上限，且 WebView2 加载器是动态链接的，单独分发 exe 会报找不到 `WebView2Loader.dll`。
  - 需要 Visual Studio Build Tools（`link.exe`）。
  - cargo 必须在 PATH。

### 打包注意

- `productName` 是 `24hours`。内部包名（`package.json` 的 `name`、Cargo 的 `[package] name`）用 `hours24`，因为部分工具链不接受以数字开头的名字。
- bundle identifier 不要以 `.app` 结尾。当前：`com.hours24.desktop`。
- pnpm 需在 `pnpm-workspace.yaml` 授权 esbuild（`onlyBuiltDependencies`），否则 `pnpm install` 可能失败。

## 分支与提交

- 远程：`git@github.com:badliuyichao/24hours.git`（origin）。
- 日常开发在 `develop` 分支（2026-11-26 首次推送，基于 `main` 的初始提交）。往 `main` 合并前先确认。
- 提交说明用中文，写清楚改了什么、为什么。

## 版本管理

**单一真相源 = `package.json` 的 `version`**，勿单独改 `tauri.conf.json` 或 `Cargo.toml`。

**每次改动都要维护版本号（硬性规则）**：任何代码 / 行为改动——新功能、缺陷修复、UI / 文案调整、依赖或构建变更——都必须在**同一提交**里升 `package.json` 的 `version`。升档约定：新功能 / 行为变化 +0.1.0（如 0.1.0 → 0.2.0），缺陷修复 / 文案微调 +0.0.1（如 0.1.0 → 0.1.1）；纯文档（本文件 / README / todo.md）与 CI 调整不升版本。`pnpm build:tauri` 会先跑 `sync-version` 把版本同步到 `tauri.conf.json` + `Cargo.toml`（产物文件名、应用里的版本号随之更新），`Cargo.lock` 的版本行随之更新、一并提交。

> ⚠️ 同步必须在 `tauri build` **启动之前**跑完。打包工具一启动就读入 `tauri.conf.json`，挂在 `beforeBuildCommand` 里再同步已经晚了——结果是二进制是新版本、应用信息（Info.plist）和安装包文件名却还是旧的（0.1.1 打包时踩到）。所以直接跑 `pnpm tauri build` 而跳过同步是不可靠的，一律用 `pnpm build:tauri`。

## 运行时行为

- 手机形状的窗口：默认 390×844，可拖拽缩放但始终保持 iPhone 的比例；屏幕不够高时启动就等比缩小。关闭窗口即退出，不常驻托盘、没有后台任务。
- 默认打开今天。日期栏可前后切换、直接选日期、不在今天时出现「今天」按钮。
- 悬停环上的弧或列表里的行会互相高亮；点弧、或点列表里的任意一行，进入该行的编辑状态（Esc 取消）。
- 新的一天先展示「沿用」的内容并标注来源日期，改动后才保存为这一天的数据。
- 右上角切换浅色 / 跟随系统 / 深色，标题栏跟着变；偏好会保存。
