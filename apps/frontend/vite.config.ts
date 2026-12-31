import react from "@vitejs/plugin-react";
import { defineConfig } from "vitest/config";

export default defineConfig({
  plugins: [react()],
  // Rust 오류가 화면 로그에 밀려 사라지지 않게 한다.
  clearScreen: false,
  // apps/tauri/tauri.conf.json의 devUrl과 같은 포트여야 한다.
  server: { port: 1420, strictPort: true },
  test: { environment: "jsdom" },
});
