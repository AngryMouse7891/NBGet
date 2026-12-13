# CLAUDE.md

本文件为 Claude Code（claude.ai/code）提供在处理本仓库代码时的指导。

## 命令

### 构建与运行
```bash
# 构建
cargo build

# 发布构建
cargo build --release

# 运行（示例）
cargo run -- "https://speed.cloudflare.com/__down?during=download&bytes=10485760"
```

### 测试
```bash
# 运行所有测试
cargo test

# 使用 cargo-nextest 快速执行测试（推荐）
cargo nextest run

# 运行单个测试
cargo test test_name

# 生成代码覆盖率报告（需要 cargo-llvm-cov）
cargo llvm-cov nextest --lcov --output-path lcov.info
```

### 质量检查
```bash
# 格式检查
cargo fmt -- --check

# 应用格式化
cargo fmt

# 使用 Clippy 进行静态分析
cargo clippy
```

### 基准测试
```bash
# 需要 nightly 工具链
cargo +nightly bench
```

## 架构

### 项目结构
- **cargo-generate 模板**：本仓库是用于生成新 Rust CLI 项目的模板
- **CLI 解析器**：使用 clap v4 的 derive 宏来处理命令行参数
- **基准测试**：位于 `benches/` 目录下，使用 nightly 编译器的 test 仓库

### CI/CD 配置
- **ci.yaml**：主要 CI 工作流
  - 执行代码格式化、Clippy 检查、构建和测试
  - 在 Linux 上使用 octocov 生成代码覆盖率报告
  - 通过 reviewdog 自动提供 PR 反馈
- **benchmark.yaml**：将基准测试结果自动部署到 GitHub Pages
- **audit.yaml**：依赖项的安全审计
- **release.yaml**：在推送标签时自动发布（通过 GoReleaser 进行跨平台构建）

### 关键设置
- **Rust 版本**：在 `rust-toolchain.toml` 中固定为 1.87
- **版本**：使用 Rust 2024 版本
- **测试工具**：推荐使用 cargo-nextest 和 cargo-llvm-cov