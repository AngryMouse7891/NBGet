---
icon: lucide/rocket
---

# 准备开始

## 系统要求

操作系统:macOS (Apple Silicon)、Linux、Windows

Rust 工具链:1.88+(仅在从源码构建时需要)

Python环境:3.11+(仅在构建文档时需要)

## 安装

### 方式1:通过一键安装脚本安装（推荐）

!!! note "镜像版脚本提示"
    镜像版脚本通过`ghproxy.io`下载，但仍然使用GitHub API获取最新版本。

在 macOS 或 Linux 终端执行:

=== ":fontawesome-brands-github: GitHub源"

    ``` bash
    curl -fsSL https://raw.githubusercontent.com/AngryMouse7891/NBGet/refs/heads/main/scripts/install.sh | sh
    # 或者镜像版脚本
    curl -fsSL https://raw.githubusercontent.com/AngryMouse7891/NBGet/refs/heads/main/scripts/install-ghproxy.sh | sh
    ```

=== ":simple-gitee: Gitee源"

    ``` bash
    curl -fsSL https://raw.giteeusercontent.com/AngryMouse7891/NBGet/raw/main/scripts/install.sh | sh
    # 或者镜像版脚本
    curl -fsSL https://raw.giteeusercontent.com/AngryMouse7891/NBGet/raw/main/scripts/install-ghproxy.sh | sh
    ```
=== ":simple-gitcode: AtomGit源"

    ``` bash
    curl -fsSL https://raw.atomgit.com/AngryMouse7891/NBGet/raw/main/scripts/install.sh | sh
    # 或者镜像版脚本
    curl -fsSL https://raw.atomgit.com/AngryMouse7891/NBGet/raw/main/scripts/install-ghproxy.sh | sh
    ```
=== ":simple-jsdelivr: JSDelivr CDN"

    ``` bash
    curl -fsSL https://fastly.jsdelivr.net/gh/AngryMouse7891/NBGet@HEAD/scripts/install.sh | sh
    # 或者镜像版脚本
    curl -fsSL https://fastly.jsdelivr.net/gh/AngryMouse7891/NBGet@HEAD/scripts/install-ghproxy.sh | sh
    ```

脚本会自动下载对应平台的预编译二进制,并放置到 `~/.local/bin/nbget`。请确保该目录在 PATH 中。

在 Windows PowerShell 中执行:

=== ":fontawesome-brands-github: GitHub源"

    ``` powershell
    irm https://raw.githubusercontent.com/AngryMouse7891/NBGet/refs/heads/main/scripts/install.ps1 | iex
    # 或者镜像版脚本
    irm https://raw.githubusercontent.com/AngryMouse7891/NBGet/refs/heads/main/scripts/install-ghproxy.ps1 | iex
    ```
=== ":simple-gitee: Gitee源"

    ``` powershell
    irm https://raw.giteeusercontent.com/AngryMouse7891/NBGet/raw/main/scripts/install.ps1 | iex
    # 或者镜像版脚本
    irm https://raw.giteeusercontent.com/AngryMouse7891/NBGet/raw/main/scripts/install-ghproxy.ps1 | iex
    ```
=== ":simple-gitcode: AtomGit源"

    ``` powershell
    irm https://raw.atomgit.com/AngryMouse7891/NBGet/raw/main/scripts/install.ps1 | iex
    # 或者镜像版脚本
    irm https://raw.atomgit.com/AngryMouse7891/NBGet/raw/main/scripts/install-ghproxy.ps1 | iex
    ```
=== ":simple-jsdelivr: JSDelivr CDN"

    ``` powershell
    irm https://fastly.jsdelivr.net/gh/AngryMouse7891/NBGet@HEAD/scripts/install.ps1 | iex
    # 或者镜像版脚本
    irm https://fastly.jsdelivr.net/gh/AngryMouse7891/NBGet@HEAD/scripts/install-ghproxy.ps1 | iex
    ```
脚本会自动下载 Windows x64 预编译二进制,并放置到 `C:\Users\<你的用户名>\.local\bin\nbget.exe`。

之后在Windows Powershell里面执行：

!!! note
    请把以下命令的`<你的用户名>`替换成你实际的电脑用户名。

```powershell
[Environment]::SetEnvironmentVariable('Path', [Environment]::GetEnvironmentVariable('Path','User') + ';C:\Users\<你的用户名>\.local\bin', 'User')
```

### 方式 2:通过 [Cargo](https://doc.rust-lang.org/cargo/)（推荐）

!!! note "crates.io版上架说明"
    自NBGet v0.1.1之后的版本都会发布到[crates.io](https://crates.io/)，如果你配置了镜像源，也可以使用此安装方法。<br>
    此方法必须安装Rust，[猛戳这里](https://www.runoob.com/rust/rust-setup.html)看看如何安装。

在你的终端里面执行以下命令：

=== "`cargo install`"

    ```bash
    cargo install nbget
    ```
=== "`cargo binstall`"
    !!! note
        `cargo binstall`通过下载二进制来安装，可以节省源码编译时间。

    ```bash
    cargo install cargo-binstall #安装cargo-binstall
    cargo binstall nbget
    ```

### 方式3:源码编译

!!! note
    此方法同样要安装Rust，当然Git也得装

获取NBGet的最新源码：

=== ":fontawesome-brands-github: GitHub源"

    ``` bash
    git clone https://github.com/AngryMouse7891/NBGet.git
    gh repo clone AngryMouse7891/NBGet #或者使用github cli
    ```
=== ":simple-gitee: Gitee源"

    ``` bash
    git clone https://gitee.com/AngryMouse7891/NBGet.git
    ```
=== ":simple-gitcode: AtomGit源"

    ``` bash
    git clone https://atomgit.com/AngryMouse7891/NBGet.git
    ```

之后，切换到源码目录并构建：

!!! note
    该文档使用[Zensical](https://zensical.org/)构建。

```bash
cd NBGet
# 如需使用文档，先构建静态网站（Python 3.11+）
python -m venv .venv
pip install zensical
zensical build
zensical serve #如需启动本地服务器
cargo build --release
```

你也可以直接通过本地项目编译安装：

```bash
cargo install --path .
```

构建完成后可运行 `./target/release/nbget`（Windows 为 `nbget.exe`），或把它安装到 `PATH` 中。仅使用终端时可跳过三条 `python`以及`zensical` 命令。

## 验证安装

```bash
nbget --version
```

你应该看到类似 `nbget 0.x.x` 的输出。

## 开始使用

正常下载文件：

```bash
nbget https://example.com/file.pdf
```

指定输出文件（夹）：

```bash
nbget https://example.com/file.pdf -o doc.pdf
nbget https://example.com/file.pdf -o dir1/
```

显示下载耗时：

```bash
nbget https://example.com/file.pdf --display-time
```

设置连接超时：

!!! note
    连接超时默认为30秒

```bash
nbget https://example.com/file.pdf -T 20
```

完整命令帮助：

```bash
A CLI tool developed in Rust that can download files is just awesome!

Usage: nbget [OPTIONS] <URL>

Arguments:
  <URL>  指定要下载的URL

Options:
  -o, --out <OUT>                输出文件名，如果目标是一个目录则保存到目录中
  -T, --timeout <TIMEOUT>        设置连接与读取超时（秒） [default: 15]
      --display-time             设置是否显示时间
      --no-progress              设置是否禁用进度条
      --no-clobber               不要下载已存在将被覆盖的文件
      --nologo                   设置是否禁用显示ASCII艺术字和版本等信息
  -H, --header <HEADERS>         自定义请求头，格式: "Key: Value"，可多次使用
  -A, --user-agent <USER_AGENT>  指定下载UA [default: NBGet/0.1.1]
  -h, --help                     Print help
  -V, --version                  Print version
```
