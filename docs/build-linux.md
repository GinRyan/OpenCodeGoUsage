# Linux 打包指南

Linux 下 Tauri v2 使用 **GTK3 + WebKit2GTK 4.1** 作为 WebView，需要先安装系统库；打包产物为 `deb` / `rpm` / `AppImage`。

### 3.1 安装系统依赖

**Debian / Ubuntu（22.04 及以上）**：

```bash
sudo apt update
sudo apt install -y \
  curl git \
  build-essential pkg-config \
  libssl-dev \
  libglib2.0-dev \
  libgtk-3-dev \
  libwebkit2gtk-4.1-dev \
  libayatana-appindicator3-dev \
  librsvg2-dev
```

说明：

- `libwebkit2gtk-4.1-dev`：WebView 后端（注意是 **4.1**，不是 4.0）。
- `libayatana-appindicator3-dev`：托盘图标支持（Debian/Ubuntu 默认有）。
- `librsvg2-dev`：SVG 图标渲染（Tauri 打包步骤需要）。
- `libssl-dev`：Rust 侧 `reqwest`（rustls-tls 已启用，实际不强依赖 OpenSSL，但部分系统库仍需要）。
- `build-essential pkg-config`：C 编译环境与 pkg-config 检查。

**Fedora / RHEL / CentOS Stream**：

```bash
sudo dnf install -y \
  curl git \
  gcc gcc-c++ make pkg-config \
  openssl-devel \
  glib2-devel \
  gtk3-devel \
  webkit2gtk4.1-devel \
  libayatana-appindicator3-devel \
  librsvg2-devel
```

（包名以发行版为准；`webkit2gtk4.1-devel` 若不存在可尝试 `webkitgtk4-devel`。）

**Arch Linux**：

```bash
sudo pacman -S --needed \
  base-devel \
  curl git \
  openssl \
  glib2 \
  gtk3 \
  webkit2gtk-4.1 \
  libayatana-appindicator \
  librsvg
```

### 3.2 安装 Rust

Linux 下使用 rustup 安装到用户目录 `~/.cargo` 即可（无“D 盘”限制）。

> 下载慢？先设镜像再安装（rsproxy，国内最快之一）：
>
> ```bash
> export RUSTUP_DIST_SERVER="https://rsproxy.cn"
> export RUSTUP_UPDATE_ROOT="https://rsproxy.cn/rustup"
> curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
> ```

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
# 选 1) 默认安装；装完执行：
source "$HOME/.cargo/env"
rustc --version
cargo --version
```

> 如果连 rustup 都不想用：Linux 同理有独立整包
> `rust-<版本>-x86_64-unknown-linux-gnu.tar.xz`（约 180MB 单文件），
> 可用 `aria2c -x 16 ...` 一次下完，解压后直接使用目录里的 `cargo/bin` 与 `rustc/bin`，
> 或跑包内 `install.sh --prefix=$HOME/Rustc`。

安装后再把 crates.io 换成国内源，`cargo build` 会快很多：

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

### 3.3 安装 Node.js

Debian/Ubuntu 推荐使用 NodeSource 或 nvm 获取新版 Node（系统源版本可能过旧）：

```bash
# 方式 1：nvm（推荐，用户级）
curl -o- https://raw.githubusercontent.com/nvm-sh/nvm/v0.39.7/install.sh | bash
source ~/.bashrc
nvm install 20
nvm use 20

# 方式 2：NodeSource APT 源（Debian/Ubuntu）
curl -fsSL https://deb.nodesource.com/setup_20.x | sudo -E bash -
sudo apt-get install -y nodejs
```

验证：

```bash
node --version
npm --version
```

### 3.4 修改打包目标并构建

Linux 上需要把 `src-tauri/tauri.conf.json` 的 `bundle.targets` 调整为 Linux 目标（当前仓库默认是 Windows 目标以配合一级平台）：

```json
"bundle": {
  "active": true,
  "targets": ["deb", "appimage"]
}
```

然后：

```bash
cd opencode-go-usage
npm install
npm run tauri dev      # 开发模式（需要有图形桌面会话 / X11 或 Wayland）
npm run tauri build    # 生产打包
```

可选 Linux 打包目标组合：

```bash
# 显式指定（无需改配置）
npm run tauri build -- --bundles deb
npm run tauri build -- --bundles appimage
npm run tauri build -- --bundles deb,rpm
npm run tauri build -- --bundles rpm,appimage,deb
```

AppImage 注意事项：

- AppImage 打包使用 `linuxdeploy`，Tauri CLI 会自动下载。
- 部分发行版需要 `libfuse2` 才能运行 AppImage：

  ```bash
  sudo apt install -y libfuse2   # Debian/Ubuntu 22.04+
  ```

> 生产环境推荐的轻量分发方式：分发 **AppImage**（单文件，双击运行，无需安装）。

### 3.5 Linux 产物位置

| 产物       | 路径                                                    | 说明                                |
| ---------- | ------------------------------------------------------- | ----------------------------------- |
| 独立二进制 | `src-tauri/target/release/opencode-go-usage`          | 可直接`./opencode-go-usage` 运行  |
| Debian 包  | `src-tauri/target/release/bundle/deb/*.deb`           | `sudo dpkg -i` 安装               |
| RPM 包     | `src-tauri/target/release/bundle/rpm/*.rpm`           | `sudo rpm -i` 安装（Fedora/RHEL） |
| AppImage   | `src-tauri/target/release/bundle/appimage/*.AppImage` | `chmod +x` 后双击运行             |

### 3.6 Linux 常见问题

| 现象                                | 处理                                                                                         |
| ----------------------------------- | -------------------------------------------------------------------------------------------- |
| `webkit2gtk-4.1` not found        | 系统 WebView 版本过旧；升级发行版或安装`libwebkit2gtk-4.1-dev`。                           |
| 托盘图标不显示                      | GNOME 默认不显示托盘图标，需安装`gnome-shell-extension-appindicator` 扩展；KDE/XFCE 正常。 |
| 托盘 Tooltip 不显示                 | Linux 部分桌面环境不支持 tray tooltip，属平台限制，可忽略。                                  |
| AppImage 运行报 FUSE 错误           | `sudo apt install -y libfuse2`（或发行版对应 fuse 包）。                                   |
| `tdr build` 下载 linuxdeploy 失败 | 网络原因，重试；或使用`--bundles deb` 仅打 deb 包。                                        |
| 透明窗口在 Wayland 黑屏/白边        | Wayland 对透明窗口的合成效果依赖 compositor。KDE Plasma 较好，GNOME 有限；X11 会话最稳定。   |

---

