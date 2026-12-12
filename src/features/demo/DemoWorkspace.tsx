import { useEffect, useRef, useState } from "react";
import { Bell, Info, Terminal } from "lucide-react";
import { APP_META } from "../../app.meta";
import { api, isTauriRuntime } from "../../api/tauri";
import { ModalShell, detectIsMacOS, formatError, useToastStore } from "../../shell";
import { useAppStore } from "../../store/useAppStore";

export function DemoWorkspace() {
  const isMac = detectIsMacOS();
  const runtimeSummary = useAppStore((s) => s.runtimeSummary);
  const themeMode = useAppStore((s) => s.themeMode);
  const resolvedTheme = useAppStore((s) => s.resolvedTheme);
  const setAboutOpen = useAppStore((s) => s.setAboutOpen);
  const demoModalOpen = useAppStore((s) => s.demoModalOpen);
  const setDemoModalOpen = useAppStore((s) => s.setDemoModalOpen);
  const pushToast = useToastStore((s) => s.pushToast);

  const [pingInput, setPingInput] = useState("Hello Swiss Shell");
  const [pingOutput, setPingOutput] = useState<string | null>(null);
  const [submitting, setSubmitting] = useState(false);
  const pingReqIdRef = useRef(0);

  useEffect(() => {
    if (!demoModalOpen) {
      pingReqIdRef.current += 1;
      setSubmitting(false);
    }
  }, [demoModalOpen]);

  useEffect(() => {
    return () => {
      pingReqIdRef.current += 1;
    };
  }, []);

  const handlePing = async () => {
    if (submitting) return;
    if (!isTauriRuntime()) {
      pushToast("info", "当前处于浏览器预览模式（未挂载 Tauri 后端）");
      return;
    }
    const reqId = ++pingReqIdRef.current;
    setSubmitting(true);
    try {
      const res = await api.pingDemo(pingInput);
      if (pingReqIdRef.current !== reqId) return;
      setPingOutput(res);
      pushToast("success", res);
    } catch (err) {
      if (pingReqIdRef.current !== reqId) return;
      pushToast("error", formatError(err, "IPC 调用失败").message);
    } finally {
      if (pingReqIdRef.current === reqId) {
        setSubmitting(false);
      }
    }
  };

  return (
    <main className="flex-1 min-h-0 overflow-y-auto flex items-center justify-center p-8 bg-[var(--swiss-bg)]">
      <div className="w-[clamp(560px,56vw,820px)] max-w-full border border-[var(--swiss-rule)] rounded-[4px] overflow-hidden bg-[var(--swiss-bg)]">
        {/* Top Masthead Strip */}
        <div className="px-7 py-3.5 border-b border-[var(--swiss-rule)] bg-[var(--swiss-surface)] flex items-center justify-between text-[11.5px] font-mono text-[var(--swiss-ink-secondary)]">
          <div className="flex items-center gap-2.5">
            <span
              className="inline-block w-2 h-2 rounded-full"
              style={{ backgroundColor: "var(--brand-signal)" }}
            />
            <span className="tracking-widest uppercase">
              {APP_META.brandWord} / {APP_META.code} · TAURI V2 STARTER
            </span>
          </div>
          <span className="tabular-nums">
            v{runtimeSummary?.version ?? APP_META.version} ·{" "}
            {themeMode === "system"
              ? `SYSTEM (${resolvedTheme.toUpperCase()})`
              : themeMode.toUpperCase()}
          </span>
        </div>

        {/* Hero Action Area */}
        <div className="px-10 py-10 border-b border-[var(--swiss-rule)] space-y-6">
          <div className="space-y-2">
            <h1 className="text-[40px] font-semibold tracking-[-0.035em] leading-none text-[var(--swiss-ink)]">
              {APP_META.name}
            </h1>
            <p className="text-[13.5px] text-[var(--swiss-ink-secondary)] max-w-[540px]">
              固定桌面壳层模板（<code className="font-mono text-xs">src/shell/</code> +{" "}
              <code className="font-mono text-xs">src-tauri/src/shell/</code>
              ），新项目请参照根目录{" "}
              <code className="font-mono text-xs">TEMPLATE_CHECKLIST.md</code> 完成初始化。
            </p>
          </div>

          <div className="flex flex-wrap items-center gap-2.5">
            <button
              type="button"
              onClick={() => setDemoModalOpen(true)}
              data-tooltip="演示 ModalShell 通用容器"
              className="swiss-btn-primary inline-flex items-center gap-2 h-9 px-4 text-[13px] font-medium cursor-pointer"
            >
              <Terminal className="w-3.5 h-3.5" />
              <span>IPC 与弹窗示例</span>
            </button>

            <button
              type="button"
              onClick={() => pushToast("info", "Toast 提示：右下角 4px 圆角 + 瑞士曲线入场")}
              data-tooltip="触发右下角 Toast"
              className="swiss-btn-secondary inline-flex items-center gap-2 h-9 px-4 text-[13px] font-medium cursor-pointer"
            >
              <Bell className="w-3.5 h-3.5" />
              <span>测试 Toast</span>
            </button>

            <button
              type="button"
              onClick={() => setAboutOpen(true)}
              data-tooltip="打开统一 Colophon 弹窗"
              className="swiss-btn-secondary inline-flex items-center gap-2 h-9 px-4 text-[13px] font-medium cursor-pointer"
            >
              <Info className="w-3.5 h-3.5" />
              <span>Colophon</span>
            </button>
          </div>

          <div className="flex items-center gap-2 text-xs text-[var(--swiss-ink-muted)] select-none">
            <span>按</span>
            <kbd className="swiss-kbd">{isMac ? "⌘K" : "Ctrl+K"}</kbd>
            <span>唤起全局命令面板</span>
          </div>
        </div>

        {/* Footer Runtime Strip */}
        <div className="px-7 py-3.5 bg-[var(--swiss-surface)] flex flex-wrap items-center justify-between gap-3 text-xs">
          <span className="swiss-mono-label shrink-0">RUNTIME</span>
          <span className="font-mono text-[11.5px] text-[var(--swiss-ink-secondary)] truncate max-w-[520px] select-text">
            {runtimeSummary
              ? `${runtimeSummary.platform} · ${runtimeSummary.configPath}`
              : "Browser Preview Mode (run `pnpm tauri:dev` for native Rust shell)"}
          </span>
        </div>
      </div>

      {/* ModalShell Demo */}
      <ModalShell
        open={demoModalOpen}
        onClose={() => setDemoModalOpen(false)}
        eyebrow="IPC · DEMO"
        maxWidthClassName="max-w-[460px]"
      >
        <form
          onSubmit={(e) => {
            e.preventDefault();
            void handlePing();
          }}
          className="p-5 space-y-4"
        >
          <div className="space-y-1.5">
            <label htmlFor="demo-ping-input" className="swiss-mono-label block">
              RUST IPC ECHO TEST
            </label>
            <input
              id="demo-ping-input"
              type="text"
              value={pingInput}
              onChange={(e) => setPingInput(e.target.value)}
              disabled={submitting}
              placeholder="输入任意非空文本测试 Tauri Command（留空可测试错误协议）"
              className="swiss-field w-full h-9 px-3 text-[13px] disabled:opacity-60"
            />
          </div>

          {pingOutput && (
            <div className="p-3 rounded-[4px] border border-[var(--swiss-rule)] bg-[var(--swiss-surface)] font-mono text-xs text-[var(--swiss-ink)] select-text">
              {pingOutput}
            </div>
          )}

          <div className="flex justify-end gap-2">
            <button
              type="button"
              onClick={() => setDemoModalOpen(false)}
              className="swiss-btn-secondary h-8 px-3.5 text-xs font-medium cursor-pointer"
            >
              关闭
            </button>
            <button
              type="submit"
              disabled={submitting}
              className="swiss-btn-primary h-8 px-3.5 text-xs font-medium cursor-pointer disabled:opacity-60 disabled:cursor-not-allowed"
            >
              {submitting ? "调用中…" : "调用 Rust Command"}
            </button>
          </div>
        </form>
      </ModalShell>
    </main>
  );
}
