#!/bin/sh
# Install Templum on Linux or macOS:
#
#   curl -fsSL https://github.com/Granter-z/Templum/releases/latest/download/install.sh | sh
#
# Linux: the executable goes to ~/.local/bin, with an entry in your apps menu. macOS: Templum.app goes to
# /Applications (~/Applications when that isn't yours to write). Templum updates itself from there.
#
#   TEMPLUM_VERSION=0.1.2       that version instead of the latest: curl … | TEMPLUM_VERSION=0.1.2 sh
#   TEMPLUM_INSTALL_DIR=<dir>   that folder instead
#
# release.yml attaches this file to every release.
set -eu

repo=https://github.com/Granter-z/Templum

say() { printf 'templum: %s\n' "$*"; }
die() {
  printf 'templum: %s\n' "$*" >&2
  exit 1
}

command -v curl >/dev/null || die "需要安装 curl"
if command -v sha256sum >/dev/null; then sha256=sha256sum; else sha256='shasum -a 256'; fi

version=${TEMPLUM_VERSION:-}
if [ -z "$version" ]; then
  # releases/latest redirects to releases/tag/v<version>.
  latest=$(curl -fsSLI -o /dev/null -w '%{url_effective}' "$repo/releases/latest") || die "无法连接 GitHub"
  version=${latest##*/}
fi
version=${version#v}
case $version in
  [0-9]*.[0-9]*.[0-9]*) ;;
  *) die "无效的版本号: $version" ;;
esac

tmp=$(mktemp -d)
mounted=
cleanup() {
  [ -z "$mounted" ] || hdiutil detach -quiet "$mounted" || true
  rm -rf "$tmp"
}
trap cleanup EXIT
trap 'exit 130' INT TERM

# Downloads a file of the release into $tmp, and checks it against the .sha256 beside it.
fetch() {
  say "正在下载 $1"
  curl -fL --progress-bar -o "$tmp/$1" "$repo/releases/download/v$version/$1" ||
    die "无法下载 Templum $version 的 $1 ($repo/releases)"
  curl -fsSL -o "$tmp/$1.sha256" "$repo/releases/download/v$version/$1.sha256" || die "无法下载 $1.sha256"
  # $sha256 is two words on macOS.
  # shellcheck disable=SC2086
  [ "$(cut -d ' ' -f 1 <"$tmp/$1.sha256")" = "$($sha256 "$tmp/$1" | cut -d ' ' -f 1)" ] ||
    die "$1 校验和不匹配，未进行安装"
}

case $(uname -s) in
  Linux)
    case $(uname -m) in
      x86_64 | amd64) target=x86_64-unknown-linux-gnu ;;
      aarch64 | arm64) target=aarch64-unknown-linux-gnu ;;
      *) die "暂无适用于 $(uname -m) 的 Linux 构建版本，请查看 $repo/blob/main/CONTRIBUTING.md 自行编译" ;;
    esac
    fetch "templum-$target.tar.gz"
    tar -xzf "$tmp/templum-$target.tar.gz" -C "$tmp"
    bin=${TEMPLUM_INSTALL_DIR:-$HOME/.local/bin}
    mkdir -p "$bin"
    # Copied beside, then renamed over: a Templum running from there keeps running.
    cp "$tmp/templum-$target/templum" "$bin/.templum.install"
    chmod 755 "$bin/.templum.install"
    mv -f "$bin/.templum.install" "$bin/templum"

    data=${XDG_DATA_HOME:-$HOME/.local/share}
    icons=$data/icons/hicolor/256x256/apps
    mkdir -p "$data/applications" "$icons"
    curl -fsSL -o "$icons/templum.png" \
      "https://raw.githubusercontent.com/Granter-z/Templum/v$version/crates/templum/icons/256x256.png" ||
      say "无法下载图标：应用菜单将显示默认图标"
    cat >"$data/applications/templum.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Templum
Comment=无限画布终端与 AI 智能体工作台
Exec="$bin/templum"
Icon=templum
Terminal=false
Categories=Development;
StartupWMClass=templum
EOF
    case ":$PATH:" in
      *":$bin:"*) say "已安装 Templum $version：可从应用菜单打开或直接运行 templum" ;;
      *) say "已将 Templum $version 安装至 $bin：可从应用菜单打开（将 $bin 加入 PATH 即可运行 templum）" ;;
    esac
    ;;
  Darwin)
    case $(uname -m) in
      arm64) arch=aarch64 ;;
      x86_64) arch=x64 ;;
      *) die "暂无适用于 $(uname -m) 的 macOS 构建版本" ;;
    esac
    fetch "Templum_${version}_$arch.dmg"
    apps=${TEMPLUM_INSTALL_DIR:-/Applications}
    [ -n "${TEMPLUM_INSTALL_DIR:-}" ] || [ -w /Applications ] || apps=$HOME/Applications
    mkdir -p "$apps"
    hdiutil attach -nobrowse -readonly -noautoopen -quiet -mountpoint "$tmp/dmg" "$tmp/Templum_${version}_$arch.dmg"
    mounted=$tmp/dmg
    # curl doesn't quarantine what it downloads, so macOS opens this app without asking.
    rm -rf "$apps/Templum.app"
    ditto "$mounted/Templum.app" "$apps/Templum.app"
    say "已将 Templum $version 安装至 $apps：可从启动台或聚焦搜索打开"
    ;;
  *)
    die "在 Windows 上请在 PowerShell 中运行：irm $repo/releases/latest/download/install.ps1 | iex"
    ;;
esac
