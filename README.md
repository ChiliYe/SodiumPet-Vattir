# 小钠 · 化学元素拟人桌宠（SodiumPet）
[![GitHub](https://img.shields.io/badge/GitHub-Tian--XiaRi%2FSodiumPet-181717?logo=github)](https://github.com/Tian-XiaRi/SodiumPet)
[![Gitee](https://img.shields.io/badge/Gitee-TianXiaRi%2Fsodium--pet-C71D23?logo=gitee)](https://gitee.com/TianXiaRi/sodium-pet)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)


一个跑在 Windows 桌面上的 Live2D 桌宠：化学元素拟人世界观、经济与任务系统、本地音乐播放器、成就、知识库、MOD 支持，以及可自定义的界面图标。

> 内置角色「小钠」= 钠（Na）拟人，来自 EL-Cross-Lab。也支持导入任意 Live2D 模型，并按「普通桌宠」风格使用。
> **仓库**：GitHub（主）<https://github.com/Tian-XiaRi/SodiumPet> · Gitee 国内镜像 <https://gitee.com/TianXiaRi/sodium-pet> · 欢迎 PR / issue

## 关于维护

本项目为**个人兴趣开源**，作者目前**学业繁忙**，**随缘修 Bug**。

- 不保证及时回复 issue / PR，也不承诺固定的更新节奏；
- 欢迎 **Fork（分支）** 自行修改，也欢迎提 **PR（合并请求）**，能合的都会合；
- 如果你急着用某个修复，Fork 后自己改是最快的路径；
- 二次分发请遵守 MIT 许可并保留原作者署名。

## 平台支持

| 平台 | 状态 | 仓库 |
|---|---|---|
| Windows 10/11 | 官方版本，本仓库 | 就是这里 |
| Linux（X11 / Wayland） | 社区移植版（XWayland + KDE 全局光标桥接 + 安装脚本） | [git.hinomori-minori.com/deepseek/SodiumPet](https://git.hinomori-minori.com/deepseek/SodiumPet) |
| Android 8.0+ | 社区移植版（WebView 复用同一套界面 + 悬浮桌宠，作者发布 APK） | [gaoteng189/SodiumPet](https://github.com/gaoteng189/SodiumPet) |

> **Linux 版说明**：由社区基于本仓库移植，新增 Linux 桌面支持——默认通过 XWayland 保留透明置顶 / 拖拽 / 鼠标穿透，KDE Plasma 下用 KWin 脚本桥接全局光标，附 `scripts/linux/install.sh` 一键安装与自启动。本仓库保持 Windows 官方版本；Linux 相关问题请到该移植仓库提 issue。
>
> **Android 版说明**：由社区开发者 [gaoteng189](https://github.com/gaoteng189/SodiumPet) 移植，用 WebView 复用本项目的渲染层，新增 Android 悬浮窗与完整面板，源码在同一仓库的 `android/` 目录，APK 见其 Releases。
>
> ⚠️ 移动版为**社区维护**，不属于本仓库的官方支持范围；安装 APK 需要允许「未知来源」，请自行判断风险（代码基于本仓库 MIT 许可，可自行审查）。
>
> 欢迎把自己的移植 / 分支告诉我，我会加进这张表（请注明基于的 commit 与许可）。

## 社区移植 / 分支

| 平台 | 仓库 | 说明 |
|---|---|---|
| Linux（X11 / Wayland） | [git.hinomori-minori.com/deepseek/SodiumPet](https://git.hinomori-minori.com/deepseek/SodiumPet) | XWayland + KDE 全局光标桥接 + 一键安装脚本 |
| Android 8.0+ | [gaoteng189/SodiumPet](https://github.com/gaoteng189/SodiumPet) | WebView 复用界面 + 悬浮窗，`android/` 目录，APK 在 Releases |

- 以上均为**社区维护**，不属于本仓库的官方支持范围，问题请到对应仓库反馈；
- 采用本项目的 MIT 许可，欢迎自行审查与二次分发；
- 想加入这张表？提 issue 或 PR，注明平台、仓库地址和基于的 commit 即可。

## 下载（Windows 直接可运行）

> ⚠️ **不要点仓库右上角的 "Code → Download ZIP"**：那是**源代码**，里面没有 exe（`out/`、`release/` 都不入库）。要能直接运行的版本，请从 **Releases** 下载。

- **GitHub（推荐）**：<https://github.com/Tian-XiaRi/SodiumPet/releases/latest>
  - 下载 `SodiumPet-0.2.2-win64.zip` → 解压 → 双击里面的 `SodiumPet.exe`
- **Gitee 国内镜像**：<https://gitee.com/TianXiaRi/sodium-pet/releases>
  - Gitee 只保留**最近 3 个版本**，且只提供**安装版分卷**（绿色版请从 GitHub 下载）：
  - 下载 `SodiumPet-0.2.4-setup.7z.001` 和 `.002` → 放在同一个文件夹 → 用 [7-Zip](https://www.7-zip.org/) 右键 `.001` → 解压得到 `setup.exe` → 双击安装

运行环境：Windows 10/11 x64。首次启动若弹出 SmartScreen「Windows 已保护你的电脑」，点「更多信息 → 仍要运行」（未做代码签名，正常现象）。

> 额外素材：**藿藿 Live2D 模型**是单独附件（藿藿Live2D模型.zip），不是程序包，别下错了。

## 功能一览

- **Live2D 立绘**：透明置顶窗口、拖动、摸头、视线跟随、双击/右键菜单
- **状态系统**：饱食 / 石蜡油 / 电子 / 心情 / 氧化 / 亲和（化学风格），普通风格自动替换为饱食/口渴/精力/清洁度等
- **等级**：化学风格 = 118 个元素（含电子排布与超 118 循环），普通风格 = 300 级
- **经济**：试剂店（商店）、每日特价、每日礼包、物品使用与喜好加成、事故表、翻车免罚
- **任务**：工作 / 学习 / 玩耍，等级跨度递增，单任务倍率调整（1~10×）
- **成就**：39 个成就，每个存档独立
- **详细面板**：统计表（完整零填充）、统计总结、生日祝福、活动日志、等级预览（周期表 + 元素特征）
- **本地音乐**：选择文件夹自动扫描（支持子目录）、分组折叠、我的列表、音量、循环/随机、同名 `.lrc` 歌词
- **歌词浮窗**：置顶透明、可拖动、可关闭，底色/字色/描边/字号可调
- **资料库**：照片（分类/收藏/导入）、文件袋、知识库、工作区
- **AI 对话**：OpenAI 兼容接口（流式）、识图 / 看屏幕、联网搜索、本地知识库注入、工作区写文件
- **多存档**：每份存档独立状态、皮肤、图鉴与生日；支持新建/切换/重命名/删除
- **编辑器**：改物品/活动（名称、图标、简介、价格、等级、奖励）、改等级描述与图标、周期表配色（可视化格子上取色、另存自定义方案）、底栏按钮图标（内置表情包或导入图片）
- **MOD**：外挂 JSON 增加/覆盖物品与活动

## 下载与运行

本仓库正在从 Electron 迁移到 Vattir/Tauri。历史 [Releases](../../releases) 中的旧版本是 Electron 包；Tauri CI 首次成功发布后，才会在后续 Release 提供本节所述的新安装包。请查看 Release 资产名和对应版本说明，不要把旧版 Electron 包与当前 Tauri 源码混用。

当前 Tauri 构建会按系统应用数据目录保存数据；可通过 `SODIUM_PET_HOME` 指定数据根目录。Windows NSIS 包尚未配置代码签名；首次运行时 Windows 可能显示 SmartScreen 提示。

当前分支的功能迁移仍在进行中，部分旧版功能尚未接通；支持平台的构建产物不代表所有平台上的桌面交互都已完成验证。

## 从源码构建

本仓库当前使用 **Vattir + Tauri 2 + React/Vite**。需要 Node.js 22、npm、Rust stable 和目标平台的 Tauri 系统依赖。

```bash
npm ci
npm run build        # TypeScript 检查并构建前端
npm run tauri -- dev    # 启动桌面开发版
npm run tauri -- build  # 按当前主机平台构建 Tauri bundle
```

`package-lock.json` 和 `src-tauri/Cargo.lock` 均纳入版本管理。CI 使用 `npm ci` 安装 JS 依赖，并分别缓存 npm 下载包和 Rust 构建产物；不会安装 Electron 二进制或运行 Electron 打包脚本。

**平台依赖**

- Windows：Windows GitHub-hosted runner、MSVC 工具链、WebView2 和 NSIS；CI 使用原生 Windows runner，不需要 `cargo-xwin`。
- Linux：GTK 3、WebKitGTK 4.1、OpenSSL、AppIndicator、librsvg、`libxdo`、`patchelf` 等开发依赖；CI workflow 会安装对应的系统包。
- macOS：CI 保留前端与 Rust 检查，但不生成或发布 macOS 安装包。

PR 和 `main` 分支在 Ubuntu、Windows、macOS 运行前端构建、Rust 检查与 Rust 测试。推送与项目版本匹配的 `v*` tag 会构建 Windows NSIS 和 Linux AppImage，随后创建/更新同名 GitHub Release 并上传这两种产物。也可在 Actions 手动运行发布工作流构建所选分支或输入的 tag；手动运行只上传 Actions artifact，不创建或更新 Release。

## 目录结构

```
src/            React/Vite 前端与共享业务逻辑
src-tauri/      Tauri/Rust 桌面壳、命令、资源和 bundle 配置
resources/      随应用打包的共享资源
inject/         Vattir injections
src/public/     前端静态资源、皮肤、贴纸和 Live2D Core
```

## MOD

把 `*.json` 放进 `data/mods/` 或 设置 → 存档 → 添加 MOD，重启生效：

```json
{
  "name": "我的扩展",
  "items": [
    { "id": "mytea", "icon": "🧋", "name": "特调溶液", "nameNormal": "特调奶茶",
      "category": "drink", "price": 18, "desc": "实验级甜度", "descNormal": "甜度刚好",
      "effects": { "electron": 12, "mood": 6 } }
  ],
  "jobs": [
    { "id": "mylab", "icon": "🔬", "name": "整理样品柜", "nameNormal": "整理书柜",
      "kind": "work", "minutes": 12, "coin": 60, "exp": 14, "electron": 10,
      "satiety": 5, "mood": 1, "level": 2, "desc": "按编号排好", "descNormal": "按颜色排好" }
  ],
  "removeItems": [],
  "removeJobs": []
}
```

## CI 与发布

工作流位于 [`.github/workflows/`](.github/workflows/)：

- `ci.yml`：在 PR、`main` 更新及手动触发时，使用 Ubuntu、Windows、macOS runner 构建前端并运行 Rust 检查/测试；macOS 仅做检查，不产出安装包。
- `release.yml`：推送 `v*` tag 时使用 Windows、Linux 原生 runner 构建 NSIS 和 AppImage，创建/更新对应 GitHub Release 并上传产物；不构建 macOS bundle。Actions 缓存 npm 与 Cargo 构建依赖。
- Release tag 去掉 `v` 后必须与 `package.json`、`src-tauri/Cargo.toml`、`src-tauri/tauri.conf.json` 的版本一致。
- 旧 Electron 的 SignPath/`rcedit`/zip 签名流程未迁入：它依赖 Electron 解压目录和打包脚本，与当前 Tauri bundle 产物不兼容；Tauri 产物签名尚未配置。

## 致谢 / 素材说明

- 内置表情包与「小钠」立绘为本项目自制素材（见 `assets/`）。
- Live2D Cubism Core 版权归 Live2D Inc.，使用需遵守其许可。
- 参考了「虚拟桌宠模拟器（VPet）」的部分玩法设计（数值、任务倍率、成就、音乐等思路），代码为独立实现。
- 元素特征文案结合真实化学性质与 EL-Cross-Lab 世界观撰写。
- 感谢 **暮雨烟然** 在发布前对 Windows 版本做的独立复核：发现 zip 中文文件名编码、数据目录优先级、单实例静默退出、API Key 明文落盘等问题，直接推动了 v0.1.6 的分发相关修复。

## License

MIT（第三方资源除外，详见 NOTICE）


## 本地跨平台构建

```bash
npm ci
npm run build

npm run tauri -- build --bundles nsis      # Windows NSIS（推荐 Windows 原生 runner）
npm run tauri -- build --bundles appimage  # Linux AppImage（需 Linux Tauri 系统依赖）
```

打 tag（如 `v0.2.5`）推送到 GitHub 会触发 `.github/workflows/release.yml`，自动构建 Windows 和 Linux 产物并附到同名 GitHub Release；当前不生成 macOS 安装包。交叉编译受 Tauri/平台 SDK 限制；本地跨平台打包优先在目标操作系统执行，CI 已为各平台使用原生 runner。

> Linux 桌面（尤其 Wayland 透明窗口、KWin 全局光标）建议优先使用社区移植版：
> <https://git.hinomori-minori.com/deepseek/SodiumPet>

## 版本目录约定

- 仓库本身不按版本分目录，`main` 分支永远是最新源码；历史版本看 Releases 页面。
- 作者本地开发时每个版本单独复制一份工作目录（`v<版本号>`），打包产物放各自目录下的 `release/`，互不覆盖；这只影响本地，不影响克隆仓库的人。
- 版本号遵循语义化版本（如 `v0.1.6`、`v0.2.0`）。
