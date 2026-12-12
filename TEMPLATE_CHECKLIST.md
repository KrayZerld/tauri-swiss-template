# 新建项目实例化检查清单（`TEMPLATE_CHECKLIST`）

复制 `tauri-swiss-template` 到新项目目录（例如 `Nova05/`）后，按以下顺序逐项替换，即可在几分钟内得到完整对齐瑞士极简套件规范的 Tauri V2 工程。

---

## 1. 确定产品身份卡（先查重，避免撞号撞色）

查阅 `C:\Users\Kray7erld\.gemini\config\skills\tauri-v2-ui-design\SKILL.md` 已分配编号与信号色：

- **产品名称**：`4字母 + 2位唯一编号`（例如 `Nova05`）
- **顶栏锁标**：`NOVA / 05`
- **开发端口**：`14XX`（跟随编号，如 `05` → `1405`，HMR → `1406`）
- **品牌信号色 (`--brand-signal`)**：与已有色标拉开色相距，同时准备 Light / Dark 两档 WCAG AA 强调色
- **画布模式 (`surfacePreset`)**：双态中性纸白/深炭（`"dual"`）或暗房专享（`"darkroom"`）

---

## 2. 配置文件与身份信息替换

- [ ] **`src/app.meta.ts`**：修改 `name`、`brandWord`、`code`、`subtitle`、`surfacePreset`
- [ ] **`src/shell/styles/tokens.css`**：替换 `:root` 与 `:root[data-theme="dark"]` 顶部的 `--brand-signal`、`--swiss-accent`、`--swiss-accent-ink`、`--swiss-accent-soft`、`--swiss-accent-border`
- [ ] **`index.html`**：将 `<title>Demo00</title>` 改为新项目名；若为 `"darkroom"` 模式，将 `<html data-theme="light">` 改为 `data-theme="dark" data-surface="darkroom"`
- [ ] **`package.json`**：将 `"name": "demo00"` 改为小写新项目名（如 `"nova05"`），确认 `"version": "0.1.0"`
- [ ] **`vite.config.ts`**：将 `server.port` 改为 `14XX`，`server.hmr.port` 改为 `14XX + 1`
- [ ] **`src-tauri/tauri.conf.json`**（以及按需同步 **`src-tauri/tauri.macos.conf.json`** 中的窗口标题/尺寸）：
  - `productName` → `"Nova05"`
  - `identifier` → `"com.kray7erld.nova05"`
  - `build.devUrl` → `"http://localhost:14XX"`
  - `app.windows[0].title` → `"Nova05"`（按需调整默认宽高与 `dragDropEnabled`）
  - `app.security.csp` → 保持最小权限，仅按需追加自定义协议（如 `img-src` / `worker-src blob:`）
- [ ] **`src-tauri/Cargo.toml`**：
  - `[package].name` → `"nova05"`、`description` → 新项目描述
  - `[[bin]].name` → `"Nova05"`
  - `[lib].name` → `"nova05_lib"`
- [ ] **`src-tauri/src/main.rs`**：将 `demo00_lib::run()` 改为 `<app>_lib::run()`
- [ ] **`src-tauri/src/lib.rs`**：更新 `TRAY_SPEC`（`tray_id`、`tooltip`、`theme_thread_name`；窗口标题、尺寸与 `dragDropEnabled` 自动复用 `tauri.conf.json`）及 fallback 目录名 `"demo00"`

---

## 3. 生成专属编号图标与自适应托盘图

使用 `tauri-v2-ui-design` 流水线替换 `src-tauri/icons/` 下的 `DEMO / 00` 占位图：

```powershell
# 1. 生成主图标 PNG 与双态无框托盘图（务必带 -STA）
powershell -STA -ExecutionPolicy Bypass -File "C:\Users\Kray7erld\.gemini\config\skills\tauri-v2-ui-design\scripts\generate_suite_icons.ps1" `
  -Number "XX" -DotHex "#YOURHEX" -OutDir ".\src-tauri\icons" -TmpDir ".\tmp_icons" -WithTray

# 2. 打包多尺寸 icon.ico 并清理临时目录
node "C:\Users\Kray7erld\.gemini\config\skills\tauri-v2-ui-design\scripts\pack_icons.mjs" `
  --src ".\tmp_icons" --out ".\src-tauri\icons"
Remove-Item -Recurse -Force ".\tmp_icons"
```

- [ ] 肉眼检视 `src-tauri/icons/128x128.png` 与 `tray-light.png` / `tray-dark.png`，确认数字无粘连、信号圆点位置平衡。

---

## 4. 按项目形态裁剪可选能力

### 情况 A：不需要常驻系统托盘的轻量会话型应用（如 Grid21）
- [ ] 删除 `src-tauri/src/shell/tray.rs`、`src-tauri/src/shell/taskbar_theme.rs` 与 `src-tauri/icons/tray-*.png`
- [ ] 在 `src-tauri/src/shell/mod.rs` 中移除 `pub mod taskbar_theme;` 与 `pub mod tray;`
- [ ] 在 `src-tauri/Cargo.toml` 中移除 `[target.'cfg(not(any(target_os = "android", target_os = "ios")))'.dependencies]` 下的 `tray-icon` 与 `tauri-plugin-single-instance`（并按需精简 `tauri` 的 `image-png` feature）
- [ ] 在 `src-tauri/src/lib.rs` 中移除 `setup_tray`、`attach_headless_close_handler`、`single_instance` 插件与 `RunEvent::ExitRequested` 拦截（改由窗口关闭直接退出）
- [ ] 在顶栏调用 `<WindowControls closeTooltip="关闭" />`

### 情况 B：需要文件对话框、便携同目录配置或其他 Tauri 插件
- [ ] 按需安装插件（例如 `@tauri-apps/plugin-dialog` + `tauri-plugin-dialog`），并在 `src-tauri/capabilities/default.json` 中显式追加最小权限
- [ ] 若项目要求配置文件紧跟便携 `.exe` 同目录（如 Glyp14），只需在 `lib.rs` 中把传给 `ConfigStore::load_from_dir(...)` 的路径由 `app_data_dir` 替换为 `<exe_dir>` 即可

---

## 5. 替换示例业务并运行首次自检

- [ ] 删除或改造 `src/features/demo/`、`src-tauri/src/domain/mod.rs` 中的 `ping_demo` 示例，开始编写本项目业务域
- [ ] 更新项目根目录 `README.md`（可按 `tauri-v2-readme` 技能生成标准化中文文档）
- [ ] 安装依赖并执行全量自检：

```powershell
pnpm install
pnpm type-check
pnpm test
pnpm build
cargo check --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml
```

- [ ] 新编号与信号色确认无误后，记得同步登记到 `tauri-v2-ui-design` 技能色板表中，避免后续项目撞号！
