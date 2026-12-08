# Tauri 附加资源

将需要随桌面应用分发的文件放在此目录。Tauri 配置会将目录内容打包到应用资源
目录下的 `resources/` 路径中。

Rust 侧可使用 `app.path().resolve("resources/<文件路径>", BaseDirectory::Resource)`
解析资源路径；前端可通过 `@tauri-apps/api/core` 调用项目提供的 `read_resource`
命令读取文件内容：

```ts
import { invoke } from "@tauri-apps/api/core";

const bytes = await invoke<number[]>("read_resource", { path: "example.txt" });
const text = new TextDecoder().decode(new Uint8Array(bytes));
```

`path` 是相对于 `resources/` 的相对路径，不要传入绝对路径或 `..` 路径段。

## 新增资源

直接在此目录添加文件或子目录即可。Tauri bundle 会递归打包 `resources/`，并保留
目录结构，无需逐个修改配置。例如，添加 `resources/data/default.json` 后，运行时
以 `data/default.json` 读取：

```ts
const bytes = await invoke<number[]>("read_resource", { path: "data/default.json" });
const value = JSON.parse(new TextDecoder().decode(new Uint8Array(bytes)));
```

若新增的是资源访问接口而非单纯文件，在 `src-tauri/lib/resources/mod.rs` 实现逻辑，
并在 `src-tauri/src/lib.rs` 的 `generate_handler!` 注册 command；如实现还要调用受限的
Tauri 插件 API，再按该插件要求更新 capability 配置，并同步更新本说明中的调用示例。
不要将密钥或其他需要保密的内容作为附加资源发布。
