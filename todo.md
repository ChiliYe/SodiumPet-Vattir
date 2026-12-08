# SodiumPet 转换为 Vattir 的待办清单

## 一、项目现状概览

SodiumPet 是一个桌面宠物应用，目前运行在 Electron 上，前端使用 React、Vite 和 TypeScript。项目包含桌宠渲染、状态经济、任务成就、资料与媒体、本地音乐、AI 对话、MOD、皮肤和多存档等模块。

目标框架为 `@chilis/vattir`，它基于 Vite、TypeScript、Tauri 2 和 Rust。转换采用分阶段方式：先迁移桌面壳，再迁移业务模块；本轮先不执行转换操作。

## 二、功能模块与技术依赖表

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
| 构建与打包 | `package.json`、`vite.config.ts`、`electron-builder` 配置、`scripts/` | 主进程编译、渲染进程编译、三平台打包、版本和图标处理 | Electron/electron-builder 会大幅替换为 Tauri CLI 和 Rust bundle |
| 发布与签名 | `.github/workflows/`、`signpath/`、`build/installer.nsh` | GitHub Release、Windows/Linux/macOS 构建、SignPath 签名、NSIS 配置 | 工作流和签名逻辑需按 Tauri 产物重新设计 |

## 三、技术栈清单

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
- 已将复制来的界面静态资源重定向到 Vite `src/public/` 路径，并移除前端源码中的 `pet://` 引用。
- 已完成前端源码的只读 TypeScript 检查，未执行打包或启动应用。

## 正在处理：Tauri 能力授权

- [x] 梳理桌宠、多窗口、托盘、文件、对话框、快捷键、截图和打开外部路径所需能力。
- [x] 配置核心窗口与 Webview 权限。
- [ ] 配置受目录范围限制的文件读取/写入/删除权限。
- [x] 配置对话框、打开外部文件、全局快捷键和进程重启能力的默认权限。
- [x] 注册对应 Tauri Rust 插件。
- [x] 安装对应前端插件包。
- [ ] 补充最小调用封装，后续按模块迁移时复用。
- [x] 修正 Tauri npm/Rust 版本一致性：npm API 已固定到可用的 2.12.5。
- [ ] 重试无打包调试构建并验证能力清单。
- [ ] 继续补齐前端迁移依赖：Live2D/Pixi 当前未在新包中声明；安装进程已停止，等待下一轮继续。
- [ ] 按每次能力修改同步更新本文件。

## 五、下一步准备执行的内容（暂不执行）

批准后，下一步应按以下顺序开始：

1. 恢复锁定依赖并建立现有 Electron 项目的基线：
   - `npm ci`
   - `npm test`
   - `npm run build`
2. 验证 Vattir 初始化行为和版本兼容性：
   - 确认是否使用 `@chilis/vattir` 或其 CLI 别名 `vattir`
   - 确认框架生成目录、注入机制和资源目录实际内容
3. 创建一个隔离的 Vattir/Tauri 验证骨架，不直接覆盖现有业务代码。
4. 完成桌面壳迁移前的目录映射：
   - Electron 窗口 -> Tauri 窗口
   - Electron IPC -> Tauri command/event
   - Electron 自定义协议 -> Tauri resource/assets
5. 迁移后先验证桌宠窗口、托盘、透明度和拖动，再逐模块迁移存档与业务逻辑。

## 六、分阶段转换步骤

### 阶段 1：建立基线与脚手架

- [x] 跳过 Electron 构建和运行表现测试。
- [ ] 确认 Node、Rust、Tauri CLI 和平台原生依赖。
- [x] 在现有仓库加入 Vattir/Tauri 基础骨架。
- [x] 保留现有 `src/`、`assets/`、共享模块、工具脚本和源代码目录。
- [ ] 确定项目最终目录结构与兼容期脚本。
  - 当前状态：已新增 `src-tauri/`、`inject/`、`resources/`、`src/lib/` 和根级 Vite/Tauri 配置。
  - 暂不执行业务迁移或删除任何 Electron 源码。

### 阶段 2：迁移桌面壳

- [ ]替换 Electron `BrowserWindow` 为 Tauri 窗口。
- [ ]迁移透明窗口、置顶、拖动、托盘、菜单和全局快捷键。
- [ ]迁移数据目录解析、旧目录迁移和便携版存档规则。
- [ ]配置窗口、文件、协议和资源权限。
- [ ]迁移皮肤、贴纸、图标和 Live2D Core 的资源加载方式。

### 阶段 3：迁移前后端桥接

- [ ] 将 `window.pet` 和 `contextBridge` 替换为类型化 Tauri 包装层。
- [ ] 将 `ipcMain.handle` 暴露为 Rust command。
- [ ]将 `webContents.send` 状态推送替换为 Tauri event。
- [ ]保留一个兼容层直到渲染进程全面切换。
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

- [ ]使用 `npm run tauri dev/build` 替代 Electron 开发和构建入口。
- [ ]替换 electron-builder 产物与图标配置。
- [ ]配置 Windows、Linux 和 macOS bundle。
- [ ]更新 GitHub Actions、SignPath 和安装文档。
- [ ]更新 README、下载说明和升级迁移说明。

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
