# OpenCode Go Usage — Credits 用量查询小工具

一个基于 **Tauri 2（Rust 后端 + 系统原生 WebView）** 的轻量跨平台桌面小挂件，
用于随时查看 [OpenCode Go](https://opencode.ai) 的 Credits 用量（滚动 / 周 / 月三个时间窗的已用百分比与重置时间）。

- 体积小（数 MB）、内存占用远低于 Electron（不捆绑 Chromium）
- **GUI 透明无边框小挂件** + **命令行 CLI** 两种模式
- 系统托盘常驻，右键菜单显示滚动/周/月额度百分比，左键 toggle 显示/隐藏
- 默认每 10 分钟自动刷新（可配置 1/2/5/10/30/60 分钟或纯手动）
- API Key 仅保存在 Rust 后端内存与本地混淆后的 config 中，绝不传给 WebView 明文

---

## 目录

1. [通用前置条件](#一通用前置条件)
2. [Windows 打包指南](#二windows-打包指南含-rust-安装到-denvrustc)
3. [Linux 打包指南](#三linux-打包指南)
4. [macOS 打包指南](#四macos-打包指南)
5. [各平台产出物汇总](#五各平台产出物汇总)
6. [使用方式](#六使用方式)
7. [数据与配置](#七数据与配置)
8. [容错行为](#八容错行为)
9. [技术栈与结构](#九技术栈与结构)
10. [单元测试](#十单元测试)

---

## 一、通用前置条件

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

---

## 二、Windows 打包指南（含 Rust 安装到 D:\Env\Rustc）

> 项目开发机为 Windows，且按要求 **Rust 不装 C 盘**，统一安装到 **`D:\Env\Rustc`**。

### 2.1 安装 Node.js

1. 从 [https://nodejs.org](https://nodejs.org) 下载 Windows x64 LTS 安装包（`node-v20.x.x-x64.msi`）。
2. 安装时勾选 “Add to PATH”，其余默认。
3. 验证：

```powershell
node --version
npm --version
```

### 2.2 安装 Visual Studio C++ Build Tools（必须）

Rust 的 `x86_64-pc-windows-msvc` 工具链需要 Microsoft MSVC 链接器。

1. 下载 **Visual Studio Build Tools**：[https://visualstudio.microsoft.com/visual-cpp-build-tools/](https://visualstudio.microsoft.com/visual-cpp-build-tools/)
2. 安装器中选择（勾选这两个工作负载即可，不必安装完整 VS IDE）：
   - **Desktop development with C++（使用 C++ 的桌面开发）**
3. 验证（打开 “Developer PowerShell for VS 2022” 或普通 PowerShell）：

```powershell
where.exe link.exe
# 应能找到类似 C:\Program Files\Microsoft Visual Studio\2022\...\link.exe
```

### 2.3 安装 Rust 工具链到 D:\Env\Rustc（关键：不装 C 盘）

> **核心思路**：先设置 `RUSTUP_HOME` 与 `CARGO_HOME` 两个环境变量指向 D 盘，再运行 rustup 安装器。

#### 方式 A：图形界面安装 + 环境变量（推荐，直观）

1. 下载 Windows 安装器：[https://rustup.rs](https://rustup.rs) → `rustup-init.exe`。
2. 先配置环境变量（PowerShell，**管理员**运行）：

```powershell
# 工具链本体（rustc/cargo/标准库等）放到 D:\Env\Rustc
[Environment]::SetEnvironmentVariable("RUSTUP_HOME", "D:\Env\Rustc\.rustup", "User")
# cargo 的安装目录（bin、registry 缓存等）
[Environment]::SetEnvironmentVariable("CARGO_HOME",  "D:\Env\Rustc\.cargo",  "User")

# cargo bin 加入 PATH
$oldPath = [Environment]::GetEnvironmentVariable("Path","User")
if ($oldPath -notlike "*D:\Env\Rustc\.cargo\bin*") {
  [Environment]::SetEnvironmentVariable("Path", "$oldPath;D:\Env\Rustc\.cargo\bin", "User")
}
```

3. **关闭当前 PowerShell 重新打开**（让环境变量生效），然后运行：

```powershell
.\rustup-init.exe -y --default-toolchain stable --profile minimal
```

4. 验证安装位置确实在 D 盘：

```powershell
where.exe rustc
# 应显示 D:\Env\Rustc\.cargo\bin\rustc.exe

rustc --version
cargo --version
rustup show
```

#### 方式 B：纯命令行一键安装（环境变量 + 安装器）

在 **管理员 PowerShell** 中依次执行：

```powershell
# 1) 设置环境变量（指向 D:\Env\Rustc）
[Environment]::SetEnvironmentVariable("RUSTUP_HOME", "D:\Env\Rustc\.rustup", "User")
[Environment]::SetEnvironmentVariable("CARGO_HOME",  "D:\Env\Rustc\.cargo",  "User")
$p = [Environment]::GetEnvironmentVariable("Path","User")
[Environment]::SetEnvironmentVariable("Path", "$p;D:\Env\Rustc\.cargo\bin", "User")

# 2) 重新加载当前进程的 PATH（本窗口立即可用）
$env:RUSTUP_HOME = "D:\Env\Rustc\.rustup"
$env:CARGO_HOME  = "D:\Env\Rustc\.cargo"
$env:Path += ";D:\Env\Rustc\.cargo\bin"

# 3) 下载并安装（默认稳定版 + MSVC 工具链）
Invoke-WebRequest -Uri https://win.rustup.rs/x86_64 -OutFile $env:TEMP\rustup-init.exe
& $env:TEMP\rustup-init.exe -y --default-toolchain stable --profile minimal --default-host x86_64-pc-windows-msvc

# 4) 验证
rustc --version
cargo --version
where.exe rustc
```

> ⚠️ **如果忘了先设置 `RUSTUP_HOME`/`CARGO_HOME`**，rustup 会默认安装到
> `C:\Users\<你>\.rustup` 与 `C:\Users\<你>\.cargo`。
> 此时最干净的做法是：卸载旧工具链（`rustup self uninstall`）、删除残留目录，
> 再按上面步骤重新安装。

### 2.3.1 下载慢？用国内镜像加速（强烈推荐）

`rustup-init.exe` 只是个“安装器”，真正慢的是它从国外 `static.rust-lang.org`
下载 Rust 工具链的过程。解决办法是 **先写好代理配置 / 镜像环境变量，再运行安装器**。

#### 方案一：rsproxy（字节跳动，最快最推荐）

```powershell
# 1) 设置镜像环境变量（管理员 PowerShell，装到 D:\Env\Rustc 的变量照旧先设好）
$env:RUSTUP_DIST_SERVER = "https://rsproxy.cn"
$env:RUSTUP_UPDATE_ROOT = "https://rsproxy.cn/rustup"

# 2) 再运行安装器（工具链会从 rsproxy.cn 下载，速度飞快）
.\rustup-init.exe -y --default-toolchain stable --profile minimal

# 3) 安装后配置 cargo 国内源（一劳永逸，以后 cargo build 也快）
$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { "$env:USERPROFILE\.cargo" }
New-Item -ItemType Directory -Force -Path $cargoHome | Out-Null
@'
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
'@ | Set-Content -Path "$cargoHome\config.toml" -Encoding UTF8

# 4) 验证
rustc --version
cargo --version
```

> 注意：上面第 3 步写到的是 `D:\Env\Rustc\.cargo\config.toml`
> （因为本项目 `CARGO_HOME` 指向 D 盘）。以后 `cargo build` 拉取 crate
> 也会走 rsproxy 国内源，不会再慢。

#### 方案二：清华 TUNA 镜像

```powershell
$env:RUSTUP_DIST_SERVER = "https://mirrors.tuna.tsinghua.edu.cn/rustup"
$env:RUSTUP_UPDATE_ROOT = "https://mirrors.tuna.tsinghua.edu.cn/rustup/rustup"
.\rustup-init.exe -y --default-toolchain stable --profile minimal
```

cargo 源配置（`config.toml`）：

```toml
# 替换 crates.io 为清华源
[source.crates-io]
replace-with = "tuna"

[source.tuna]
registry = "sparse+https://mirrors.tuna.tsinghua.edu.cn/crates.io-index/"
```

#### 方案三：中科大 USTC 镜像

```powershell
$env:RUSTUP_DIST_SERVER = "https://mirrors.ustc.edu.cn/rust-static"
$env:RUSTUP_UPDATE_ROOT = "https://mirrors.ustc.edu.cn/rust-static/rustup"
.\rustup-init.exe -y --default-toolchain stable --profile minimal
```

cargo 源配置（`config.toml`）：

```toml
[source.crates-io]
replace-with = "ustc"

[source.ustc]
registry = "sparse+https://mirrors.ustc.edu.cn/crates.io-index/"
```

#### 方案四：已开始下载但卡住 / 想换个快源重装

如果已经装了一半（工具链目录里是半成品），先清理再换源重装：

```powershell
rustup self uninstall -y           # 卸载 rustup
# 手动删除残留目录（如果存在）
Remove-Item -Recurse -Force "D:\Env\Rustc\.rustup"    -ErrorAction SilentlyContinue
Remove-Item -Recurse -Force "D:\Env\Rustc\.cargo"     -ErrorAction SilentlyContinue
```

然后设置上面的镜像环境变量，重新运行 `rustup-init.exe` 即可。

> 小提示：`--profile minimal` 只装 rustc/cargo/rustdoc 等必需组件，
> 比默认 `default` profile 少下载约一半内容，本项目开发足够用。

#### 方案五：彻底不用 rustup —— 单文件离线整包一次下完（aria2 加速）

如果连镜像源的 rustup 都觉得慢，最直接的办法是：**rustup 根本不是必需的**。
Rust 官方每个版本都会发布一个 **standalone 独立安装包**（一个 `.tar.xz` 文件，
里面已包含完整工具链），用 aria2 多线程一次拉完即可。

- 文件名：`rust-<版本>-x86_64-pc-windows-msvc.tar.xz`
- 大小：约 **173 MB**（单文件），含 `rustc`、`cargo`、`rustdoc`、`clippy` 等全部组件
- 本项目只需要 `rustc` 和 `cargo`，**完全够用**，不装 rustup 也能开发 / 打包

**Step 1 —— 查当前最新稳定版本号**

浏览器打开（或 PowerShell 里 `Invoke-WebRequest`）：

```
https://rsproxy.cn/dist/channel-rust-stable.toml
# 或 https://static.rust-lang.org/dist/channel-rust-stable.toml
```

找到 `[pkg.rust]` 段里的 `version = "1.97.1 ..."`，版本号就是 `1.97.1`（示例）。

**Step 2 —— 用 aria2 16 线程下载（PowerShell）**

先装 aria2（任选其一）：

```powershell
# winget（Windows 自带包管理器）
winget install -e --id aria2.aria2

# 或 scoop
scoop install aria2

# 或 chocolatey
choco install aria2 -y
```

再下载（把 `1.97.1` 换成上一步查到的版本号）：

```powershell
cd D:\Env\Rustc

# 首选 rsproxy 镜像（国内 CDN 已缓存此文件，实测可完整下载）
aria2c -x 16 -s 16 -k 1M ^
  -d . -o rust-1.97.1-x86_64-pc-windows-msvc.tar.xz ^
  "https://rsproxy.cn/dist/rust-1.97.1-x86_64-pc-windows-msvc.tar.xz"

# 备选：官方源（配合 aria2 多线程同样可行，镜像失败时使用）
aria2c -x 16 -s 16 -k 1M ^
  -d . -o rust-1.97.1-x86_64-pc-windows-msvc.tar.xz ^
  "https://static.rust-lang.org/dist/rust-1.97.1-x86_64-pc-windows-msvc.tar.xz"
```

没有 aria2 的话，也可以直接在浏览器 / IDM（Internet Download Manager）里粘贴上面的 URL，
IDM 会 8/16 线程把整包一次下完，比 rustup 强得多。

> GNU 用户（不用 MSVC 的情况）对应文件是
> `rust-<版本>-x86_64-pc-windows-gnu.tar.gz`（约 560 MB），本文档不推荐该项目使用。

**Step 3 —— 安装**

包内自带官方 `install.sh`（需要在 Git Bash / MSYS2 里运行），但更省事的是**直接解压使用**：

```powershell
# 方式甲：7-Zip 解压后直接用（推荐，零脚本依赖）
# 1) 右键 rust-1.97.1-x86_64-pc-windows-msvc.tar.xz → 7-Zip → 解压一次得 .tar
# 2) 再对 .tar 解压一次，得到目录 rust-1.97.1-x86_64-pc-windows-msvc
# 3) 把整个目录放到 D:\Env\Rustc 下（最终路径类似）：
#    D:\Env\Rustc\rust-1.97.1-x86_64-pc-windows-msvc\
# 4) 把下面两个目录加入用户 PATH：
$ver = "1.97.1"
$base = "D:\Env\Rustc\rust-$ver-x86_64-pc-windows-msvc"
$oldPath = [Environment]::GetEnvironmentVariable("Path","User")
[Environment]::SetEnvironmentVariable(
    "Path",
    "$oldPath;$base\rustc\bin;$base\cargo\bin",
    "User"
)
```

```powershell
# 方式乙：Git Bash 里跑官方安装脚本（想“像安装软件一样”安装时用）
cd /d/Env/Rustc
bash ./rust-1.97.1-x86_64-pc-windows-msvc/install.sh --prefix=/d/Env/Rustc --without=rust-docs
```

**Step 4 —— 验证（重新打开 PowerShell 后）**

```powershell
rustc --version
cargo --version
where.exe rustc
# 应显示 D:\Env\Rustc\rust-1.97.1-x86_64-pc-windows-msvc\rustc\bin\rustc.exe
```

**standalone 包和 rustup 的区别（注意）**

| 特性 | standalone 包（本方案） | rustup 管理 |
|------|------------------------|-------------|
| 安装方式 | 下载一个 tar.xz，解压即用 | 多文件逐个下载 |
| 升级 | 手动下载新版本 tar.xz 替换目录 | `rustup update` 自动 |
| 多目标平台 | 无（每个平台一个包） | `rustup target add ...` 可加 |
| rustfmt / clippy | clippy 已含；rustfmt 在 `rustfmt-preview` 组件 | 均可用 |
| 本项目够用 | ✅ 够用（只需要 rustc + cargo） | ✅ |

> 本项目按《技术需求》只依赖 `rustc` + `cargo`，standalone 包最省心；
> 若以后需要 `rustup target add`（例如交叉编译到 ARM），再回来用方案一装 rustup 即可。

### 2.4 安装 WebView2 Runtime（一般已自带）

- Windows 10/11 通常已内置 **WebView2 Runtime (Evergreen)**。
- 如缺失（企业精简系统 / Server Core），从微软官网下载安装：
  [https://developer.microsoft.com/microsoft-edge/webview2/](https://developer.microsoft.com/microsoft-edge/webview2/)
- 验证：本机存在带标准 WebView2 的 Edge，或运行打包后的 exe 能正常弹出窗口即可。

### 2.5 安装前端依赖并打包

在 PowerShell（**当前用户**即可，无需管理员）：

```powershell
cd opencode-go-usage
npm install

# 开发模式：透明无边框、总在最前、可拖动的小挂件
npm run tauri dev

# 生产打包：产出 nsis 安装包 + msi 安装包 + 独立 exe
npm run tauri build
```

也可显式指定 Windows 目标：

```powershell
npm run tauri build -- --bundles nsis,msi
# 或只要其中一个
npm run tauri build -- --bundles nsis
```

### 2.6 Windows 产物位置

打包完成后，所有产物位于 `src-tauri\target\release\`：

| 产物           | 路径                                               | 说明                                              |
| -------------- | -------------------------------------------------- | ------------------------------------------------- |
| 独立可执行文件 | `src-tauri\target\release\opencode-go-usage.exe` | 免安装，可直接双击（不带 WebView2，依赖系统自带） |
| NSIS 安装包    | `src-tauri\target\release\bundle\nsis\*.exe`     | 图形化安装向导，可卸载，推荐分发                  |
| MSI 安装包     | `src-tauri\target\release\bundle\msi\*.msi`      | 适合企业批量部署 / 组策略分发                     |

> 当前 `src-tauri/tauri.conf.json` 的 `bundle.targets` 已配置为 `["nsis", "msi"]`，
> 直接跑 `npm run tauri build` 即可产出以上全部。

### 2.7 Windows 常见问题

| 现象                                      | 处理                                                                                                                              |
| ----------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------- |
| `error: linker 'link.exe' not found`    | 未安装 Build Tools，或未在 “Desktop development with C++” 中勾选 MSVC v143 与 Windows 10/11 SDK。装好后**重新打开**终端。 |
| `error MSB...` / 找不到 SDK             | Build Tools 安装器里补装 “Windows 10/11 SDK”。                                                                                  |
| rustc 出现在 C 盘                         | 说明`RUSTUP_HOME`/`CARGO_HOME` 未生效。重新设置环境变量 → 重开终端 → 重新安装。                                             |
| `npm run tauri build` 卡在下载 NSIS/WiX | 首次打包需联网下载 NSIS、WiX 工具；重试一次或使用本教程本节的`--bundles` 指定目标。                                             |
| 透明窗口在远程桌面下显示黑边              | Windows 远程桌面/某些旧显卡驱动对透明窗口支持有限，属平台限制，本地使用正常。                                                     |
| 杀毒软件误报                              | 未签名的自打包 exe 偶尔被误报。可加白名单，或配置代码签名证书（见 2.8）。                                                         |

### 2.8 Windows 代码签名（可选，发布用）

发布给他人时建议签名，避免 SmartScreen “未知发布者” 提示：

1. 准备代码签名证书（组织购买 OV/EV，或个人测试用自签名证书）。
2. 在 `src-tauri/tauri.conf.json` 的 `bundle.windows` 中配置：

```json
"bundle": {
  "targets": ["nsis", "msi"],
  "windows": {
    "certificateThumbprint": "你的证书指纹",
    "digestAlgorithm": "sha256",
    "timestampUrl": "http://timestamp.digicert.com"
  }
}
```

3. 重新 `npm run tauri build` 即可对 exe/安装包签名。

---

## 三、Linux 打包指南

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

## 四、macOS 打包指南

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

## 五、各平台产出物汇总

| 平台    | 命令行                                            | 主要产物                                    | 推荐分发格式         |
| ------- | ------------------------------------------------- | ------------------------------------------- | -------------------- |
| Windows | `npm run tauri build -- --bundles nsis,msi`     | `.exe` / NSIS `.exe` / `.msi`         | NSIS 安装包          |
| Linux   | `npm run tauri build -- --bundles deb,appimage` | 二进制 /`.deb` / `.rpm` / `.AppImage` | AppImage（单文件）   |
| macOS   | `npm run tauri build -- --bundles app,dmg`      | `.app` / `.dmg`                         | DMG（签名 + 公证后） |

> 项目 `tauri.conf.json` 当前默认 `"targets": ["nsis", "msi"]`（以 Windows 为一级目标）。
> 在 Linux / macOS 上打包前请按第三、四节把 `targets` 改为对应平台目标，或直接用 `--bundles` 参数覆盖。

---

## 六、使用方式

### GUI 小挂件

- 首次启动显示 **设置卡片**：填写 `OPENCODE_API_KEY` → 保存并查询
- 顶部约 40px 区域可 **按住拖动** 挂件；位置自动记忆，重启恢复
- 挂件右键 → 自定义菜单：刷新 / 隐藏到托盘 / 退出
- 关闭按钮（✕）→ 拦截为 **隐藏到托盘**（不真正退出）
- 托盘图标：
  - **左键单击**：显示/隐藏挂件 toggle
  - **右键菜单**：滚动额度 / 周额度 / 月额度百分比（纯展示）、刷新、显示窗口、退出
- 主题：深色 / 浅色 / 跟随系统（点击挂件上的 ◐ 按钮或设置区切换）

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

---

## 七、数据与配置

配置目录（`dirs::config_dir() + "/opencode-go-usage/"`）：

| 平台    | 路径                                                 |
| ------- | ---------------------------------------------------- |
| Windows | `%APPDATA%\opencode-go-usage\`                     |
| macOS   | `~/Library/Application Support/opencode-go-usage/` |
| Linux   | `~/.config/opencode-go-usage/`                     |

`config.json` 示例：

```json
{
  "api_key_enc": "<XOR+Base64 混淆后的 Key，非强加密>",
  "auto_refresh": true,
  "refresh_seconds": 600,
  "theme": "auto",
  "window": { "x": 120, "y": 80 }
}
```

安全说明：

- API Key 以 **XOR + Base64 简单混淆** 写入本地，仅防止随手查看，**不是银行级加密**
- Key 永远只存在于 Rust 后端内存；前端仅拿到 `has_key` 布尔值，拿不到明文；不会写日志 / stdout / 崩溃上报
- Unix 系统下 config 权限自动设为 `0600`

---

## 八、容错行为

| 场景                                                        | 表现                                                                       |
| ----------------------------------------------------------- | -------------------------------------------------------------------------- |
| 接口只返回部分窗口（如仅 weekly）、出现未知窗口（daily 等） | 动态遍历`usage` 键，按 rolling/weekly/monthly 优先级排序，未知键保留展示 |
| `percent` 缺失或非数字                                    | 该窗口显示`—`，不崩溃                                                   |
| `resetsAt` 缺失                                           | 不显示重置时间                                                             |
| 顶层`usage` 缺失 / 非 JSON                                | 显示原始文本 + “字段未识别”提示                                          |
| `status != ok`                                            | 卡片黄标 “状态异常(<status></status>)”，托盘条目追加 `⚠`              |
| 401/403                                                     | “API Key 无效或已被禁用，请到设置中检查”                                 |
| 429                                                         | “请求过于频繁，请稍后刷新”                                               |
| 5xx                                                         | “OpenCode Go 服务暂时不可用(<code></code>)”                              |
| 断网/DNS/超时                                               | “网络连接失败，请检查网络”                                               |
| 响应非 JSON                                                 | “接口返回了无法识别的数据” + 折叠原始内容                                |

---

## 九、技术栈与结构

```
opencode-go-usage/
├── package.json              # @tauri-apps/cli, vite 等
├── vite.config.js            # 前端构建（root = src）
├── README.md
├── src/
│   ├── index.html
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
        ├── tray.rs           # 托盘三条目 + Tooltip + 事件
        ├── window.rs         # 透明无边框置顶挂件 + 位置记忆
        ├── cli.rs            # 参数解析 + CLI 分支
        └── lib.rs            # 组装 + setup + 命令 + 定时器
```

多模块结构对齐《技术需求》§7/§8。

---

## 十、单元测试

各平台通用：

```bash
cd src-tauri
cargo test
```

覆盖：配置混淆往返、真实响应解析顺序、percent 缺失、usage 缺失、未知窗口、绝对值字段、错误文案映射。
