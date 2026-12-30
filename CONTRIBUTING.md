# 参与 Templum 贡献

感谢你的帮助！Templum 仍处于早期阶段，迭代节奏会比较快。

<a id="setup"></a>
## 环境准备

1. 安装 [rustup](https://rustup.rs)。`rust-toolchain.toml` 中固定的工具链会自动安装。
2. 安装对应平台的基础依赖：
   - **Linux (Debian/Ubuntu)：**
     `sudo apt install pkg-config libxcb1-dev libxkbcommon-dev libxkbcommon-x11-dev libfontconfig-dev libfreetype-dev libwayland-dev libvulkan1`
     并安装 Vulkan 驱动（例如 `mesa-vulkan-drivers`）。
   - **Linux (Arch)：** `sudo pacman -S --needed base-devel libxcb libxkbcommon libxkbcommon-x11 fontconfig freetype2 wayland vulkan-icd-loader`
     并安装 Vulkan 驱动。
   - **macOS：** 安装完整的 Xcode 应用（仅安装命令行工具是不够的，因为 GPUI 需要编译 Metal 着色器）。
   - **Windows：** 安装 Visual Studio Build Tools，并勾选“使用 C++ 的桌面开发”工作负载。
3. 克隆仓库并运行：

   ```sh
   git clone https://github.com/Granter-z/Templum
   cd Templum
   cargo run -p templum
   ```

   如果系统里同时安装了正式版 Templum，可加上 `-- --dev`（`cargo run -p templum -- --dev`）：开发版会在已安装版本旁边的 `templum-dev` 目录中单独保存工作区、设置和通信总线。

## 提交 Pull Request 前的检查

运行与 CI 相同的检查命令：

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## 开发与提交流程

1. Fork 本仓库，并从 `development` 分支切出新分支。
2. 保持改动小而聚焦：每个 Pull Request 只做一件事。
3. 向 `development` 分支提交 Pull Request。需通过 CI（`ci-ok`）检查，并由维护者评审。
4. Pull Request 会以 squash-merge 方式合并，PR 标题将直接作为提交信息。请使用祈使句风格的[约定式提交（Conventional Commits）](https://www.conventionalcommits.org)：
   `feat(canvas): add block snapping`、`fix(terminal): keep the cursor on resize`、`perf: …`、`docs: …`、`test: …`、`refactor: …`、`chore: …`。更新日志会根据 `feat`、`fix` 和 `perf` 自动生成，因此请站在 Templum 使用者的角度撰写标题内容。

- 逻辑改动需附带测试；UI 改动需在 PR 描述中附上截图或短视频。
- 编写 UI 代码前，请先阅读 [ADR-0002](docs/adr/0002-ui-framework.md#lessons-from-the-spike-read-before-writing-gpui-code) 中的 GPUI 开发经验总结。

仅当维护者将 `development` 合并到 `main` 时，`main` 分支才会更新。发布版本由维护者从 `main` 分支执行 `./publish.sh patch|minor|major`（可先用 `--dry-run` 试运行）完成：脚本会自动更新版本号、写入 [CHANGELOG](CHANGELOG.md) 段落、打上 `vX.Y.Z` 标签并推送。标签推送会触发 `.github/workflows/release.yml`，自动构建各平台产物并发布 Release。

## 重大架构决策

涉及架构变更、引入重要新依赖或任何难以回退的改动，都需要先在 [`docs/adr/`](docs/adr/) 下编写架构决策记录（ADR）：可复制现有文档格式并顺延编号。请先开启 Issue 进行讨论。

## 开源许可规范

- Templum 采用 MIT 协议。参与贡献即表示你同意以 MIT 协议授权你的贡献内容。
- 依赖项必须采用宽松开源协议（permissive license），`cargo deny check` 会对此进行强制检查（规则位于 `deny.toml`）。
- **严禁从 GPL/AGPL 项目复制代码。** 可以阅读它们获取思路，但不要复制代码。需特别注意的项目包括：
  - Zed 的 `terminal` 和 `terminal_view` crate（GPL-3）。GPUI 本身是 Apache-2.0。
  - Warp 客户端（AGPL-3）。它的 `warpui` crate 是 MIT。
  - Zorite（GPL-3）。它的 `gpui-whiteboard` crate 是 MIT。
- 从宽松协议项目移植的代码必须保留原作者归属注释。可参考的项目有：
  - [Alacritty](https://github.com/alacritty/alacritty)（Apache-2.0）
  - [tty7](https://github.com/l0ng-ai/tty7)（Apache-2.0）
  - [Arbor](https://github.com/penso/arbor)（MIT）
  - [termy](https://github.com/lassejlv/termy)（MIT）
  - [gpui-whiteboard](https://github.com/packetThrower/zorite/tree/main/crates/gpui-whiteboard)（MIT）
  - [VS Code 的 shell integration 脚本](https://github.com/microsoft/vscode/tree/main/src/vs/workbench/contrib/terminal/common/scripts)（MIT）和 [WezTerm 的相关脚本](https://github.com/wezterm/wezterm/tree/main/assets/shell-integration)（MIT）。Ghostty 和 Kitty 的脚本均为 GPL-3，请勿复制。

## AI 辅助贡献

欢迎使用 AI 辅助编写代码，但你必须对提交的每一行代码负责：确保自己真正理解、完成测试，并能在代码评审中解释清楚。面向编程智能体的项目约定见 [AGENTS.md](AGENTS.md)。

## 问题反馈渠道

- Bug 反馈与功能建议：[Issues](https://github.com/Granter-z/Templum/issues)。
- 安全漏洞：请遵循 [SECURITY.md](SECURITY.md) 私下报告，切勿在公开 Issue 中披露。
- 行为准则：[CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md)。
