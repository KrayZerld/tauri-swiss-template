import { useEffect, useMemo } from "react";
import { Bell, Info, Monitor, Moon, Sun, Terminal } from "lucide-react";
import { APP_META } from "./app.meta";
import { DemoTitleBar } from "./features/demo/DemoTitleBar";
import { DemoWorkspace } from "./features/demo/DemoWorkspace";
import {
  ColophonModal,
  CommandPalette,
  ToastViewport,
  TooltipLayer,
  useThemeSync,
  useToastStore,
  type CommandPaletteItem,
} from "./shell";
import { useAppStore } from "./store/useAppStore";

export function App() {
  const themeMode = useAppStore((s) => s.themeMode);
  const resolvedTheme = useAppStore((s) => s.resolvedTheme);
  const commandPaletteOpen = useAppStore((s) => s.commandPaletteOpen);
  const aboutOpen = useAppStore((s) => s.aboutOpen);

  const bootstrap = useAppStore((s) => s.bootstrap);
  const setResolvedTheme = useAppStore((s) => s.setResolvedTheme);
  const setThemeMode = useAppStore((s) => s.setThemeMode);
  const setCommandPaletteOpen = useAppStore((s) => s.setCommandPaletteOpen);
  const setAboutOpen = useAppStore((s) => s.setAboutOpen);
  const setDemoModalOpen = useAppStore((s) => s.setDemoModalOpen);
  const pushToast = useToastStore((s) => s.pushToast);

  useThemeSync(themeMode, setResolvedTheme);

  useEffect(() => {
    void bootstrap();
  }, [bootstrap]);

  // Global keyboard shortcuts: Ctrl/Cmd+K for CommandPalette
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      const mod = e.ctrlKey || e.metaKey;
      if (
        mod &&
        !e.altKey &&
        !e.shiftKey &&
        !e.repeat &&
        !e.isComposing &&
        e.key.toLowerCase() === "k"
      ) {
        e.preventDefault();
        setCommandPaletteOpen(!useAppStore.getState().commandPaletteOpen);
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [setCommandPaletteOpen]);

  const commandItems = useMemo<CommandPaletteItem[]>(() => {
    const list: CommandPaletteItem[] = [
      {
        id: "open-demo-modal",
        group: "演示操作",
        label: "打开 IPC 与弹窗示例",
        sublabel: "验证 ModalShell 与 Rust Command 契约",
        icon: <Terminal className="w-3.5 h-3.5" />,
        run: () => setDemoModalOpen(true),
      },
      {
        id: "push-toast",
        group: "演示操作",
        label: "发送一条成功提示 Toast",
        icon: <Bell className="w-3.5 h-3.5" />,
        run: () => {
          pushToast("success", "已通过命令面板触发 Toast");
        },
      },
    ];

    if (APP_META.surfacePreset === "dual") {
      list.push(
        {
          id: "theme-system",
          group: "外观与窗口",
          label: "主题：跟随系统",
          sublabel:
            themeMode === "system"
              ? `当前启用（解析为${resolvedTheme === "dark" ? "深色" : "浅色"}）`
              : "自动同步操作系统浅色 / 深色偏好",
          keywords: "theme system auto 跟随系统",
          icon: <Monitor className="w-3.5 h-3.5" />,
          run: () => setThemeMode("system"),
        },
        {
          id: "theme-light",
          group: "外观与窗口",
          label: "主题：浅色模式",
          sublabel: themeMode === "light" ? "当前启用" : "固定中性纸白浅色画布",
          keywords: "theme light 浅色",
          icon: <Sun className="w-3.5 h-3.5" />,
          run: () => setThemeMode("light"),
        },
        {
          id: "theme-dark",
          group: "外观与窗口",
          label: "主题：深色模式",
          sublabel: themeMode === "dark" ? "当前启用" : "固定工业深炭暗色画布",
          keywords: "theme dark 深色 暗色",
          icon: <Moon className="w-3.5 h-3.5" />,
          run: () => setThemeMode("dark"),
        }
      );
    }

    list.push({
      id: "open-about",
      group: "关于",
      label: `关于 ${APP_META.name}（Colophon）`,
      keywords: "about colophon version",
      icon: <Info className="w-3.5 h-3.5" />,
      run: () => setAboutOpen(true),
    });

    return list;
  }, [pushToast, resolvedTheme, setAboutOpen, setDemoModalOpen, setThemeMode, themeMode]);

  return (
    <div className="w-screen h-screen flex flex-col overflow-hidden bg-[var(--swiss-bg)] text-[var(--swiss-ink)] border border-[var(--swiss-rule)]">
      <DemoTitleBar />
      <DemoWorkspace />

      <CommandPalette
        open={commandPaletteOpen}
        onClose={() => setCommandPaletteOpen(false)}
        items={commandItems}
      />
      <ColophonModal open={aboutOpen} onClose={() => setAboutOpen(false)} />
      <ToastViewport bottomClassName="bottom-4" />
      <TooltipLayer />
    </div>
  );
}

export default App;
