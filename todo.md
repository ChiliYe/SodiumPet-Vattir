# SodiumPet 转换为 Vattir 的待办清单

## 一、项目背景与迁移状态

原始 SodiumPet 桌面应用使用 Electron、React、Vite 和 TypeScript，包含桌宠渲染、状态经济、任务成就、资料与媒体、本地音乐、AI 对话、MOD、皮肤和多存档等模块。当前仓库已迁移到 Vattir/Tauri 框架，业务模块仍在分阶段接通；原始 Electron 工程保存在 `../SodiumPet-electron/` 供参考。

目标框架为 `@chilis/vattir`，它基于 Vite、TypeScript、Tauri 2 和 Rust。下表记录原始项目模块与依赖，后续章节记录当前迁移状态和待办。

## 二、原始功能模块与技术依赖表

| 模块或区域 | 主要文件 / 目录 | 当前职责 | 主要依赖与风险 |
|---|---|---|---|
| 桌面应用主进程 | `src/main/index.ts` | 窗口、托盘、菜单、协议、全局快捷键、系统对话框、窗口状态、应用生命周期 | 高度依赖 Electron；需要逐项映射到 Tauri 窗口、插件和命令 |
| 预加载桥接 | `src/preload/index.ts` | 通过 `contextBridge` 暴露约 100 个 `pet` API，并转发 IPC 事件 | Electron IPC 边界集中；迁移时需拆成类型化 Tauri command/event |
| 前端入口与界面 | `src/renderer/src/`、`src/renderer/index.html` | 桌宠、气泡、菜单、面板、聊天、详情、编辑、资料、音乐、歌词界面 | React 19、TS；可较大程度保留，需替换平台 API |
| 桌宠渲染 | `src/renderer/src/pet/`、`src/shared/types.ts` | Live2D、序列帧、静态图头像适配；动作、表情、视线、校准 | PixiJS、pixi-live2d-display、Live2D Cubism Core；资源协议需迁移 |
| 状态与存档 | `src/main/stateStore.ts`、`src/shared/petState.ts` | 饱食、精力、心情、金币、等级、任务、物品、成就、离线结算、定时保存 | Node JSON/定时器；需要保留现有存档格式和迁移规则 |
| 经济、任务与目录 | `src/shared/catalog.ts`、`src/shared/accidents.ts`、`src/shared/achievements.ts` | 商店、每日特价、活动、任务倍率、事故、成就规则 | 可复用纯 TypeScript 逻辑，跨端兼容性较好 |
| 对话与角色台词 | `src/shared/dialogue.ts`、`src/shared/barks.ts` | 本地台词、预设对话、动作反馈、化学/普通风格文案 | 不依赖 Electron，可直接复用 |
| LLM 对话 | `src/main/llm.ts`、`src/shared/llm.ts` | OpenAI 兼容接口、流式返回、角色卡、知识库上下文、联网/图片扩展 | 使用 fetch 和流式解析；API Key 安全存储策略需要重新设计 |
| 媒体与资料 | `src/main/mediaStore.ts`、`src/shared/media.ts` | 图片、收藏分类、文件袋、元数据、知识库和工作区 | Node 文件系统、文件对话框和自定义协议；迁移到 Rust 命令及资源权限 |
| MOD 与皮肤 | `src/shared/mod.ts`、`src/main/index.ts`、`assets/skins/` | MOD JSON 合并校验、皮肤导入切换、内置皮肤、自定义图标 | MOD 格式需兼容；皮肤目录、资源路径和缓存需重新配置 |
| 安全边界 | `src/main/ipcGuard.ts`、`src/main/pathGuard.ts`、`test/` | IPC 来源校验、路径越界保护、文件删除限制 | 迁移时需保留原有测试语义，并配合 Tauri capability 权限 |
| 构建与打包 | 原始 `package.json`、`vite.config.ts`、electron-builder 配置、`scripts/` | 原 Electron 主进程/渲染进程编译、打包和图标处理 | 当前仓库改用 npm/Vite、Tauri CLI 和 Rust bundle |
| 发布与签名 | 原始 `.github/workflows/`、`signpath/`、`build/installer.nsh` | 原 Electron Release 三平台构建、SignPath 签名和 NSIS | 当前 Tauri Release 仅构建 Windows/Linux；macOS 仅 CI 检查，Tauri 签名待后续配置 |

## 三、原始技术栈（迁移基线）

| 分类 | 当前技术 | 迁移关注点 |
|---|---|---|
| 桌面运行时 | Electron `45.6.0` | 替换为 Tauri 2/Vattir |
| 前端框架 | React `19.3.1`、React DOM `19.3.1` | 保留并调整平台桥接 |
| 构建工具 | Vite `8.4.0`、TypeScript `5.9.0` | 保留 Vite/TS，按 Vattir 模板调整入口 |
| 原生主进程 | Node.js / Electron 主进程 | 使用 Rust command/module 和少量前端实现替代 |
| 桌面通信 | `ipcMain`、`ipcRenderer`、`contextBridge` | 使用 Tauri command 和 event |
| 数据存储 | JSON 文件、Node `fs` | Rust 文件操作或受控的前端存储方案，保持格式兼容 |
| 桌宠渲染 | PixiJS `6.5.10`、Live2D Cubism Core | 保留浏览器端渲染，迁移资源协议和窗口透明能力 |
| 打包 | electron-builder `24.13.3` | 替换为 Tauri bundle |
| 平台支持 | Windows、Linux、macOS | 保留跨平台目标，逐平台验证透明窗口、托盘和资源差异 |

## 四、转换现状

- 已确认目标包是 `@chilis/vattir`，NPM 版本为 `0.1.0`，定位为基于 Tauri 的桌面应用框架。
- 已确认 Vattir CLI 支持 `create`、`init` 和 `update`：
  - `npx @chilis/vattir create <目录>`
  - `npx @chilis/vattir init [Vite目录]`
- 已梳理出主要模块、依赖和平台边界。
- 已生成详细实施计划；计划保存于会话的 `plan.md`。
- 当前没有修改转换所需源码，仓库只新增了本清单。
- 基线测试曾因本地依赖未安装而失败；已选择恢复 `npm ci` 后重跑，但因用户要求下一步先不执行，恢复操作已停止且尚未完成基线验证。
- 原 Electron 工程已保存在兄弟目录 `../SodiumPet-electron/`。
- 当前仓库已从 `src/main/`、`src/preload/`、`src/renderer/`、`src/shared/` 移除 Electron 源码；`src/` 后续只放 Vattir 版本内容。
- 用户明确表示当前阶段无需验证构建，桌面壳迁移前暂不运行 Electron 或 Vattir 构建。
- 已创建 Vattir 前端源码入口：`index.html` 加载 `src/main.tsx`，React 界面与共享模块已迁入 `src/`。
- Vattir 入口迁移：以 `../SodiumPet-electron/src/renderer/src/main.tsx` 为业务基线，保留视图路由、目录/MOD 初始化与 React 渲染，并接入 Vattir i18n、日志 provider 和 injection 生命周期。
- 已将复制来的界面静态资源重定向到 Vite `src/public/` 路径，并移除前端源码中的 `pet://` 引用。
- 已完成前端源码的只读 TypeScript 检查，未执行打包或启动应用。

## 正在处理：Tauri 能力授权

- [x] 梳理桌宠、多窗口、托盘、文件、对话框、快捷键、截图和打开外部路径所需能力。
- [x] 配置核心窗口与 Webview 权限。
- [ ] 配置受目录范围限制的文件读取/写入/删除权限（待阶段 4/业务存储迁移时收敛具体目录）。
- [x] 配置对话框、打开外部文件、全局快捷键和进程重启能力的默认权限。
- [x] 注册对应 Tauri Rust 插件。
- [x] 安装对应前端插件包。
- [ ] 补充最小调用封装，后续按阶段 3 桥接迁移时复用。
- [x] 修正 Tauri npm/Rust 版本一致性：npm API 与 CLI 和 Rust crate 均已使用 2.13 系列。
- [ ] 重试无打包调试构建并验证能力清单（暂缓到阶段 2 桥接窗口可启动后执行）。
- [ ] 继续补齐前端迁移依赖：Live2D/Pixi 当前仍为旧版本，等待阶段 5 按榫卯抽象迁移到 Pixi 8。
- [ ] 按每次能力修改同步更新本文件。

## 正在处理：图标迁移

- [x] 使用项目现有 `assets/icon.png` 生成 Tauri 所需的桌面平台图标，输出到 `src-tauri/icons/`。
- [x] 将 Tauri bundle 图标配置指向 PNG、ICNS 和 ICO 文件。
- [x] 现有贴纸图标资源已复制到 `src/public/stickers/`，前端通过 `/stickers/` 路径读取。

## Vattir 前端入口迁移

- [x] 从 `../SodiumPet-electron/src/renderer/src/main.tsx` 迁移原始视图选择、目录/MOD 初始化和 React 挂载流程。
- [x] 在启动前初始化 Vattir 日志 provider 和 i18n。
- [x] 在 React 挂载前运行公开/私有 Vattir injections。
- [x] 缺少入口节点或初始化失败时显式报告错误；启动错误写入 Vattir 日志，日志不可用时输出到控制台。
- [x] 用 TypeScript 检查入口及 Vattir 启动集成。
- 入口迁移完成；各界面对 `window.pet` 的调用仍待后续 Tauri command/event 桥接。

## Windows NSIS 打包问题跟进

- [x] 确认 Tauri `frontendDist` 指向 `../dist`，当前 Vite 构建能生成非空前端产物（约 7.7 MB，含 Live2D、皮肤和贴纸）。
- [x] 将 Vite 构建资源改为相对路径，适配 Tauri 内嵌 WebView 中的生产资源定位。
- [x] 将 bundle 目标限定为 `nsis`，避免跨平台构建时同时尝试 Windows MSI。
- [x] 生成目标 Windows MSVC NSIS 安装器并核验文件大小/归档内容：约 8.64 MiB，包含应用 exe 和资源。
- 本次复核：`npm run build` 成功，`dist/` 实际约 7.7 MB，包含 `index.html`、JS/CSS、Cubism Core、皮肤和贴纸；HTML 资源引用已确认为相对路径。

### Tauri 官方跨平台构建要求对照（2026-12-13）

参考官方 [Windows Installer / Linux 与 macOS 交叉编译](https://v2.tauri.app/distribute/windows-installer/) 和 [系统依赖](https://v2.tauri.app/start/prerequisites/)：

- Linux/macOS 交叉编译 Windows 时，Tauri 文档建议使用 NSIS（MSI 仅能在 Windows 构建），并要求 NSIS、LLVM/LLD（含 `llvm-rc`）、`x86_64-pc-windows-msvc` Rust target、`cargo-xwin`；官方命令为 `npm run tauri build -- --runner cargo-xwin --target x86_64-pc-windows-msvc`。官方也提醒此方式有局限、测试较少，优先使用 Windows CI 或虚拟机。
- 当前环境已具备上述工具：Rust Windows target、`cargo-xwin 0.24.2`、`llvm-rc`、`lld-link`、`clang`、NSIS 及其 Stubs/Plugins；Tauri CLI 也支持 `--runner`/`--target`。`tauri.conf.json` 已限定 `targets: "nsis"`，与目标一致。
- 已执行 `npm run build:windows` 完成 Windows MSVC 交叉构建，首次所需 Windows SDK 已由 `cargo-xwin` 获取；现已新增 `.github/workflows/ci.yml` 与 `release.yml`，使用原生 runner 构建各目标平台。
- 当前 Linux 缺少 `webkit2gtk-4.1` 与 `gtk+-3.0` 开发包；这是 Tauri 官方 Linux 原生构建前置条件。GitHub Linux runner 已在新 CI 中安装这些依赖；该环境依赖与 Windows-only 交叉编译工具链分开看待。
- 依据官方说明，NSIS 的默认 WebView2 bootstrapper 会在目标 Windows 运行时按需下载安装；此项不会把 `dist/` 变成空包。仍需真实 NSIS 产物定位“0 KB”出现在哪个环节。

### Windows 安装包内容与构建名修复

- 检查到已有的 GNU 目标安装器不是空包：NSIS 文件约 11 MB，归档中含约 30 MB 的 `vattir.exe`、`resources/` 和 `WebView2Loader.dll`；但 Tauri 官方支持 MSVC 目标，不能将 GNU 目标作为正式 Windows 交付。
- 原命名分散为 npm 包 `xiaona-pet-vattir`、Cargo crate/可执行文件 `vattir`、安装产品 `SodiumPet`；现已统一构建名为 `sodiumpet`，并保留 `SodiumPet` 作为用户可见产品名。
- 新增 `npm run build:windows`，固定使用 `cargo-xwin` + `x86_64-pc-windows-msvc`，由 Tauri CLI 先构建前端再打 NSIS。
- 已统一 npm package、Cargo crate/bin 和 Tauri `mainBinaryName` 为 `sodiumpet`，将 Cargo 版本同步至 0.2.5；`SodiumPet` 继续作为安装器及产品显示名。
- `npm run build:windows` 已成功生成 MSVC NSIS 安装器；`7z t` 校验通过，归档包含 `sodiumpet.exe`（18,881,536 bytes）和 `resources/` 文件，安装器为 9,051,933 bytes。exe 中可找到本次 Vite 哈希资源路径。
- 工作区旧产物中，MSVC 目标只有 exe 与 NSIS 脚本、未生成最终安装器；GNU 目标虽生成了安装器且有 payload，但不是 Tauri 官方支持的目标。这表明此前交付目标/产物选择不一致是最可能的问题来源；新脚本改为 MSVC 并生成最终安装器。
- 已验证安装器归档完整性，但未在 Windows 上执行安装和启动；若新包安装后仍显示空目录，需再依据 Windows 实际安装路径/截图排查。

## Vattir 日志接口统一

- [x] 前端停止直接使用 `console.*` 输出业务、初始化、i18n、Live2D 和桌宠错误日志。
- [x] 新增 `logNote`、`logWarn`、`logError`、`logFatal` 封装；调用失败时不再回退到浏览器控制台。
- [x] 浏览器 provider 将日志写入受限的 `vattir-log` 本地存储记录，不再向控制台输出。
- [x] Tauri provider 保持通过 Rust `open_log_file` / `write_log` 写入应用 Logs 目录。
- [x] Rust 移除启动运行时的 `.expect(...)`，并在 Tauri setup 中提前打开 Vattir 日志；运行时异常写入应用 Logs fallback 文件。
- [x] Rust Fatal 日志改为只写日志，不再通过 panic 额外产生控制台/崩溃输出。
- [ ] 后续新增模块、命令、窗口和业务迁移代码不得直接调用 `console.*`、`println!`、`eprintln!` 或 `.expect(...)`；统一通过 Vattir 日志接口或注册的错误处理封装。

## 桌面壳迁移

- [x] 将 Electron 主宠物窗口尺寸调整为 190×450，迁移无边框、透明、置顶、隐藏任务栏和禁用缩放/最大化等基础配置。
- [x] 建立 Tauri Rust 窗口命令：打开、关闭、显示、隐藏、置顶、穿透鼠标事件和拖动。
- [x] 建立 view 窗口映射：panel、bubble、menu、chat、storage、detail、editor、music、lyric。
- [x] 建立托盘菜单：打开面板、显示/隐藏、退出。
- [x] 主窗口关闭请求改为隐藏到托盘，避免误退出。
- [x] 主窗口启动时显示、置顶，并定位到主显示器右下角。
- [x] 数据目录命令通过应用数据目录打开系统文件管理器。
- [x] 迁移候选全局快捷键：Ctrl+Alt+H 等顺序注册，成功后暴露为 `getHotkey`。
- [ ] 迁移托盘图标贴纸定制、窗口位置记忆、全屏置顶监听和可配置快捷键持久化。
- [ ] 迁移单实例互斥、第二实例唤起和系统通知。

## 窗口内容与 Live2D 资源修复

- [x] 将皮肤、Live2D Core、MOD、目录和贴纸的绝对资源 URL 改为相对 URL，避免 Tauri 生产资源协议下从站点根解析失败。
- [x] 主窗口、皮肤、模型和贴纸构建产物已通过 HTTP 资源冒烟检查。

## 桥接缺失方法修复

- [x] 桌面壳兼容层补齐 `getConfig`、`setConfig`、`getState`、`action`、`getCatalog`、`getMods`、皮肤、存储和事件订阅的默认实现。
- [x] 未迁移的 `window.pet` 方法通过兼容 Proxy 明确报错并写入 Vattir 日志，不再返回成功形状的默认值。
- [x] `App.tsx` 对配置、存档、事件和动作订阅使用方法级可选调用，修复 `getConfig is not a function`。

## 资源加载迁移

- [x] Rust 增加应用资源目录解析：数据目录、MOD、skins、save 和安全相对路径校验。
- [x] 启用 Tauri asset protocol，并将 `$APPDATA/**`、`$RESOURCE/**` 纳入资源作用域。
- [x] 打包内置 skins、stickers 和 Live2D Core 到 Tauri resource 目录。
- [x] 前端增加统一资源 API：资源读取、数据目录解析、皮肤目录解析、asset URL 转换。
- [x] 启动时初始化数据目录并播种内置皮肤。
- [x] 主窗口、目录、MOD、面板、聊天、详情、菜单和皮肤风味加载改用统一皮肤/数据资源解析。
- [ ] 迁移照片、音乐、歌词、工作区、自定义图标等动态文件到 asset URL 和受控文件命令。

## 前后端桥接迁移

- [x] 将桌面入口从占位 Proxy 切换为类型化 Tauri `invoke`/`listen`/`emit` 调用。
- [x] Rust 增加配置、存档、目录、MOD、LLM、皮肤、校准、资料和档案查询命令。
- [x] 前端实现配置、存档、目录、MOD、LLM、皮肤、资料和档案的真实调用入口。
- [x] 配置和目录变更支持 Tauri event；前端提供对应订阅清理。
- [x] 未迁移 API 不再伪造空结果或“成功”；调用时写入 Vattir 日志并明确报错。
- [ ] 迁移聊天、LLM 流式、照片、音乐、工作区、更新检查和完整状态推送事件。

## 交互效果迁移计划

行为基准是 Electron 现有效果；允许按 Tauri 特性调整实现方式，但保留交互意图与用户反馈。范围包括桌宠鼠标、动作/表情/叫声/气泡/Toast/事件、窗口/托盘/快捷键、聊天流和音乐/歌词同步。本阶段不含完整存档、媒体文件管理和 LLM 后端。

- [x] 定义共享事件名和 payload，使用 Tauri `listen`/`emit` 并处理异步订阅释放；未知 API 与桥接失败不再返回成功形状的假数据。
- [x] 接通摸头动作状态与冷却、睡眠切换、活动取消，持久化存档并广播状态；睡眠同步 Toast/动作反馈。
- [x] 接通气泡事件和重开窗口后的当前气泡恢复；点击穿透配置、菜单显隐/首次创建、快捷键、托盘显隐、面板导航、聊天窗口显隐均接入 Tauri。
- [x] 接通桌宠窗口内指针视线坐标事件；窗口内离开时复位。全局光标跟随仍未迁移（当前只覆盖宠物窗口内光标）。
- [x] 接通音乐当前曲目/歌词/播放状态事件与歌词窗初始状态恢复。
- [ ] 迁移聊天流式开始/分块/结束/失败及气泡联动；目前聊天服务显式返回“尚未迁移”，无假回复。
- [ ] 迁移音乐目录/曲目列表和音频文件访问；当前列表后端为空，尚不能在桌面端选择并播放本地音乐。
- [ ] 迁移事件生成来源和真实事件处理效果；目前只接通事件订阅与清除/反馈命令。
- [ ] 在桌面运行时验证窗口重开、托盘、快捷键、点击穿透及 Live2D 反馈；当前已通过前端构建、Rust 交互单测和 Windows 目标编译检查，尚未做桌面交互冒烟。

阶段验收边界：已实现部分无静默成功响应，操作状态经 Tauri command/event 同步；未完成项如上列明，不宣称交互迁移整体完成。

## 五、下一阶段计划：桌面壳与窗口运行时

阶段 1 已完成。下一阶段先补齐桌面壳和最小运行时，暂不迁移状态、LLM、媒体和完整业务模块：

1. 以 `../SodiumPet-electron/src/main/index.ts` 为功能清单，逐项映射：
   - `BrowserWindow` -> 按需创建的 Tauri WebviewWindow
   - 托盘、菜单、置顶、透明、拖动、全局快捷键 -> Tauri 插件或原生 Rust
   - 自定义协议和数据目录 -> Tauri resource/asset 与受控文件命令
2. 定义宠物主窗口及 panel/bubble/menu/chat/storage/detail/editor/music/lyric 的窗口创建参数。
3. 建立最小窗口管理模块和 Tauri event/command 封装；先验证主窗口、窗口查询、聚焦、关闭和拖动。
4. 在前端入口建立资源加载兼容：`catalog.json`、`mods/`、`skins/`、`stickers/` 和 Live2D Core 使用相对或受控 Tauri asset 路径。
5. 修复桌面壳启动后仍残留的类型、权限和窗口名不一致问题，再进入阶段 3 的完整 `window.pet` bridge。

## 六、分阶段转换步骤

### 阶段 1：建立基线与脚手架

- [x] 跳过 Electron 构建和运行表现测试。
- [x] 确认 Node、Rust、Tauri CLI 和平台原生依赖。
- [x] 在现有仓库加入 Vattir/Tauri 基础骨架。
- [x] 保留现有 `src/`、`assets/`、共享模块、工具脚本和源代码目录。
- [x] 确定项目最终目录结构与兼容期脚本。
  - 已新增 `src-tauri/`、`inject/`、`resources/`、`src/lib/` 和根级 Vite/Tauri 配置。
  - Electron 源码保留在兄弟工程 `../SodiumPet-electron/`，当前仓库不再承载 Electron 源码目录。
  - npm、Cargo crate/bin、Tauri `mainBinaryName` 已统一为 `sodiumpet`，可见产品名保持 `SodiumPet`。

### 阶段 2：迁移桌面壳

- [x] 替换 Electron `BrowserWindow` 为 Tauri 窗口及动态 view 创建命令。
- [x] 迁移透明窗口、置顶、拖动、托盘、菜单和候选全局快捷键。
- [ ]迁移数据目录解析、旧目录迁移和便携版存档规则（已迁移应用数据目录打开，旧路径规则待阶段 4）。
- [x] 配置窗口、文件、协议和资源权限。
- [ ]迁移皮肤、贴纸、图标和 Live2D Core 的资源加载方式。

### 阶段 3：迁移前后端桥接

- [x] 将核心 `window.pet` 和 `contextBridge` 替换为类型化 Tauri 包装层。
- [x] 将配置、存档、目录、MOD、LLM、皮肤和资料的 `ipcMain.handle` 暴露为 Rust command。
- [x] 将配置和目录变更的状态推送接入 Tauri event。
- [x]保留一个安全兼容代理直到渲染进程全面切换。
- [ ]迁移 IPC 来源校验和文件路径越界保护。

### 阶段 4：迁移状态与存储

- [ ]迁移状态、配置、LLM 配置和定时保存逻辑。
- [ ]兼容现有 `save.json`、`config.json`、`llm.json` 和多存档。
- [ ]迁移照片、文件袋、知识库和工作区文件操作。
- [ ]重新设计 API Key 安全存储；明确密钥迁移兼容方案。
- [ ]保持 MOD JSON 格式、合并规则和校验兼容。

### 阶段 5：迁移业务模块

- [ ]迁移状态、经济、任务和成就。
- [ ]迁移皮肤、Live2D、序列帧和静态头像。
- [ ]迁移音乐、播放列表和歌词窗口。
- [ ]迁移照片、文件袋、知识库和工作区。
- [ ]迁移聊天、LLM 流式、搜索和截图能力。
- [ ]迁移存档、编辑器、目录和 MOD 管理。
- [ ]尽量保留纯 TypeScript 共享领域逻辑。

### 阶段 6：迁移渲染进程

- [ ]将 React 应用结构映射到 Vattir/Vite。
- [ ]替换全部 Electron 平台 API 调用。
- [ ]验证桌宠、气泡、菜单、面板、聊天、详情、编辑和资料页面。
- [ ]验证音乐、歌词和多窗口交互。

### 阶段 7：迁移打包与发布

- [x] 使用 `npm run tauri dev/build` 替代 Electron 开发和构建入口。
- [x] 替换 electron-builder 产物与图标配置。
- [x] 配置 Windows NSIS、Linux AppImage bundle；不生成 macOS Release 产物。
- [x] 迁移 GitHub Actions 构建与发布流程；Tauri 签名暂不迁移，旧 Electron SignPath 产物流程不适用。
- [x] 更新 README 的构建、平台依赖、CI 与 Release 说明。

### GitHub Actions 实施明细

- [x] `.github/workflows/ci.yml`：PR、main 更新与手动触发；三平台执行 `npm ci`、前端 build、`cargo check`、`cargo test`。
- [x] `.github/workflows/release.yml`：推送版本 tag 时构建 Windows NSIS 和 Linux AppImage，聚合产物并创建/更新同名 GitHub Release；不构建 macOS bundle。
- [x] macOS runner 只保留 CI 检查，不生成或上传 macOS 安装包。
- [x] 发布 tag 与 npm、Cargo、Tauri 配置版本不一致时提前失败，避免生成错误版本标记的安装包。
- [x] 使用 `setup-node` npm 缓存和 `Swatinem/rust-cache` Cargo/target 缓存；JS 与 Rust 均依据锁文件安装/构建。
- [x] Linux workflow 安装 WebKitGTK 4.1、GTK/AppIndicator、OpenSSL、librsvg、patchelf 等原生依赖；Windows 使用原生 MSVC runner 而非 Electron 或 cargo-xwin 交叉打包。
- [ ] GitHub 实际 workflow 尚未运行；需等推送分支/PR 或 tag 后核验 hosted runner、bundle 上传与 Release 行为。
- [ ] Tauri Windows 代码签名尚未配置。

### 阶段 8：完整验证

- [ ]运行 TypeScript、Rust 和 Node 测试。
- [ ]验证数据迁移、MOD、皮肤、文件和存档兼容性。
- [ ]验证托盘、菜单、快捷键、透明窗口和拖动。
- [ ] 验证音乐、照片、LLM 流式和 Live2D 模型。
- [ ]至少打包并冒烟测试每个目标平台的一份产物。

## 七、验收标准

- 项目能通过 Vattir/Tauri 命令构建和运行。
- Electron 主进程入口和预加载桥接已被替换或明确停用。
- 现有存档、配置、MOD 和皮肤格式保持兼容。
- Tauri 命令和事件具有明确的类型与最小权限。
- 三个平台的打包流程和文档可重复执行。
