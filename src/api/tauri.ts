import { invokeTyped, isTauriRuntime, type ThemeMode } from "../shell";
import type { AppConfig, RuntimeSummary } from "../types";

export const api = {
  getConfig: () => invokeTyped<AppConfig>("get_app_config"),
  setTheme: (theme: ThemeMode) => invokeTyped<AppConfig>("set_theme", { theme }),
  getRuntimeSummary: () => invokeTyped<RuntimeSummary>("get_runtime_summary"),
  pingDemo: (message: string) => invokeTyped<string>("ping_demo", { message }),
};

export { isTauriRuntime };
