#!/usr/bin/env bash
# nbget 一键安装脚本（Linux / macOS）
#
# 用法：
#   bash scripts/install.sh                 # 安装最新版本
#   bash scripts/install.sh v0.1.0          # 安装指定版本
#
# 环境变量：
#   PREFIX     安装目录，默认为 $HOME/.local/bin（不存在则创建）
#   BIN_NAME   二进制文件名，默认 nbget
#   GH_REPO    GitHub 仓库，默认 AngryMouse7891/NBGet

set -euo pipefail

REPO="${GH_REPO:-AngryMouse7891/NBGet}"
PREFIX="${PREFIX:-$HOME/.local/bin}"
BIN_NAME="${BIN_NAME:-nbget}"

info()  { printf '\033[1;34m[info]\033[0m %s\n' "$*"; }
ok()    { printf '\033[1;32m[ok]\033[0m %s\n' "$*"; }
warning()    { printf '\033[1;33m[warning]\033[0m %s\n' "$*"; }
error() { printf '\033[1;31m[error]\033[0m %s\n' "$*" >&2; }

if [[ "${1:-}" == "--uninstall" ]]; then
    target="$PREFIX/$BIN_NAME"
    if [[ -e "$target" ]]; then
        rm -f "$target"
        ok "已删除 $target"
    else
        info "$target 不存在，无需卸载"
    fi
    exit 0
fi

warning "你正在使用镜像版一键安装脚本"

# ---- 平台检测 ----
os="$(uname -s)"
arch="$(uname -m)"
case "$os" in
    Linux)  os_name="Linux" ;;
    Darwin) os_name="Darwin" ;;
    *)     error "不支持的操作系统：$os"; exit 1 ;;
esac
case "$arch" in
    x86_64)  arch_name="x86_64" ;;
    aarch64) arch_name="arm64" ;;
    arm64)   arch_name="arm64" ;;
    *)        error "不支持的架构：$arch"; exit 1 ;;
esac

# ---- 版本检测 ----
version="${1:-}"
if [[ -z "$version" ]]; then
    info "未指定版本，获取最新 release..."
    version=$(curl -fsSL "https://api.github.com/repos/$REPO/releases/latest" | grep '"tag_name"' | head -1 | cut -d'"' -f4)
    if [[ -z "$version" ]]; then
        error "无法获取最新版本，请手动指定版本（如 v0.1.0）"
        exit 1
    fi
fi
info "安装版本：$version"

# ---- 下载 ----
archive_name="${BIN_NAME}_${version}_${os_name}_${arch_name}.tar.gz"
download_url="https://ghfast.top/github.com/$REPO/releases/download/$version/$archive_name"
info "下载 $download_url"

tmp_dir=$(mktemp -d)
trap 'rm -rf "$tmp_dir"' EXIT

if ! curl -fsSL -o "$tmp_dir/$archive_name" "$download_url"; then
    error "下载失败，请检查版本号和网络连接"
    exit 1
fi

# ---- 校验 ----
info "校验 SHA256..."
curl -fsSL -o "$tmp_dir/checksums.txt" "https://ghfast.top/github.com/$REPO/releases/download/$version/checksums.txt"
expected=$(grep "$archive_name" "$tmp_dir/checksums.txt" | awk '{print $1}')
if [[ -n "$expected" ]]; then
    actual=$(sha256sum "$tmp_dir/$archive_name" | awk '{print $1}')
    if [[ "$expected" != "$actual" ]]; then
        error "SHA256 校验失败"
        exit 1
    fi
    ok "SHA256 校验通过"
else
    info "checksums.txt 中未找到该文件，跳过校验"
fi

# ---- 解压安装 ----
tar -xzf "$tmp_dir/$archive_name" -C "$tmp_dir"
mkdir -p "$PREFIX"
install -m 755 "$tmp_dir/$BIN_NAME" "$PREFIX/$BIN_NAME"
ok "已安装 $PREFIX/$BIN_NAME"

# ---- PATH 提示 ----
if [[ ":$PATH:" != *":$PREFIX:"* ]]; then
    error "$PREFIX 不在 PATH 中。请将以下行加入 shell 配置（如 ~/.bashrc 或 ~/.zshrc）："
    printf '    export PATH="%s:$PATH"\n' "$PREFIX" >&2
else
    ok "PATH 已包含 $PREFIX，可直接运行：$BIN_NAME --help"
fi