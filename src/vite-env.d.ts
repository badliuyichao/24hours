/// <reference types="svelte" />
/// <reference types="vite/client" />

// 构建时注入的版本标识（见 vite.config.js 的 define），运行时为字符串常量。
declare const __APP_VERSION__: string;
declare const __BUILD_TIME__: string;
declare const __GIT_HASH__: string;
