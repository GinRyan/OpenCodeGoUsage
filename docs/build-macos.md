# macOS 打包指南

macOS 下 Tauri v2 使用系统自带 **WKWebView**（无需额外安装 WebView）。
打包产物为 `.app` 与 `.dmg`（当前仓库 bundle 配置中的 `icon.icns` 已就绪）。

### 4.1 安装 Xcode Command Line Tools（必须）

```bash
xcode-select --install
```

装完验证：

```bash
clang --version
pkg-config --version
```

### 4.2 安装 Rust

> 下载慢？先设镜像再安装（rsproxy）：
>
> ```bash
> export RUSTUP_DIST_SERVER="https://rsproxy.cn"
> export RUSTUP_UPDATE_ROOT="https://rsproxy.cn/rustup"
> curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
> ```

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"

# 默认 x86_64；Apple Silicon (M1/M2/M3) 机器建议同时装 aarch64（rustup 通常自动检测）
rustc --version
cargo --version
```

> 同理，macOS 也有独立整包：
> Apple Silicon 用 `rust-<版本>-aarch64-apple-darwin.tar.xz`，
> Intel 用 `rust-<版本>-x86_64-apple-darwin.tar.xz`（约 80~120MB 单文件），
> `aria2c -x 16` 一次下完，解压后直接使用或跑包内 `install.sh`。

安装后配置 crates.io 国内源（可选，加速 `cargo build`）：

```bash
mkdir -p ~/.cargo
cat > ~/.cargo/config.toml <<'EOF'
[source.crates-io]
replace-with = "rsproxy-sparse"

[source.rsproxy]
registry = "sparse+https://rsproxy.cn/index/"

[source.rsproxy-sparse]
registry = "sparse+https://rsproxy.cn/index/"

[registries.rsproxy]
index = "sparse+https://rsproxy.cn/index/"

[net]
git-fetch-with-cli = true
EOF
```

Apple Silicon 上若要打包 Universal（x86_64 + arm64）双架构，还需添加目标：

```bash
rustup target add aarch64-apple-darwin x86_64-apple-darwin
```

### 4.3 安装 Node.js

```bash
# Homebrew（推荐）
/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)"
brew install node@20
echo 'export PATH="/opt/homebrew/opt/node@20/bin:$PATH"' >> ~/.zshrc
source ~/.zshrc

node --version
npm --version
```

### 4.4 修改打包目标并构建

把 `src-tauri/tauri.conf.json` 的 `bundle.targets` 调整为 macOS 目标：

```json
"bundle": {
  "active": true,
  "targets": ["app", "dmg"]
}
```

然后：

```bash
cd opencode-go-usage
npm install
npm run tauri dev      # 开发模式
npm run tauri build    # 生产打包
```

也可显式指定：

```bash
npm run tauri build -- --bundles app
npm run tauri build -- --bundles dmg
# Universal 双架构（需先安装两个 target，见 4.2）
npm run tauri build -- --target universal-apple-darwin
```

### 4.5 macOS 产物位置

| 产物     | 路径                                                            | 说明                       |
| -------- | --------------------------------------------------------------- | -------------------------- |
| 应用包   | `src-tauri/target/release/bundle/macos/opencode-go-usage.app` | 拖入`/Applications` 使用 |
| DMG 镜像 | `src-tauri/target/release/bundle/dmg/*.dmg`                   | 图形化安装镜像，推荐分发   |

### 4.6 macOS 代码签名与公证（发布时必须）

**开发机本机调试可跳过**，但要把 `.app` / `.dmg` 分发给他人，必须签名 + 公证，否则会被 Gatekeeper 拦截。

1. 加入 Apple Developer Program（付费），在 Xcode → Settings → Accounts 登录。
2. 在 `src-tauri/tauri.conf.json` 中配置签名：

```json
"bundle": {
  "targets": ["app", "dmg"],
  "macOS": {
    "signingIdentity": "Developer ID Application: Your Name (TEAMID)"
  }
}
```

3. 配置公证环境变量后打包（Tauri v2 会在打包后自动执行 notarytool）：

```bash
export APPLE_ID="you@example.com"
export APPLE_PASSWORD="xxxx-xxxx-xxxx-xxxx"   # App 专用密码
export APPLE_TEAM_ID="TEAMID12345"
npm run tauri build
```

4. 验证签名与公证：

```bash
codesign --verify --deep --strict src-tauri/target/release/bundle/macos/opencode-go-usage.app
spctl --assess --type execute src-tauri/target/release/bundle/macos/opencode-go-usage.app
```

### 4.7 macOS 常见问题

| 现象                             | 处理                                                                                                                   |
| -------------------------------- | ---------------------------------------------------------------------------------------------------------------------- |
| `xcode-select: error`          | 先执行`xcode-select --install`，并在 Xcode 中同意许可协议（`sudo xcodebuild -license accept`）。                   |
| 打开 app 提示 “无法验证开发者” | 本机调试可右键 → 打开绕过；分发则必须签名 + 公证（见 4.6）。                                                          |
| DMG 打包卡住                     | 首次打包需联网下载 DMG 打包工具；重试或改用`--bundles app`。                                                         |
| 透明窗口边框异常                 | macOS 对透明窗口的阴影处理有限，本项目已关闭`shadow`；如仍有异常属平台限制。                                         |
| 托盘图标位置偏大/偏小            | macOS 托盘图标推荐使用模板图（黑白单色），如需深色/浅色自适应可在`icons/` 中提供 `trayTemplate.png` 并由前端指定。 |

---

