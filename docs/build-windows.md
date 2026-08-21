# Windows 打包指南（含 Rust 安装到 D:\Env\Rustc）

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

