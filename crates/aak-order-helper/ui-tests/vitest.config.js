import { defineConfig } from "vitest/config";

export default defineConfig({
  test: {
    environment: "jsdom",
    include: ["main.test.js"],
    restoreMocks: true
  }
});
