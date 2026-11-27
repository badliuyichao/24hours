// preview.html 的入口：先装 IPC mock，再走正式的 main.ts。
// ES module 的静态 import 会整体提升，mock 必须在组件模块求值前装好，
// 所以 main.ts 用动态 import（返回 promise，不必 await：挂载顺序已由本文件保证）。
import { installTauriPreviewMock } from "./devMock";
installTauriPreviewMock();
void import("./main");
