# nbget 一键安装脚本（Windows PowerShell）
#
# 用法：
#   powershell -ExecutionPolicy Bypass -File scripts\install.ps1          # 安装最新版本
#   powershell -ExecutionPolicy Bypass -File scripts\install.ps1 v0.1.0   # 安装指定版本
#
# 参数：
#   -Version       版本号（如 v0.1.0），缺省则获取最新 release
#   -InstallDir   安装目录，默认为 $HOME\.local\bin
#   -BinName      二进制文件名，默认 nbget
#   -Repo         GitHub 仓库，默认 AngryMouse7891/NBGet
#   -Uninstall     卸载已安装的 nbget

param(
    [Parameter(Position = 0)]
    [string]$Version,
    [string]$InstallDir = "$HOME\.local\bin",
    [string]$BinName = "nbget",
    [string]$Repo = "AngryMouse7891/NBGet",
    [switch]$Uninstall
)

$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"

function Info($msg)  { Write-Host "[info] $msg" -ForegroundColor Blue }
function Ok($msg)    { Write-Host "[ok] $msg" -ForegroundColor Green }
function Warning($msg)    { Write-Host "[warning] $msg" -ForegroundColor Yellow}
function Fail($msg)  { Write-Host "[error] $msg" -ForegroundColor Red; exit 1 }

if ($Uninstall) {
    $target = Join-Path $InstallDir "$BinName.exe"
    if (Test-Path $target) {
        Remove-Item $target -Force
        Ok "已删除 $target"
    } else {
        Info "$target 不存在，无需卸载"
    }
    exit 0
}

Warning "你正在使用镜像版一键安装脚本"

# ---- 平台检测 ----
$os = "Windows"
$arch = if ([Environment]::Is64BitOperatingSystem) { "x86_64" } else { Fail "仅支持 x86_64 架构" }

# ---- 版本检测 ----
if (-not $Version) {
    Info "未指定版本，获取最新 release..."
    try {
        $latest = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases/latest" -UseBasicParsing
        $Version = $latest.tag_name
    } catch {
        Fail "无法获取最新版本，请手动指定版本（如 v0.1.0）"
    }
}
if (-not $Version) { Fail "无法确定版本号" }
Info "安装版本：$Version"

# ---- 下载 ----
$archiveName = "$BinName`_$Version`_$os`_$arch.zip"
$downloadUrl = "https://ghfast.top/github.com/$Repo/releases/download/$Version/$archiveName"
Info "下载 $downloadUrl"

$tmpDir = Join-Path ([System.IO.Path]::GetTempPath()) ("nbget-install-" + [Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $tmpDir -Force | Out-Null
try {
    $archivePath = Join-Path $tmpDir $archiveName
    try {
        Invoke-WebRequest -Uri $downloadUrl -OutFile $archivePath -UseBasicParsing
    } catch {
        Fail "下载失败，请检查版本号和网络连接"
    }

    # ---- 校验 ----
    Info "校验 SHA256..."
    $checksumPath = Join-Path $tmpDir "checksums.txt"
    try {
        Invoke-WebRequest -Uri "https://ghfast.top/github.com/$Repo/releases/download/$Version/checksums.txt" -OutFile $checksumPath -UseBasicParsing
        $expected = (Select-String -Path $checksumPath -Pattern $archiveName | ForEach-Object { ($_.Line -split '\s+')[0] })
        if ($expected) {
            $actual = (Get-FileHash -Path $archivePath -Algorithm SHA256).Hash.ToLower()
            if ($expected -ne $actual) {
                Fail "SHA256 校验失败"
            }
            Ok "SHA256 校验通过"
        } else {
            Info "checksums.txt 中未找到该文件，跳过校验"
        }
    } catch {
        Info "无法获取 checksums.txt，跳过校验"
    }

    # ---- 解压安装 ----
    Info "解压..."
    Expand-Archive -Path $archivePath -DestinationPath $tmpDir -Force

    if (-not (Test-Path $InstallDir)) {
        New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null
    }
    Copy-Item (Join-Path $tmpDir "$BinName.exe") (Join-Path $InstallDir "$BinName.exe") -Force
    Ok "已安装 $(Join-Path $InstallDir "$BinName.exe")"

    # ---- PATH 提示 ----
    $machinePath = [Environment]::GetEnvironmentVariable("Path", "Machine")
    $userPath = [Environment]::GetEnvironmentVariable("Path", "User")
    if (($machinePath + ";" + $userPath) -notlike "*$InstallDir*") {
        Info "$InstallDir 不在 PATH 中。你可以：
      1) 手动将 $InstallDir 加入用户环境变量 PATH；或
      2) 重新运行本脚本前先执行：[Environment]::SetEnvironmentVariable('Path', [Environment]::GetEnvironmentVariable('Path','User') + ';$InstallDir', 'User')
  当前会话可直接运行：& '$(Join-Path $InstallDir "$BinName.exe")' --help"
    } else {
        Ok "PATH 已包含 $InstallDir，可直接运行：$BinName --help"
    }
} finally {
    Remove-Item $tmpDir -Recurse -Force -ErrorAction SilentlyContinue
}