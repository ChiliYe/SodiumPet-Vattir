# TypeScript 共享类型

此目录存放多个框架功能共同使用的协议、上下文和类型定义。各功能自己的私有类型
留在对应功能目录；新类型只有在需要跨功能共享时才放在这里。

## 新增共享类型

1. 在本目录创建主题明确的文件，例如 `storage.ts`。
2. 导出需要共享的接口或类型，例如 `StorageProvider`。
3. 在 `src/lib/index.ts` 中添加类型导出，供应用逻辑从框架入口导入。
4. 在使用该类型的功能文档中，说明实现该接口和注册实现的步骤。

```ts
export interface StorageProvider {
  get(key: string): Promise<string | null>;
  set(key: string, value: string): Promise<void>;
}
```

不要把平台实现放在 `types/` 中；类型定义应描述契约，不依赖浏览器或 Tauri 运行时。

i18n 类型定义位于 `i18n.ts`，翻译键根据 `resources/i18n/zh-CN/common.ts` 推导。新增或
修改 i18n 类型时，同步更新 [i18n 接入文档](../i18n/README.md) 中的导入方式、
类型扩展方法和示例。
