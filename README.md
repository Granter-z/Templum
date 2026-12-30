<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="crates/templum/icons/icon-dark.svg">
    <img src="crates/templum/icons/icon.svg" width="128" height="128" alt="">
  </picture>
</p>

<h1 align="center">Templum</h1>

<p align="center">
  <b>面向终端与 AI 编程智能体的无限画布（简体中文汉化版）</b><br>
  <a href="#效果演示">效果演示</a> · <a href="#安装">安装</a> · <a href="#快速上手">快速上手</a> · <a href="docs/guide.md">使用指南</a> ·
  <a href="https://github.com/KingDasWinx/Templum">上游原仓库</a>
</p>

Templum 将你的所有终端放在同一张可自由平移与缩放的无限画布上，就像一块白板：随意摆放、调整大小、按项目分组管理。它专为与 Claude Code、Codex 等命令行 AI 智能体并行协作而设计，可以将智能体彼此连线，并连接到它们协作处理的看板、笔记与清单。

> **说明**：本仓库是基于 [KingDasWinx/Templum](https://github.com/KingDasWinx/Templum) 的**简体中文汉化版**，内置自动更新源已指向本仓库 [`Granter-z/Templum`](https://github.com/Granter-z/Templum/releases)。

## 核心功能

- **画布上的终端**：随心打开多个终端，移动时自动吸附对齐；支持自由平移、缩放，或将单个/多个区块全屏平铺填满窗口。
- **AI 智能体驾驶舱**：右键画布即可在指定目录启动 Claude Code、Codex、Gemini CLI 等 20 款 AI 智能体。标题栏状态点实时显示智能体运行或等待状态。
- **多智能体协同连线**：使用工具栏的连线工具连接区块：Claude Code、Codex、Gemini CLI 等智能体可直接读写相连的终端、处理看板卡片、互相派发任务，甚至在独立的 Git 工作树中启动子智能体。
- **Templum 智能体**：直接提出需求（例如“为 `~/proj` 创建一个工作区，包含 4 张卡片的看板，每张卡片分配一个 Claude Code”），它会自动在画布上为你搭建完毕。
- **用量与配额一目了然**：Claude Code 与 Codex 终端直观显示上下文占用与费用；标题栏实时显示 5 小时与每周套餐限额，并在临近上限前提醒。
- **多工作区管理**：每个项目独立画布，切换工作区后后台智能体继续运行不中断。
- **终端之外一应俱全**：内置看板、Markdown 笔记、清单、代码编辑器、支持 AI 生成提交信息的 Git 面板，以及画笔与图形标注工具。
- **状态完整记忆**：重新打开 Templum 后自动恢复所有工作区与区块，终端回到上次目录，Claude Code、Codex 等智能体自动恢复最近会话。
- **原生轻量高性能**：纯 Rust 编写、GPU 原生渲染，无 WebView 或 Electron。支持 macOS、Linux（Wayland/X11）与 Windows，跟随系统浅色/深色模式，兼容 Alacritty 主题并支持内置自动更新。

## 效果演示

### 不同 CLI 智能体协同工作

Claude Code 在一旁启动 Amp 并与其对话。无论底层运行哪种 CLI，智能体都能通过 Templum 互相启动、分派任务并回传结果。

https://github.com/user-attachments/assets/4d05f6c8-1ff0-4c1a-9b3b-ce302632231e

### 将智能体连线到笔记、清单与看板

用工具栏的连线工具从智能体拖线连接到区块，智能体即可直接操作：读写笔记、勾选或新增清单项、创建/移动/认领看板卡片。

https://github.com/user-attachments/assets/950bb59c-9abe-4028-bd13-c8561a8f18fb

### 通过 Templum 智能体组建协作团队

向 Templum 智能体提出组建团队的需求，它会自动在画布上创建主控智能体与协作智能体，任务流转时连线上会有动态光点提示。

https://github.com/user-attachments/assets/d9dc5554-154f-4951-8be7-e11c805ed25b

### 网格平铺填满窗口

选中多个区块进入全屏平铺模式即可并排铺满窗口，使用 `Ctrl+Alt+方向键` 在平铺区块间切换焦点，`Ctrl+Shift+Enter` 一键还原到画布原位。

https://github.com/user-attachments/assets/325bb9ab-4feb-4a49-ab2a-3d0cf343dbde

### 画布内置代码编辑器

按下 `Ctrl+Shift+E` 即可打开文件夹编辑器区块：包含文件树、多标签页、语法高亮、查找与替换，与一旁改代码的智能体无缝配合。

https://github.com/user-attachments/assets/dbc8ff5f-f8fc-4b01-b0d1-fb0032f54e89

### 主题、设置与主页

悬停主题选择器实时预览全窗口配色，修改设置即时生效；主页汇总跨工作区待处理事项与全部项目卡片。

https://github.com/user-attachments/assets/ca179964-e74a-4a70-b458-4bc7cc08f062

## 安装

### 一键安装命令

**Linux 和 macOS**，在终端中运行：

```sh
curl -fsSL https://github.com/Granter-z/Templum/releases/latest/download/install.sh | sh
```

**Windows**，在 PowerShell 中运行：

```powershell
irm https://github.com/Granter-z/Templum/releases/latest/download/install.ps1 | iex
```

- **Linux**：安装到 `~/.local/bin/templum` 并自动创建桌面应用菜单项。
- **macOS**：安装 `Templum.app` 到“应用程序”，通过脚本安装无需手动绕过隔离提示。
- **Windows**：为当前用户静默安装（无需管理员权限），并创建开始菜单快捷方式。

脚本会自动校验 SHA-256 并安装最新版本；如需指定版本，可在 `sh` 前加 `TEMPLUM_VERSION=0.2.0`（或 PowerShell 中先设置 `$env:TEMPLUM_VERSION = "0.2.0"`）。安装后即可通过内置更新检查自动升级。

### 手动下载安装包

前往本仓库的 [Releases 页面](https://github.com/Granter-z/Templum/releases/latest) 下载对应系统的安装包或便携版。

当前提供 Windows `.exe` / `.msi`（含便携版 `.exe`）、macOS `.dmg`（Apple Silicon / Intel）、Linux `.deb`（x64 / ARM64）与 `.tar.gz` 便携包。

每个文件旁均提供 `.sha256` 校验文件。由于尚未购买 Apple / Microsoft 商业代码签名，首次打开手动下载的安装包可能需要系统放行一次：

- **macOS**：首次打开提示无法验证时点击*完成*，然后前往 *系统设置 ▸ 隐私与安全性 ▸ 仍要打开*；或运行 `xattr -dr com.apple.quarantine /Applications/Templum.app`。
- **Windows**：在 SmartScreen 提示中点击 *更多信息 ▸ 仍要运行*。

### 从源码编译

安装 [rustup](https://rustup.rs) 与 [CONTRIBUTING.md](CONTRIBUTING.md#setup) 中的系统依赖后运行：

```sh
git clone https://github.com/Granter-z/Templum && cd Templum && cargo run -p templum
```

## 快速上手

1. **打开 Templum**：首次启动会进入欢迎引导，可选择主题、默认 Shell 与常用 AI 智能体。
2. **启动 AI 智能体**：右键画布空白处，选择 **AI 智能体 ▸ Claude Code**（或其他智能体），选择项目目录即可启动。
3. **浏览画布**：拖动空白处或滚动滚轮平移画布，`Ctrl+滚轮` 或双指捏合缩放；拖动区块标题栏移动位置，拖动右下角调整尺寸。
4. **连接看板协作**：按 `Ctrl+Shift+K` 新建看板并添加任务卡片，使用底部工具栏的连线工具将智能体连到看板，让智能体直接按卡片推进任务。
5. **召唤 Templum 智能体**：按 `Ctrl+Shift+Space`（macOS 为 `Cmd+Shift+Space`），直接描述你想在画布上创建的工作流。

常用快捷键（macOS 上用 `Cmd` 替代 `Ctrl`，新建终端为 `Cmd+T`）：

| 快捷键 | 功能 |
|---|---|
| `Ctrl+Shift+T` | 新建终端 |
| `Ctrl+Shift+K` / `Ctrl+Shift+M` / `Ctrl+Shift+E` | 新建看板 / 笔记 / 编辑器 |
| `Ctrl+Shift+G` | 打开 Git 面板 |
| `Ctrl+Shift+Enter` | 全屏平铺当前区块 / 还原 |
| `Ctrl+Shift+1` | 缩放画布以适配所有区块 |
| `Ctrl+Shift+O` | 返回主页 |
| `Ctrl+,` | 打开设置 |

按住 **Alt**（macOS 为 **Option**）可在任意位置（包括区块上方）直接拖拽平移或滚轮缩放画布。

## 了解更多

- **[使用指南](docs/guide.md)**：详细功能、鼠标操作、快捷键与 `config.toml` 配置项。
- **[更新日志](CHANGELOG.md)**：各版本变更记录。
- **[设计规格与架构](docs/ARCHITECTURE.md)**：底层终端基于 [`alacritty_terminal`](https://crates.io/crates/alacritty_terminal)，UI 基于 Zed 的 GPU 框架 [GPUI](https://www.gpui.rs) 与 [gpui-kit](https://github.com/longbridge/gpui-kit)。

## 开源协议

[MIT](LICENSE)。保留原作者版权声明即可自由使用、修改与分发。
