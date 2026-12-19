<p align="center"> 
   <img src="https://atomgit.com/AngryMouse7891/NBGet/blob/main/docs/img/cover.png" alt="封面" width="60%" height="auto"/> 
</p> 

# <p align="center"> NBGet </p>

<p align="center">
	<img src="https://gitee.com/AngryMouse7891/NBGet/badge/star.svg?theme=dark" alt="star" /> 
	<img src="https://gitee.com/AngryMouse7891/NBGet/badge/fork.svg?theme=dark" alt="fork" />
	<img src="https://img.shields.io/github/stars/AngryMouse7891/NBGet" alt="GitHub Stars" /> 
	<img src="https://img.shields.io/github/forks/AngryMouse7891/NBGet" alt="GitHub Forks" />
   <img src="https://img.shields.io/badge/gitee-repo-blue?logo=gitee" alt="Gitee Repo">
	<img src="https://img.shields.io/badge/github-repo-blue?logo=github" alt="GitHub Repo">
   <img src="https://img.shields.io/github/license/AngryMouse7891/NBGet" alt="License">
   <img src="https://img.shields.io/github/v/tag/AngryMouse7891/NBGet?label=latest&color=orange" alt="Version">
   <img src="https://img.shields.io/crates/v/nbget.svg?color=orange" alt="Version (crates.io)">
</p>

## 简介

NBGet是一个使用了Rust语言+tokio+reqwest+indicatif的文件下载CLI工具。

关于名字的起源的话，“牛逼”的拼音首字母是`NB`，故得名NBGet。

> [!NOTE]
> 这是我的第一个Rust项目，本人可能对Rust语言不太了解，不喜勿喷

## 特性

* ✅ ⭐完全使用Rust编写
* ✅ ⚡轻量且性能极高
* ✅ 🕒支持显示下载耗时
* ✅ 💻完全跨平台，支持Windows、macOS和Linux

## 使用方法

### 命令帮助

```bash
一个使用Rust语言开发的可以下载文件的CLI工具，就是牛逼！

Usage: nbget.exe [OPTIONS] <URL>

Arguments:
  <URL>  指定要下载的URL

Options:
  -o, --out <OUT>                输出文件名
  -T, --timeout <TIMEOUT>        设置超时 [default: 15]
      --display-time             设置是否显示时间
      --no-progress              设置是否禁用进度条
      --no-clobber               不要下载已存在将被覆盖的文件
      --nologo                   设置是否禁用显示ASCII艺术字和版本等信息
  -H, --header <HEADERS>         自定义请求头，格式: "Key: Value"，可多次使用
  -A, --user-agent <USER_AGENT>  指定下载UA [default: NBGet/0.0.1]
  -h, --help                     Print help
  -V, --version                  Print version

```

### 演示视频

https://github.com/user-attachments/assets/21eb5ac5-6b43-4454-a847-c215630080b7

## 速度对比

请看[官方文档](https://angrymouse7891.github.io/NBGet/testdata/)。

## 开源协议

该项目使用[GNU 宽通用公共许可证 v3.0](https://www.gnu.org/licenses/lgpl-3.0.zh-cn.html)开源。​
