---
icon: fontawesome/solid/flask
---

# 测试数据

!!! note
    速度仅供参考，请以实际数据为准 <br>
    每项跑一次，不取平均 <br>
    cURL添加了`-OL`参数

## 软件环境

| 软件 | 版本 |
| ------------------------------------------ | ------ |
| NBGet | 0.1.1 |
| [Wget](https://www.gnu.org/software/wget/) | 1.25.0 |
| [cURL](https://curl.se/) | 8.18.0 |
| [Aria2](https://aria2.github.io/) | 1.37.0 |

## 速度（默认单线程）

| 文件 | 大小 | NBGet | cURL | Wget | Aria2 |
| ----- | ----- | ----- | ---- | ---- | ----- |
| [Git 2.56.1.2](https://mirrors.tuna.tsinghua.edu.cn/github-release/git-for-windows/git/LatestRelease/Git-2.56.1.2-64-bit.exe) | 71.8 MiB | 🥇6.843s (4th) | 18.548s (4th) | 🥈8.175s | 🥉10.240s |
| [Qt Creator 20.0.2](https://mirrors.tuna.tsinghua.edu.cn/qt/official_releases/qtcreator/20.0/20.0.2/qt-creator-opensource-windows-x86_64-20.0.2.exe) | 381.43 MiB | 🥇36.015s | 54.732s (4th) | 🥈37.439s | 🥉48.120s |
| [Flutter Minecraft Launcher 1.10.0](https://ghproxy.io/github.com/lxdklp/FML/releases/download/v1.10.0/FML-Windows-1.10.0-x64.zip) | 14.82 MiB | 14.480s (4th) | 🥈9.830s | 🥉12.289s | 🥇6.541s |
| [Node.js v26.12.0](https://registry.npmmirror.com/-/binary/node/v26.12.0/node-v26.12.0-x64.msi) | 35.24 MiB | 🥇3.947s | 8.282s(4th) | 🥈5.813s | 🥉7.107s |
| 最快次数 | | 3 | 0 | 0 | 1 |
| 完成次数 | | 4/4 | 4/4 | 4/4 | 4/4 |
