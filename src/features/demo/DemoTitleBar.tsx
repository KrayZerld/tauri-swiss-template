import {
  BrandLockup,
  ThemeToggleButton,
  WindowControls,
  useNativeTrafficLights,
  useWindowDrag,
} from "../../shell";
import { useAppStore } from "../../store/useAppStore";

export function DemoTitleBar() {
  const hasNativeTrafficLights = useNativeTrafficLights();
  const handleDragMouseDown = useWindowDrag();
  const themeMode = useAppStore((s) => s.themeMode);
  const resolvedTheme = useAppStore((s) => s.resolvedTheme);
  const setThemeMode = useAppStore((s) => s.setThemeMode);
  const setAboutOpen = useAppStore((s) => s.setAboutOpen);

  return (
    <header
      onMouseDown={handleDragMouseDown}
      className="shrink-0 h-9 border-b border-[var(--swiss-rule)] bg-[var(--swiss-surface)] flex items-center justify-between select-none"
    >
      {/* Left: Unified NAME / XX Lockup */}
      <div
        className="flex items-center h-full min-w-0"
        style={{ paddingLeft: hasNativeTrafficLights ? "70px" : "0px" }}
      >
        <BrandLockup
          onClick={() => setAboutOpen(true)}
          className="border-r border-[var(--swiss-rule)]"
        />
        <div className="px-3 flex items-center gap-2 min-w-0">
          <span className="swiss-mono-label truncate">SWISS TEMPLATE SHOWCASE</span>
        </div>
      </div>

      {/* Center: Dedicated Drag Spacer */}
      <div className="flex-1 h-full min-w-[24px]" />

      {/* Right: 3-State Theme Cycle + Flush-Right Window Controls */}
      <div className="flex items-center h-full shrink-0">
        <ThemeToggleButton
          mode={themeMode}
          resolved={resolvedTheme}
          onChange={(next) => void setThemeMode(next)}
        />
        <WindowControls />
      </div>
    </header>
  );
}
