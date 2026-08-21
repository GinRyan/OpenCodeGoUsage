# 通用构建前置条件

本文档适用于所有平台的通用前置条件。各平台详细打包指南请见：
- [Windows 打包指南](./build-windows.md)
- [Linux 打包指南](./build-linux.md)
- [macOS 打包指南](./build-macos.md)

---

无论在哪一个平台打包，都需要先安装以下基础工具：

| 工具          | 版本要求                  | 说明                                   |
| ------------- | ------------------------- | -------------------------------------- |
| Node.js + npm | 18+（建议 20 LTS 或更高） | 前端构建与`@tauri-apps/cli` 运行环境 |
| Rust + Cargo  | stable                    | Rust 后端编译工具链                    |
| Git           | 任意近半年版本            | 可选，用于拉取依赖（正常不强制）       |

克隆 / 进入项目并安装前端依赖：

```bash
cd opencode-go-usage
npm install          # 安装 @tauri-apps/cli、vite、@tauri-apps/api
```

首次打包前建议先做一次全量校验（可选，用于确认环境正常）：

```bash
npm run build        # 前端 Vite 构建，产出 dist/
cd src-tauri
cargo check          # 快速检查 Rust 后端能否编译
cargo test           # 运行单元测试（7 个用例）
```

> 说明：Rust 依赖在首次编译时需要联网拉取 crates.io，请保持网络畅通。
> `Cargo.lock` 已随项目提交，各平台会按同一份锁定版本构建。

