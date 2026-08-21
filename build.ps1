# ============================================================
#  OpenCode Go Usage - 一键构建脚本 (PowerShell)
#  功能: 检查环境 + 装依赖 + Tauri NSIS 打包 + 实时日志
#  用法: 右键 -> 使用 PowerShell 运行；或
#        powershell -ExecutionPolicy Bypass -File .\build.ps1
# ============================================================

$ErrorActionPreference = "Stop"
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8

$ProjectDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$Bundle     = "nsis"
$LogFile    = Join-Path $ProjectDir "tauri-build.log"

Set-Location $ProjectDir

Write-Host ""
Write-Host "============================================================" -ForegroundColor Cyan
Write-Host "  OpenCode Go Usage - 一键构建脚本" -ForegroundColor Cyan
Write-Host "  目标: Tauri NSIS 安装程序" -ForegroundColor Cyan
Write-Host "============================================================" -ForegroundColor Cyan
Write-Host ""

# ------------------- 1. 环境检查 -------------------
Write-Host "[1/4] 检查环境依赖..." -ForegroundColor Yellow
$missing = @()
foreach ($cmd in "node","npm","cargo") {
    if (-not (Get-Command $cmd -ErrorAction SilentlyContinue)) { $missing += $cmd }
}
if ($missing.Count -gt 0) {
    Write-Host ""
    Write-Host "[错误] 缺少依赖: $($missing -join ', ')" -ForegroundColor Red
    Write-Host "请先安装 Node.js 和 Rust (https://rustup.rs)" -ForegroundColor Red
    Read-Host "按回车退出"; exit 1
}
Write-Host "       [OK] Node.js 与 Rust 已安装" -ForegroundColor Green

# 额外验证：cargo 能否真正运行（rustup 是否配置了默认工具链）
& cargo --version *> $null
if ($LASTEXITCODE -ne 0) {
    Write-Host ""
    Write-Host "[错误] cargo 无法运行：未配置 rustup 默认工具链。" -ForegroundColor Red
    Write-Host "      请先执行:  rustup default stable" -ForegroundColor Yellow
    Write-Host "      (会下载最新稳定版 Rust 并设为默认，之后重新运行本脚本)" -ForegroundColor DarkGray
    Read-Host "按回车退出"; exit 1
}
Write-Host "       [OK] cargo 可正常运行 ($((& cargo --version))) " -ForegroundColor Green
Write-Host ""

# ------------------- 2. 安装依赖 -------------------
Write-Host "[2/4] 安装 npm 依赖 (npm i)..." -ForegroundColor Yellow
& npm i
if ($LASTEXITCODE -ne 0) {
    Write-Host "[错误] npm i 失败，请检查网络或镜像源 (建议 npmmirror)。" -ForegroundColor Red
    Read-Host "按回车退出"; exit 1
}
Write-Host "       [OK] npm 依赖就绪" -ForegroundColor Green
Write-Host ""

# ------------------- 3. 修复 Tauri CLI 原生绑定 -------------------
Write-Host "[3/4] 检查 Tauri CLI 原生绑定..." -ForegroundColor Yellow
$cliOk = $true
try { node -e "require('@tauri-apps/cli')" 2>$null | Out-Null } catch { $cliOk = $false }
if (-not $cliOk) {
    Write-Host "       未找到原生绑定，安装 @tauri-apps/cli-win32-x64-msvc..." -ForegroundColor Yellow
    & npm i -D @tauri-apps/cli-win32-x64-msvc
    if ($LASTEXITCODE -ne 0) {
        Write-Host "[错误] 安装 Tauri CLI 绑定失败。" -ForegroundColor Red
        Read-Host "按回车退出"; exit 1
    }
    Write-Host "       [OK] 原生绑定已安装" -ForegroundColor Green
} else {
    Write-Host "       [OK] 原生绑定已就绪" -ForegroundColor Green
}
Write-Host ""

# ------------------- 4. 构建前端 + Tauri 打包 -------------------
Write-Host "[4/4] 开始构建 (前端 + NSIS 打包)，日志实时输出并写入:" -ForegroundColor Yellow
Write-Host "        $LogFile" -ForegroundColor DarkGray
Write-Host "------------------------------------------------------------" -ForegroundColor Green
$tauriJs = Join-Path $ProjectDir "node_modules\@tauri-apps\cli\tauri.js"
# 注意: PowerShell 5.1 下如果用 $ErrorActionPreference="SilentlyContinue" + 2>&1，
# 原生命令的 stderr（即所有报错信息）会被完全吞掉，构建失败时日志为空、看不到原因。
# 这里改用 cmd /c 合并 stdout/stderr 为纯文本：既不红字刷屏，也不丢任何错误。
cmd /c "`"node`" `"$tauriJs`" build --bundles $Bundle 2>&1" | Tee-Object -FilePath $LogFile
$code = $LASTEXITCODE
Write-Host "------------------------------------------------------------" -ForegroundColor Green

if ($code -ne 0) {
    Write-Host ""
    Write-Host "[错误] 构建失败，请查看上方日志或 $LogFile" -ForegroundColor Red
    Read-Host "按回车退出"; exit 1
}

$installer = Join-Path $ProjectDir "src-tauri\target\release\bundle\nsis\opencode-go-usage_0.3.0_x64-setup.exe"
$exe       = Join-Path $ProjectDir "src-tauri\target\release\opencode-go-usage.exe"

Write-Host ""
Write-Host "============================================================" -ForegroundColor Green
Write-Host "  构建成功!" -ForegroundColor Green
Write-Host "  安装程序: $installer" -ForegroundColor Green
if (Test-Path $installer) {
    $size = [math]::Round((Get-Item $installer).Length/1MB, 2)
    Write-Host "            大小: ${size} MB" -ForegroundColor DarkGray
}
Write-Host "  主程序:   $exe" -ForegroundColor Green
Write-Host "  构建日志: $LogFile" -ForegroundColor Green
Write-Host "============================================================" -ForegroundColor Green
Write-Host ""
Read-Host "按回车退出"
exit 0
