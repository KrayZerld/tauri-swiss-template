# 新建项目实例化检查清单（`TEMPLATE_CHECKLIST`）

复制 `tauri-swiss-template` 到新项目目录（例如 `Nova05/`）后，按以下顺序逐项替换，即可在几分钟内得到完整对齐瑞士极简套件规范的 Tauri V2 工程。

---

## 1. 确定产品身份卡（先查重，避免撞号撞色）

查阅 `C:\Users\Kray7erld\.agents\skills\tauri-v2-ui-design\SKILL.md` 已分配编号与信号色：

- **产品名称**：`4字母 + 2位唯一编号`（例如 `Nova05`）
- **顶栏锁标**：`NOVA / 05`
- **开发端口**：`14XX`（跟随编号，如 `05` → `1405`，HMR → `1406`）
- **品牌信号色 (`--brand-signal`)**：与已有色标拉开色相距，同时准备 Light / Dark 两档 WCAG AA 强调色
- **画布模式 (`surfacePreset`)**：双态中性纸白/深炭（`"dual"`）或暗房专享（`"darkroom"`）

---

## 2. 配置文件与身份信息替换

- [ ] **`src/app.meta.ts`**：修改 `name`、`brandWord`、`code`、`subtitle`、`surfacePreset`
- [ ] **`src/shell/styles/tokens.css`**：替换 `:root` 与 `:root[data-theme="dark"]` 顶部的 `--brand-signal`、`--swiss-accent`、`--swiss-accent-fill`（若深色高亮文字色直接作按钮底色对比度不足时单独调暗）、`--swiss-accent-ink`、`--swiss-accent-soft`、`--swiss-accent-border`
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
powershell -STA -ExecutionPolicy Bypass -File "C:\Users\Kray7erld\.agents\skills\tauri-v2-ui-design\scripts\generate_suite_icons.ps1" `
  -Number "XX" -DotHex "#YOURHEX" -OutDir ".\src-tauri\icons" -TmpDir ".\tmp_icons" -WithTray

# 2. 打包多尺寸 icon.ico 并清理临时目录
node "C:\Users\Kray7erld\.agents\skills\tauri-v2-ui-design\scripts\pack_icons.mjs" `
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
- [ ] 若项目要求配置文件与 WebView2 缓存紧跟便携 `.exe` 同目录（如 Tide07），将 `ConfigStore::load_from_dir(...)` 路径改为 `<exe_dir>/data`，并在 `setup_tray` / `ensure_main_window` 中传入 `Some(webview2_data_dir)`，确保托盘 headless 重建窗口后不丢失便携缓存目录
- [ ] 若需要本地滚动日志文件，直接复用 `src-tauri/src/shell/file_log.rs` 的 `RotatingFileWriter::open(path, LOG_MAX_BYTES, LOG_MAX_FILES)` 挂载到 `tracing_subscriber::fmt().with_writer(...)`，并在退出阶段调用 `shutdown()` 刷盘；不需要时可保持未挂载或删去该文件
- [ ] 若需要支持命令行/文件关联双开传参，直接复用 `src-tauri/src/shell/open_files.rs` 的 `PendingOpenFiles::new(is_allowed_ext)`，在 `single_instance` 回调中 `enqueue(args, cwd)`，前端就绪后通过 command 调用 `take()` 消费
- [ ] 若需要本地敏感凭据加密存储（如 Cookie / Refresh Token），直接复用 `src-tauri/src/shell/dpapi.rs` 的 `protect` / `unprotect`（Windows 零依赖 DPAPI，拒绝明文落盘）；不需要时删除 `src-tauri/src/shell/dpapi.rs`，并同步移除 `src-tauri/src/shell/mod.rs` 中的 `pub mod dpapi;` 声明

### 情况 C：暗房多频道画廊模式（Darkroom Gallery，如 Aria01 / Lumi33）
- [ ] 在 `src/app.meta.ts` 中将 `surfacePreset` 设为 `"darkroom"`，并在 `index.html` 中设为 `<html lang="zh-CN" data-theme="dark" data-surface="darkroom">`
- [ ] 顶栏直接使用 `src/shell` 内置的 `ChannelMasthead`（`BrandLockup` + 前进/后退 + 编号频道导航 + `rightSlot` + `WindowControls`；默认克制 `--swiss-ink` 激活底线，可按需开启 `accentIndicator`），搭配 `channelHistory` 与 `useGlobalShortcuts`
- [ ] 独立关于页直接使用 `ColophonPage`（替换 `ColophonModal`），各频道页眉复用 `PageHeader`，设置页复用 `SwissSwitch`、`SwissSelect`、`UI_SCALE_OPTIONS` 与 `formatBytes` / `calcUsagePct`
- [ ] 长列表可直接使用零依赖 `computeVirtualWindow`，抽屉/浮层退场动画可复用 `useAnimatedPresence`
- [ ] 浮层磨砂与暗房画廊表面原语（`--swiss-float-bg` / `--swiss-float-blur`、`.swiss-cover-frame`、`.swiss-darkroom-card`、`.swiss-scroll-fade-y`）已内置于 `tokens.css`，无需修改 `src/shell/` 组件源码

### 情况 D：GitHub Actions CI 与 Windows x64 便携版自动发布
- [ ] `.github/workflows/ci.yml`（前端 `type-check`/`test`/`build` + Windows Rust `fmt`/`clippy`/`test`）与 `.github/workflows/release-windows.yml` 已内置，均自动从 `tauri.conf.json` 与 `Cargo.toml` 读取产品名和二进制名，无需硬编码修改
- [ ] 发布新版本时同步 `package.json` / `src-tauri/tauri.conf.json` / `src-tauri/Cargo.toml` 三处版本号，运行 `cargo check --manifest-path src-tauri/Cargo.toml` 同步更新 `src-tauri/Cargo.lock`（CI 使用 `--locked`），在 `README.md` 补上对应 `* **vX.Y.Z**` 变更日志，提交后推送 `vX.Y.Z` tag 即可自动完成编译、PE/内嵌前端校验、ZIP 打包、`SHA256SUMS.txt` 校验与 GitHub Release 发布

### 情况 E：按需开启 Cargo 可选能力（`update-check` / `autostart`）
- [ ] **手动检查 GitHub Release 更新（`--features update-check`）**：
  - 在 `src-tauri/Cargo.toml` 将 `default = ["update-check"]` 启用（默认关闭，离线轻量工具零网络栈成本）。
  - 复用 `shell::update_check::{ReleaseRepo, check_app_update, check_app_update_with_client, open_allowed_release_url}`（内置 `semver` 严格比较、256 KiB 响应体上限、官方 Release 页面 URL 白名单、Windows `ShellExecuteW`）；需要自定义代理策略的应用（如 Tide07）调用 `check_app_update_with_client`。
  - 前端设置页复用 `ReleaseUpdateRow`、`toUpdateState` 与 `useAppVersion`；设置页分段枚举（主题/行高/缩放）复用 `SwissRadioGroup`。
- [ ] **Windows 用户级静默开机自启（`--features autostart`）**：
  - 仅适用于**带托盘常驻能力**的应用（已裁剪托盘的应用禁止启用静默自启，避免产生不可恢复后台实例）。
  - 启用 `default = ["autostart"]`，复用 `shell::autostart::{AutostartConfig, get_autostart_status, set_autostart_enabled}`；`lib.rs` 已内置首次启动与二次实例 `--silent` 不抢焦生命周期。
- [ ] **特殊系统能力参考（默认不编入模板）**：
  - 需在当前 Windows 会话内进行额外原生互斥锁拦截双开的应用参考 `Tide07/src-tauri/src/domain/single_instance.rs`（`Local\` 会话作用域；常规应用直接使用内置 `tauri-plugin-single-instance`）。
  - 需解决 Windows 便携版 SMTC/通知中心身份图标的应用参考 `Aria01/src-tauri/src/shell/app_identity.rs`。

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
