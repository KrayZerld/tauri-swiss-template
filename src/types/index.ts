import type { ThemeMode, UiScale } from "../shell";

export interface AppConfig {
  theme: ThemeMode;
  uiScale?: UiScale;
}

export interface RuntimeSummary {
  appName: string;
  version: string;
  configPath: string;
  platform: string;
}
