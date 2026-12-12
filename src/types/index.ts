import type { ThemeMode } from "../shell";

export interface AppConfig {
  theme: ThemeMode;
}

export interface RuntimeSummary {
  appName: string;
  version: string;
  configPath: string;
  platform: string;
}
