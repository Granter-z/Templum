## 安装

**Linux 和 macOS**，在终端中运行：

```sh
curl -fsSL https://github.com/Granter-z/Templum/releases/latest/download/install.sh | sh
```

**Windows**，在 PowerShell 中运行：

```powershell
irm https://github.com/Granter-z/Templum/releases/latest/download/install.ps1 | iex
```

以上命令默认安装最新版本。如需安装当前版本，可在 `sh` 前加上 `TEMPLUM_VERSION={version}`（`curl … | TEMPLUM_VERSION={version} sh`），或在 `irm` 前运行 `$env:TEMPLUM_VERSION = "{version}"`。

## 下载说明

**安装程序**会将 Templum 安装到系统并创建快捷方式；**便携版**下载后可直接从任意目录运行。所有版本均支持内置自动更新（对于 `.deb` 或 `PKGBUILD`，Templum 会在终端中输入安装命令供你输入密码）。

| 系统 | 文件 | 类型 | 说明 |
|---|---|---|---|
| Windows x64 | `templum_{version}_x64-setup.exe` | 安装程序 | 仅当前用户安装，无需管理员权限：创建开始菜单与桌面快捷方式（`install.ps1` 使用此包）。 |
| Windows x64 | `templum_{version}_x64_en-US.msi` | 安装程序 | 为此计算机所有用户安装至 Program Files，需要管理员权限。 |
| Windows x64 | `templum-x86_64-pc-windows-msvc.exe` | 便携版 | 单文件可执行程序：放任意目录即可运行，无需安装。 |
| macOS (Apple Silicon) | `Templum_{version}_aarch64.dmg` | 安装程序 | 打开后将 Templum 拖入“应用程序”文件夹。 |
| macOS (Intel) | `Templum_{version}_x64.dmg` | 安装程序 | 同上，适用于 Intel 芯片 Mac。 |
| Debian / Ubuntu 等 | `templum_{version}_amd64.deb`、`templum_{version}_arm64.deb` (ARM64) | 安装程序 | `sudo apt install ./templum_{version}_amd64.deb` |
| Arch Linux | `PKGBUILD` | 安装程序 | 在所在目录执行 `makepkg -si`，会自动下载 `templum_{version}_x86_64.tar.gz`。 |
| Linux | `templum_{version}_x86_64.AppImage`、`templum_{version}_aarch64.AppImage` (ARM64) | 便携版 | 跨发行版单文件：`chmod +x` 后直接运行。 |
| Linux | `templum-x86_64-unknown-linux-gnu.tar.gz`、`templum-aarch64-unknown-linux-gnu.tar.gz` (ARM64) | 便携版 | 裸可执行文件，可放任意位置（`install.sh` 使用此包）。 |

每个文件旁均附带对应的 `.sha256` 校验文件。由于尚未经过 Apple 或 Microsoft 商业签名，首次打开下载包可能会有系统提示：macOS 请前往 *系统设置 ▸ 隐私与安全性 ▸ 仍要打开*；Windows SmartScreen 请点击 *更多信息 ▸ 仍要运行*。macOS 使用一键安装脚本时不会触发该提示。
