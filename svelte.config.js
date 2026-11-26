// 纯 Svelte + Vite（非 SvelteKit）。单窗口应用，不需要路由/SSR/adapter。
import { vitePreprocess } from "@sveltejs/vite-plugin-svelte";

export default {
  preprocess: vitePreprocess(),
};
