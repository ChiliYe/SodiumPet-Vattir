# 公开注入

将可提交到 Git 的注入模块放在此目录。`example.ts` 展示了注入模块的基本写法。
Vite 会将此目录下的 TypeScript
模块打包进应用；模块路径别名为 `@inject/public/*`，可从应用逻辑或其他模块导入。

每个注入模块应默认导出一个接收 `InjectionContext` 的函数。应用启动时会先执行
公开注入，再执行本地私有注入；同一目录下按模块路径排序，支持异步函数。

## 新增注入模块

在此目录创建 `.ts` 文件并默认导出注入函数。加载器会自动发现并动态导入，无需手工
登记；函数会按文件路径排序执行。

```ts
import type { InjectionContext } from "../../src/lib";

export default async function registerFeature({ app }: InjectionContext): Promise<void> {
  app.dataset.featureEnabled = "true";
}
```

若要导出供其他代码直接调用的 helper，可在同一文件添加具名导出，并通过
`@inject/public/<文件名>` 导入。具名导出不会被自动执行。

```ts
import { helper } from "@inject/public/helper";
```

注入上下文要增加字段时，更新 `src/lib/types/injection.ts` 中的
`InjectionContext`，并同步修改依赖该字段的注入模块和文档示例。
