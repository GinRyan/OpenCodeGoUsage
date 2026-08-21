# 各平台产出物汇总

| 平台    | 命令行                                            | 主要产物                                    | 推荐分发格式         |
| ------- | ------------------------------------------------- | ------------------------------------------- | -------------------- |
| Windows | `npm run tauri build -- --bundles nsis,msi`     | `.exe` / NSIS `.exe` / `.msi`         | NSIS 安装包          |
| Linux   | `npm run tauri build -- --bundles deb,appimage` | 二进制 /`.deb` / `.rpm` / `.AppImage` | AppImage（单文件）   |
| macOS   | `npm run tauri build -- --bundles app,dmg`      | `.app` / `.dmg`                         | DMG（签名 + 公证后） |

> 项目 `tauri.conf.json` 当前默认 `"targets": ["nsis", "msi"]`（以 Windows 为一级目标）。
> 在 Linux / macOS 上打包前请按对应指南把 `targets` 改为对应平台目标，或直接用 `--bundles` 参数覆盖。
