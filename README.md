# Warp (中文本地化版本)

基于 [Warp](https://www.warp.dev) 终端模拟器的简体中文本地化分支。

Warp 是一款基于 Rust 开发的跨平台终端模拟器和智能开发环境，具备 GPU 渲染 UI、内置 AI 智能体、云同步（Warp Drive）和 MCP 协议支持等功能。

## 本地化功能

本分支在 Warp 原版基础上添加了完整的简体中文 UI 支持：

- **自动检测系统语言** — 根据 macOS 系统语言自动切换中/英文 UI
- **手动切换语言** — 在 Settings → Appearance 顶部的 Language 下拉菜单中可手动选择
- **265+ 个翻译字符串** — 覆盖设置界面、内联横幅、AI 助手、工作区等所有用户可见 UI
- **运行时切换** — 修改语言设置后立即生效，无需重启

### 支持的语言

| 选项 | 说明 |
|------|------|
| System | 跟随 macOS 系统语言自动选择 |
| English | 强制使用英文 |
| 简体中文 | 强制使用中文 |

## 构建与运行

### 环境要求

- macOS（已测试）
- Rust 1.92.0（通过 `rust-toolchain.toml` 自动安装）
- Xcode Command Line Tools + Metal Toolchain
- Homebrew（用于安装依赖）

### 快速开始

```bash
# 1. 克隆仓库
git clone <你的仓库地址>
cd warp-i18n

# 2. 运行 bootstrap 脚本（首次）
./script/bootstrap

# 3. 构建并运行
cargo run

# 4. 打包为 macOS .app
cargo bundle --bin warp-oss -p warp
```

### 常用命令

```bash
cargo run                          # 构建并运行
cargo check                        # 编译检查
cargo test -p warp_core i18n       # 运行 i18n 测试
./script/presubmit                 # 完整 presubmit 检查
./script/check_i18n_coverage.sh    # 检查翻译覆盖率
cargo bundle --bin warp-oss -p warp  # 打包 macOS 应用
```

### 打包输出

打包完成后，生成的文件位于：

- **App**: `target/debug/bundle/osx/WarpOss.app`
- **DMG**: `target/debug/bundle/dmg/WarpOss.dmg`

## 项目结构

```
warp-i18n/
├── app/                    # 主应用二进制
├── crates/                 # 72 个 workspace crate
│   ├── warp_core/          # 核心工具库（含 i18n 模块）
│   │   └── src/i18n/       # 国际化基础设施
│   ├── warpui_core/        # UI 框架核心
│   ├── warpui/             # UI 框架渲染
│   ├── ai/                 # AI 智能体集成
│   └── ...
├── locales/                # 翻译文件
│   ├── en.yml              # 英文翻译
│   └── zh-CN.yml           # 简体中文翻译
├── script/                 # 构建脚本
│   ├── bootstrap           # 平台初始化
│   ├── run                 # 构建并运行
│   ├── presubmit           # presubmit 检查
│   └── check_i18n_coverage.sh  # 翻译覆盖率检查
├── WARP.md                 # 工程指南
└── CLAUDE.md               # Claude Code 指引
```

## 国际化架构

### 核心组件

- **`crates/warp_core/src/i18n/`** — i18n 基础设施
  - `locale.rs` — 系统语言检测（macOS NSLocale）
  - `mod.rs` — `localize(key)` 翻译函数，支持运行时切换
- **`locales/en.yml`** — 英文翻译文件（fallback）
- **`locales/zh-CN.yml`** — 简体中文翻译文件
- **`app/src/settings/locale.rs`** — 语言设置项（UiLanguage 枚举）

### 使用方式

```rust
use warp_core::i18n::localize;

// 获取翻译字符串
let label = localize("settings.title");
// 英文系统 → "Settings"
// 中文系统 → "设置"
```

### 添加新翻译

1. 在 `locales/en.yml` 添加 key
2. 在 `locales/zh-CN.yml` 添加对应中文翻译
3. 代码中使用 `localize("key")` 调用

## 相关资源

- [Warp 官网](https://www.warp.dev)
- [Warp 文档](https://docs.warp.dev)
- [原版 Warp 仓库](https://github.com/warpdotdev/warp)
- [WARP.md 工程指南](WARP.md)

## 许可证

- UI 框架（`warpui_core`、`warpui`）：MIT
- 其余代码：AGPL-3.0
