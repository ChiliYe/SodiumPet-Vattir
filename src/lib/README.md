# TypeScript 库

TypeScript 端可复用的函数和类型统一放在此目录。

- `types/`：跨功能共用的协议和类型。
- `injections/`：加载及执行注入模块。
- `log/`：日志 API、默认 provider 注册和平台实现。

## 新增框架模块

新增一个 TypeScript 功能时，在 `src/lib/<功能名>/` 下创建目录；入口使用
`index.ts`，具体实现和平台 provider 按职责拆分到子目录。跨功能共享的接口和类型
放到 `src/lib/types/`，并从 `src/lib/index.ts` 导出需要公开给应用逻辑使用的 API。
类型的具体写法和导出规则见 [types/README.md](types/README.md)。

如果功能需要平台差异实现，应在功能目录下定义 provider 接口，并分别实现 Web 与
Tauri provider；应用通过一个稳定 API 使用 provider，不直接在业务代码中判断平台。
默认实现应在 `src/main.ts` 初始化或公开注入中注册，私有注入可在公开注入之后替换。
新增或调整 API 时，同时补充本页或对应功能文档中的使用示例。

`injections/` 默认导出 `getInjections()`。调用时会使用 Vite 的懒加载导入，
动态加载 `inject/public/` 和 `inject/private/` 下的 TypeScript 模块，并返回按
公开优先、目录内按路径排序的 `{ path, run }` 列表。调用方可以按自己的业务逻辑
执行这些注入：

```ts
import getInjections, { type InjectionContext } from "./injections";

const injections = await getInjections();
const context: InjectionContext = { app };
for (const injection of injections) {
  await injection.run(context);
}
```

`runInjections(context)` 也可用于按默认顺序执行全部模块。注入模块必须默认导出
接收 `InjectionContext` 的函数。

新增注入模块时，在 `inject/public/` 或 `inject/private/` 中添加 TypeScript 文件，
默认导出 `(context: InjectionContext) => void | Promise<void>` 函数。加载器会自动发现
`.ts` 文件，无需维护注册表；如需增加注入上下文字段，应在
`src/lib/types/injection.ts` 更新 `InjectionContext` 并同步更新注入目录文档。
详细步骤见 [公开注入说明](../../inject/public/README.md) 和
[私有注入说明](../../inject/private/README.md)。

## 日志 API

`types/` 集中定义跨功能共享的类型。`log/` 存放日志 API 和具体平台 provider；
应用入口通过 `registerDefaultLogProvider()` 注册默认实现，私有注入可在此基础上
替换 provider。

```ts
import { openLogFile } from "./log";

const log = await openLogFile();
await log.note("Application started");
await log.warn("A recoverable issue occurred");
await log.error("An operation failed");
```

新增日志后端时，实现 `LogProvider`，并通过 `registerLogProvider(provider)` 注册；
`IConsole` 的方法与 `LogLevel` 定义在 `src/lib/types/log.ts`。若新增级别，需同步更新
该类型、Web/Tauri provider、Rust command 的 `LogLevel`，以及本页的调用示例。
