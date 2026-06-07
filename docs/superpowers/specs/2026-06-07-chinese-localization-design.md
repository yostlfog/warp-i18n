# Warp 中文本地化设计文档

## 概述

为 Warp 终端添加简体中文 UI 支持。英文作为 fallback，中文通过检测 macOS 系统语言自动启用。

## 需求

- **语言**：仅简体中文 + 英文 fallback
- **触发方式**：跟随系统语言，自动检测 macOS locale
- **字符串管理**：YAML 翻译文件 + `rust-i18n` crate
- **翻译范围**：全量用户可见 UI 字符串
- **验证**：运行时 `[MISS]` 标记 + 上线前脚本扫描
- **日期时间**：暂不处理

## 架构

### i18n 模块位置

在 `crates/warp_core` 中新增 `i18n` 模块。几乎所有 workspace crate 已依赖 `warp_core`，无需新增 crate。

### 翻译文件

```
locales/
  en.yml      # 英文（fallback）
  zh-CN.yml   # 简体中文
```

### 核心 API

```rust
// crates/warp_core/src/i18n/mod.rs
use rust_i18n::t;

rust_i18n::setup! {
    default_locale: "en",
    locales: "./locales",
}

pub fn current_locale() -> &'static str {
    // 复用 app/src/terminal/platform.rs 中的系统 locale 检测逻辑
    // 返回 "en" 或 "zh-CN"
}

pub fn localize(key: &str) -> String {
    let locale = current_locale();
    let val = t!(key, locale = locale);
    if val == key {
        #[cfg(debug_assertions)]
        log::warn!("[i18n] Missing translation for key: {key} (locale: {locale})");
        format!("[MISS: {key}]")
    } else {
        val.to_string()
    }
}
```

### Release 构建

```rust
#[cfg(not(debug_assertions))]
fn localize(key: &str) -> String {
    let val = t!(key, locale = current_locale());
    if val == key { t!(key, locale = "en").to_string() } else { val }
}
```

## Key 命名规则

- `.` 分隔层级（`settings.title`）
- 全小写 + 下划线（`billing_and_usage`）
- 与代码中的变量名/模块名对应
- 中文无复数形式，不区分单复数

## 字符串提取范围

### 改造区域

| 模块 | 路径 | 示例字符串 |
|---|---|---|
| Settings | `app/src/settings_view/` | "Billing and usage"、"Appearance" |
| Terminal Banners | `app/src/terminal/view/inline_banner/` | "Learn More"、"Enable" |
| Shared Sessions | `app/src/terminal/view/inline_banner/shared_sessions.rs` | "Today" |
| AI | `app/src/ai/` | AI 助手界面文字 |
| Workspace | `app/src/workspace/` | 工作区管理 UI |
| Dialogs | `app/src/` 下的 modal/dialog | 确认框、错误提示 |

### 不改造区域

- 日志/调试信息（用户不可见）
- 内部错误消息
- 日期/时间格式（暂不处理）
- 命令行参数 help 文字

### 改造模式

```rust
// Before
"Learn More".to_owned()

// After
localize("learn_more")

// Before
write!(f, "Billing and usage")

// After
write!(f, "{}", localize("billing_and_usage"))
```

## 验证机制

### 运行时标记

`localize()` 在 debug 模式下对缺失 key 返回 `[MISS: key_name]`，UI 直接显示，方便肉眼发现遗漏。

### 脚本扫描

`script/check_i18n_coverage.sh`：

1. 扫描所有 `.rs` 文件中 `localize("...")` 调用，提取 key
2. 与 `locales/en.yml`、`locales/zh-CN.yml` 做对比
3. 输出缺失翻译和废弃翻译
4. 集成到 `./script/presubmit`

## 实施阶段

| 阶段 | 内容 |
|---|---|
| Phase 1 | `warp_core` i18n 基础设施搭建 |
| Phase 2 | 创建 `en.yml` + `zh-CN.yml`，提取全量 key |
| Phase 3 | 逐模块替换硬编码字符串 |
| Phase 4 | 编写验证脚本并集成 presubmit |
| Phase 5 | 全量测试 + 修复遗漏 |
