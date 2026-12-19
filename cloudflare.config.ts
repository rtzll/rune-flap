import { defineConfig } from "cf/config";

export default defineConfig({
  worker: {
    name: "rune-flap",
    compatibilityDate: "2026-12-16",
    domains: ["flap.christianrotzoll.com"],
    workersDev: false,
    previewUrls: false,
    observability: {
      enabled: true,
      traces: { enabled: true, headSamplingRate: 0.01 },
    },
  },
});
