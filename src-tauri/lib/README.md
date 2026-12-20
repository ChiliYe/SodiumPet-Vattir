# Rust 框架库

`src-tauri/src/lib.rs` 将本目录公开为 crate 根模块 `lib`。crate 内其他 Rust 文件
可以导入共享库模块：

```rust
use crate::lib::resources::read_resource;
use crate::lib::types::log::LogState;
```

应用二进制入口等独立 crate 可通过 crate 名称导入：

```rust
use sodiumpet_lib::lib::resources::read_resource;
```

## 目录约定

- `types/`：跨功能共享类型，按类型主题拆分子模块。
- `log/`：日志实现与 Tauri commands。
- `resources/`：Tauri 附加资源读取功能。

新增模块后，在对应目录的 `mod.rs` 中添加 `pub mod <模块名>;` 声明。根目录下
`mod.rs` 再导出功能目录与 `types/`。

日志状态类型定义在 `types/log.rs`；应用启动时通过 `LogState::default()` 注册状态，
并将 `log` 模块中的 commands 添加到 `generate_handler!`。

## 新增 Rust 功能模块

每项功能使用独立目录和 `mod.rs` 作为入口。例如新增 `storage` 功能：

1. 创建 `src-tauri/lib/storage/mod.rs`，在其中实现并公开功能 API 或 Tauri commands。
2. 在本目录的 `mod.rs` 添加 `pub mod storage;`。
3. 如需跨功能共享类型，创建 `types/storage.rs` 并在 `types/mod.rs` 中添加
   `pub mod storage;`；只属于该功能的类型留在 `storage/`。
4. 在 `src-tauri/src/lib.rs` 的 `generate_handler!` 注册新增 commands；需要应用状态时，
   通过 `Builder::manage(...)` 注册状态。
5. 在对应功能目录添加 README，说明用途、公开 API、导入路径、command 参数与调用例子；
   并在根 README 的目录索引中加入链接。

crate 内使用 `crate::lib::storage::...` 导入功能，或使用
`crate::lib::types::storage::...` 导入共享类型。
