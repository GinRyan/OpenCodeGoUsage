# OpenCode Go Usage

一个基于 **Tauri 2（Rust 后端 + 系统原生 WebView）** 的轻量跨平台桌面小挂件，
用于随时查看 [OpenCode Go](https://opencode.ai) 的 Credits 用量（滚动 / 周 / 月三个时间窗的已用百分比与重置时间）。

## ✨ 功能特性

- **轻量跨平台**：体积小（数 MB），内存占用远低于 Electron（不捆绑 Chromium）
- **双模式**：GUI 透明无边框小挂件 + 命令行 CLI 两种使用方式
- **系统托盘常驻**：右键菜单显示滚动 / 周 / 月额度百分比，一键刷新、显示/隐藏、关于、退出；左键单击 toggle 显示/隐藏
- **自动刷新**：默认每 10 分钟自动刷新，可配置 1 / 2 / 5 / 10 / 30 / 60 分钟或纯手动
- **安全存储**：API Key 仅保存在 Rust 后端内存与本地混淆后的 config 中，绝不传给 WebView 明文
- **多主题**：深色 / 浅色 / 跟随系统
- **容错友好**：对接口返回缺失、异常状态、网络错误等均有友好提示
- **开源免费**：基于 MIT 协议开源，点击托盘「关于」查看详细信息

## 🚀 快速开始

### GUI 小挂件

- 首次启动显示设置卡片：填写你的 OpenCode API Key → 保存并查询
- 顶部区域可 **按住拖动** 挂件，位置自动记忆
- 挂件右键 → 自定义菜单：刷新 / 隐藏到托盘 / 退出
- 关闭按钮（✕）→ 隐藏到托盘（不真正退出）
- 托盘右键菜单：查看各额度百分比、刷新、显示窗口、**关于**、退出

### 命令行 CLI

```bash
opencode-go-usage                              # 启动 GUI（无参数）
opencode-go-usage --cli                        # 读配置 → 查询一次 → 打印表格后退出
opencode-go-usage --cli --json                 # 输出 UsageData JSON（含 windows 与 raw）
opencode-go-usage --cli --key sk-xxx           # 临时指定 Key 查询（不覆盖已存配置）
opencode-go-usage --set-key sk-xxx             # 写入配置并退出（供脚本初始化）
opencode-go-usage --cli --interval 300         # CLI 定时打印（每 300 秒一次）
opencode-go-usage --version                    # 打印版本
opencode-go-usage --help                       # 打印帮助
```

CLI 文本输出示例：

```
OpenCode Go Usage
滚动额度 : 24%    (重置于 2026-08-20 05:38)
周额度   : 50%    (重置于 2026-08-24 00:00)
月额度   : 14%    (重置于 2026-09-18 01:23)
更新时间 : 2026-08-20 10:30:00
```

退出码：成功 `0` / 查询失败 `1` / 未配置 Key `2` / 参数错误 `3`。

## 📄 构建文档

详细的各平台构建打包指南见 `docs/` 目录：

- [通用构建前置条件](./docs/build-common.md)
- [Windows 打包指南](./docs/build-windows.md)
- [Linux 打包指南](./docs/build-linux.md)
- [macOS 打包指南](./docs/build-macos.md)
- [各平台产出物汇总](./docs/build-outputs.md)

## ⚙️ 数据与配置

配置目录（`dirs::config_dir() + "/opencode-go-usage/"`）：

| 平台    | 路径                                                 |
| ------- | ---------------------------------------------------- |
| Windows | `%APPDATA%\opencode-go-usage\`                     |
| macOS   | `~/Library/Application Support/opencode-go-usage/` |
| Linux   | `~/.config/opencode-go-usage/`                     |

`config.json` 结构：

```json
{
  "api_key_enc": "<XOR+Base64 混淆后的 Key，非强加密>",
  "auto_refresh": true,
  "refresh_seconds": 600,
  "theme": "auto",
  "window": { "x": 120, "y": 80 }
}
```

**安全说明**：

- API Key 以 **XOR + Base64 简单混淆** 写入本地，仅防止随手查看，**不是银行级加密**
- Key 永远只存在于 Rust 后端内存；前端仅拿到 `has_key` 布尔值，拿不到明文；不会写日志 / stdout / 崩溃上报
- Unix 系统下 config 权限自动设为 `0600`

## 🧩 容错行为

| 场景                                                        | 表现                                                                       |
| ----------------------------------------------------------- | -------------------------------------------------------------------------- |
| 接口只返回部分窗口（如仅 weekly）、出现未知窗口（daily 等） | 动态遍历`usage` 键，按 rolling/weekly/monthly 优先级排序，未知键保留展示 |
| `percent` 缺失或非数字                                    | 该窗口显示`—`，不崩溃                                                   |
| `resetsAt` 缺失                                           | 不显示重置时间                                                             |
| 顶层`usage` 缺失 / 非 JSON                                | 显示原始文本 + “字段未识别”提示                                          |
| `status != ok`                                            | 卡片黄标 “状态异常”，托盘条目追加 `⚠`                                   |
| 401/403                                                     | “API Key 无效或已被禁用，请到设置中检查”                                 |
| 429                                                         | “请求过于频繁，请稍后刷新”                                               |
| 5xx                                                         | “OpenCode Go 服务暂时不可用”                                             |
| 断网/DNS/超时                                               | “网络连接失败，请检查网络”                                               |
| 响应非 JSON                                                 | “接口返回了无法识别的数据” + 折叠原始内容                                |

## 🛠 技术栈与结构

```
opencode-go-usage/
├── package.json              # @tauri-apps/cli, vite 等
├── vite.config.js            # 前端构建（root = src）
├── README.md
├── src/
│   ├── index.html
│   ├── about.html            # 关于窗口（版本 / 作者 / 开源协议）
│   ├── style.css             # 深/浅主题、毛玻璃、进度条、无边框挂件样式
│   └── main.js               # invoke 查询/设置、渲染、事件监听
└── src-tauri/
    ├── Cargo.toml
    ├── tauri.conf.json       # transparent/alwaysOnTop/skipTaskbar 等窗口属性
    ├── build.rs
    ├── icons/                # 多尺寸 .ico/.png/.icns（三平台图标）
    └── src/
        ├── main.rs
        ├── config.rs         # load/save config + 混淆/解混淆 Key
        ├── usage.rs          # UsageData 模型 + usage API 调用解析
        ├── tray.rs           # 托盘菜单（额度 / 刷新 / 显示 / 关于 / 退出）
        ├── window.rs         # 透明无边框置顶挂件 + 位置记忆 + 关于窗口
        ├── cli.rs            # 参数解析 + CLI 分支
        └── lib.rs            # 组装 + setup + 命令 + 定时器
```

## ✅ 单元测试

各平台通用：

```bash
cd src-tauri
cargo test
```

覆盖：配置混淆往返、真实响应解析顺序、percent 缺失、usage 缺失、未知窗口、绝对值字段、错误文案映射。

## 📜 开源协议

本项目基于 **MIT 协议** 开源。更多信息请查看 [LICENSE](./LICENSE)。

开源地址：<https://github.com/GinRyan/OpenCodeGoUsage>
