# Warp 中文本地化实施计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 为 Warp 终端添加简体中文 UI 支持，通过 macOS 系统语言自动切换，英文作为 fallback。

**Architecture:** 在 `crates/warp_core` 中新增 `i18n` 模块，封装 `rust-i18n` crate，提供 `localize()` 函数。翻译文件放在 `locales/` 目录下（`en.yml` + `zh-CN.yml`）。逐模块将硬编码字符串替换为 `localize()` 调用。

**Tech Stack:** Rust, `rust-i18n` v3, YAML 翻译文件

---

## File Structure

### 新建文件

| 文件 | 职责 |
|---|---|
| `locales/en.yml` | 英文翻译（fallback） |
| `locales/zh-CN.yml` | 简体中文翻译 |
| `crates/warp_core/src/i18n/mod.rs` | i18n 公共 API：`localize()`、`current_locale()` |
| `crates/warp_core/src/i18n/locale.rs` | locale 检测逻辑（从 platform.rs 迁移） |
| `crates/warp_core/src/i18n/i18n_tests.rs` | 单元测试 |
| `script/check_i18n_coverage.sh` | 翻译覆盖率检查脚本 |

### 修改文件

| 文件 | 改动 |
|---|---|
| `crates/warp_core/Cargo.toml` | 添加 `rust-i18n` 依赖 |
| `crates/warp_core/src/lib.rs` | 添加 `pub mod i18n;` |
| `app/src/settings_view/mod.rs` | 替换 ~20 个字符串 |
| `app/src/settings_view/main_page.rs` | 替换 ~30 个字符串 |
| `app/src/settings_view/appearance_page.rs` | 替换 ~60 个字符串 |
| `app/src/settings_view/features_page.rs` | 替换 ~15 个字符串 |
| `app/src/settings_view/privacy_page.rs` | 替换 ~15 个字符串 |
| `app/src/settings_view/referrals_page.rs` | 替换 ~25 个字符串 |
| `app/src/settings_view/teams_page.rs` | 替换 ~20 个字符串 |
| `app/src/settings_view/settings_file_footer.rs` | 替换 3 个字符串 |
| `app/src/terminal/view/inline_banner/*.rs` | 替换 ~60 个字符串（12 个文件） |
| `app/src/ai/agent_management/*.rs` | 替换 ~25 个字符串 |
| `app/src/workspace/close_session_confirmation_dialog.rs` | 替换 5 个字符串 |
| `app/src/workspace/delete_conversation_confirmation_dialog.rs` | 替换 5 个字符串 |
| `app/src/workspace/rewind_confirmation_dialog.rs` | 替换 5 个字符串 |
| `app/src/workspace/view/vertical_tabs.rs` | 替换 ~40 个字符串 |
| `app/src/workspace/view/left_panel.rs` | 替换 6 个字符串 |
| `app/src/workspace/view/global_search/view.rs` | 替换 3 个字符串 |
| `app/src/workspace/header_toolbar_editor.rs` | 替换 3 个字符串 |
| `app/src/workspace/header_toolbar_item.rs` | 替换 5 个字符串 |
| `./script/presubmit` | 添加 i18n 覆盖率检查 |

---

## Task 1: 搭建 i18n 基础设施

**Files:**
- Create: `crates/warp_core/src/i18n/mod.rs`
- Create: `crates/warp_core/src/i18n/locale.rs`
- Create: `crates/warp_core/src/i18n/i18n_tests.rs`
- Modify: `crates/warp_core/Cargo.toml`
- Modify: `crates/warp_core/src/lib.rs`

- [ ] **Step 1: 添加 rust-i18n 依赖**

在 `crates/warp_core/Cargo.toml` 的 `[dependencies]` 中添加：

```toml
rust-i18n = "3"
```

- [ ] **Step 2: 创建 i18n 模块目录**

```bash
mkdir -p crates/warp_core/src/i18n
```

- [ ] **Step 3: 创建 locale.rs — locale 检测**

```rust
// crates/warp_core/src/i18n/locale.rs

use std::sync::OnceLock;

/// 系统语言代码（"en" 或 "zh-CN"）
static CURRENT_LOCALE: OnceLock<String> = OnceLock::new();

/// 初始化 locale 检测，应只在程序启动时调用一次
pub fn init() {
    let locale = detect_system_locale();
    CURRENT_LOCALE.set(locale).ok();
}

/// 返回当前 locale（"en" 或 "zh-CN"）
pub fn current_locale() -> &'static str {
    CURRENT_LOCALE.get().map(|s| s.as_str()).unwrap_or("en")
}

/// 检测系统语言，返回 "zh-CN" 或 "en"
fn detect_system_locale() -> String {
    // macOS: 从 NSLocale 读取语言代码
    #[cfg(target_os = "macos")]
    {
        return detect_macos_locale();
    }
    // 其他平台 fallback
    #[allow(unreachable_code)]
    "en".to_string()
}

#[cfg(target_os = "macos")]
fn detect_macos_locale() -> String {
    use objc2_foundation::{NSLocale, NSString};
    use objc2::ClassType;

    unsafe {
        let locale = NSLocale::currentLocale();
        let lang = locale.languageCode();
        if lang.is_null() {
            return "en".to_string();
        }
        let lang_str: &NSString = &*lang;
        let rust_str = lang_str.to_string();
        if rust_str == "zh" {
            "zh-CN".to_string()
        } else {
            "en".to_string()
        }
    }
}
```

- [ ] **Step 4: 创建 mod.rs — 公共 API**

```rust
// crates/warp_core/src/i18n/mod.rs

mod locale;

use rust_i18n::t;

// 加载 locales 目录下的翻译文件
// rust-i18n 会在编译时嵌入 YAML 文件
rust_i18n::setup! {
    default_locale: "en",
    locales: "./locales",
}

pub use locale::current_locale;

/// 初始化 i18n 系统（检测系统 locale）
pub fn init() {
    locale::init();
}

/// 获取本地化字符串
///
/// - 在中文系统上返回中文翻译
/// - 在其他系统上返回英文
/// - 找不到翻译时返回 `[MISS: key]`（debug 模式）或英文 fallback（release 模式）
pub fn localize(key: &str) -> String {
    let locale = current_locale();
    let val = t!(key, locale = locale);

    if val == key {
        // 没有找到翻译，fallback 到英文
        let fallback = t!(key, locale = "en");
        if fallback == key {
            // 英文也没有，返回 missing 标记
            #[cfg(debug_assertions)]
            {
                log::warn!("[i18n] Missing translation for key: {key}");
                format!("[MISS: {key}]")
            }
            #[cfg(not(debug_assertions))]
            {
                key.to_string()
            }
        } else {
            fallback
        }
    } else {
        val
    }
}

#[cfg(test)]
#[path = "i18n_tests.rs"]
mod tests;
```

- [ ] **Step 5: 注册模块**

在 `crates/warp_core/src/lib.rs` 中，按字母顺序在 `features` 和 `interval_timer` 之间添加：

```rust
pub mod i18n;
```

- [ ] **Step 6: 创建测试文件**

```rust
// crates/warp_core/src/i18n/i18n_tests.rs

use super::*;

#[test]
fn test_localize_english_fallback() {
    // 英文系统上应返回英文
    // 测试 key 必须在 en.yml 中存在
    // 这里用一个假 key 验证 missing 处理
    let result = localize("nonexistent_test_key");
    assert!(result.contains("nonexistent_test_key") || result.starts_with("[MISS:"));
}

#[test]
fn test_current_locale_returns_value() {
    let locale = current_locale();
    assert!(locale == "en" || locale == "zh-CN");
}
```

- [ ] **Step 7: 编译验证**

```bash
cargo check -p warp_core
```

Expected: 编译通过（此时还没有翻译文件，会报错，需要先创建 Task 2 的翻译文件）

- [ ] **Step 8: Commit**

```bash
git add crates/warp_core/Cargo.toml crates/warp_core/src/lib.rs crates/warp_core/src/i18n/
git commit -m "feat(i18n): add i18n infrastructure in warp_core"
```

---

## Task 2: 创建翻译文件

**Files:**
- Create: `locales/en.yml`
- Create: `locales/zh-CN.yml`

- [ ] **Step 1: 创建 en.yml**

```yaml
# locales/en.yml
# English translations (fallback)

settings:
  title: "Settings"
  account: "Account"
  appearance: "Appearance"
  features: "Features"
  keybindings: "Key bindings"
  privacy: "Privacy"
  scripting: "Scripting"
  billing_and_usage: "Billing and usage"
  shared_blocks: "Shared blocks"
  mcp_servers: "MCP Servers"
  warp_drive: "Warp Drive"
  warp_agent: "Warp Agent"
  profiles: "Profiles"
  knowledge: "Knowledge"
  third_party_cli_agents: "Third party CLI agents"
  indexing_and_projects: "Indexing and projects"
  editor_and_code_review: "Editor and Code Review"
  environments: "Environments"
  oz_cloud_api_keys: "Oz Cloud API Keys"

settings_search_placeholder: "Search"
settings_nav_agents: "Agents"
settings_nav_code: "Code"
settings_nav_cloud_platform: "Cloud platform"
settings_no_match: "No settings match your search."
settings_try_different_keywords: "You may want to try using different keywords or checking for any possible typos."

# Settings - Main Page
account: "Account"
sign_up: "Sign up"
free_plan: "Free"
compare_plans: "Compare plans"
contact_support: "Contact support"
manage_billing: "Manage billing"
upgrade_to_turbo: "Upgrade to Turbo plan"
upgrade_to_lightspeed: "Upgrade to Lightspeed plan"
settings_sync: "Settings sync"
refer_a_friend: "Refer a friend"
version: "Version"
up_to_date: "Up to date"
check_for_updates: "Check for updates"
checking_for_update: "checking for update..."
downloading_update: "downloading update..."
update_available: "Update available"
relaunch_warp: "Relaunch Warp"
updating: "Updating..."
installed_update: "Installed update"
cant_install_update: "A new version of Warp is available but can't be installed"
update_manually: "Update Warp manually"
cant_launch_update: "A new version of Warp is installed but can't be launched."
log_out: "Log out"

# Settings - Appearance
themes: "Themes"
icon: "Icon"
window: "Window"
input: "Input"
panes: "Panes"
blocks: "Blocks"
text: "Text"
cursor: "Cursor"
tabs: "Tabs"
full_screen_apps: "Full-screen Apps"
compact_mode: "compact mode"
themes_sync_os: "themes: sync with OS"
cursor_blink: "cursor blink"
zen_mode: "zen mode"
reset_to_default: "Reset to default"
pin_to_bottom: "Pin to the bottom (Warp mode)"
pin_to_top: "Pin to the top (Reverse mode)"
start_at_top: "Start at the top (Classic mode)"
never: "Never"
on_low_dpi: "On low-DPI displays"
on_high_dpi: "On high-DPI displays"
always: "Always"
when_windowed: "When windowed"
only_on_hover: "Only on hover"
only_for_named_colors: "Only for named colors"
right: "Right"
left: "Left"
show_tab_bar_always: "Always show tab bar"
hide_tab_bar_fullscreen: "Hide tab bar if fullscreen"
show_tab_bar_hover: "Only show tab bar on hover"

# Settings - Features
left_option_meta: "Left Option key is Meta"
right_option_meta: "Right Option key is Meta"
left_alt_meta: "Left Alt key is Meta"
right_alt_meta: "Right Alt key is Meta"
warp_ssh_wrapper: "Warp SSH wrapper"
vim_unnamed_register: "Vim unnamed register as system clipboard"
vim_status_bar: "Vim status bar"
configure_hotkey: "Configure Global Hotkey"
make_default_terminal: "Make Warp the default terminal"
keybinding: "Keybinding"
cancel: "Cancel"
save: "Save"
change_keybinding: "Change keybinding"
seconds: "seconds"

# Settings - Privacy
secret_redaction: "Secret redaction"
custom_secret_redaction: "Custom secret redaction"
help_improve_warp: "Help improve Warp"
analytics_required: "On the free tier, analytics must be enabled to use AI features."
manage_your_data: "Manage your data"
visit_data_management: "Visit the data management page"
privacy_policy: "Privacy policy"
read_privacy_policy: "Read Warp's privacy policy"
add_regex_pattern: "Add regex pattern"
privacy: "Privacy"
personal: "Personal"
enterprise: "Enterprise"
enterprise_redaction_locked: "Enterprise secret redaction cannot be modified."

# Settings - Referrals
invite_friend: "Invite a friend to Warp"
referral_signup_cta: "Sign up to participate in Warp's referral program"
failed_load_referral: "Failed to load referral code."
copy_link: "Copy link"
send: "Send"
sending: "Sending..."
loading: "Loading..."
link_copied: "Link copied."
emails_sent_success: "Successfully sent emails."
emails_sent_failed: "Failed to send emails. Please try again."
referral_goodies: "Get exclusive Warp goodies when you refer someone*"
current_referral: "Current referral"
current_referrals: "Current referrals"
restrictions_apply: "Certain restrictions apply."
exclusive_theme: "Exclusive theme"
keycaps_stickers: "Keycaps + stickers"
notebook: "Notebook"
baseball_cap: "Baseball cap"
hoodie: "Hoodie"
premium_hydro_flask: "Premium Hydro Flask"
backpack: "Backpack"
enter_email: "Please enter an email."
invalid_email: "Please ensure the following email is valid: {invalid_email}"

# Settings - Teams
team_name: "Team name"
team_description: "When you create a team, you can collaborate on agent-driven development..."
leave_team: "Leave team"
delete_team: "Delete team"
create: "Create"
domains_comma_separated: "Domains, comma separated"
emails_comma_separated: "Emails, comma separated"
set: "Set"
invite: "Invite"
invalid_domains: "Some of the provided domains are invalid, or have already been added."
admin_invite_settings: "As an admin, you can choose whether to enable or disable the ability for team members to invite others by invitation link."
restrict_by_domain: "Restrict by domain -- only allow users with emails at specific domains to join your team through the invite link."
email_invitations_valid: "Email invitations are valid for 7 days."
invalid_emails: "Some of the provided email addresses are invalid, already invited, or members of the team."
you_are_offline: "You are offline."

# Settings - Footer
open_settings_file: "Open settings file"
open_file: "Open file"
fix_with_oz: "Fix with Oz"

# Settings - Split Pane
split_pane_right: "Split pane right"
split_pane_left: "Split pane left"
split_pane_down: "Split pane down"
split_pane_up: "Split pane up"
close_pane: "Close pane"

# Inline Banners
learn_more: "Learn More"
enable: "Enable"
dont_show_again: "Don't show again"
today: "Today"
environment_started: "Environment started"
remote_control_active: "Remote control active"
sharing_started: "Sharing started"
environment_ended: "Environment ended"
remote_control_stopped: "Remote control stopped"
sharing_ended: "Sharing ended"
login_for_ai: "Login for AI"
optimize_warp: "Optimize Warp for this codebase?"
optimize_warp_body: "Unlock smarter, more consistent responses by letting the Agent understand your codebase and generate rules for it. You can also do this at any point by running /init"
optimize: "Optimize"
enable_alias_expansion: "Enable alias expansion"
warp_auto_expand: "Warp can auto-expand aliases."
use_aws_bedrock: "Use AWS Bedrock?"
aws_bedrock_body: "Your Warp admin has enabled AWS Bedrock for your team."
log_into_aws: "Log into AWS"
aws_cli_required: "The AWS CLI is required to authenticate with your organization's AWS Bedrock. Install it to continue."
enable_vim: "Enable Warp's Vim keybindings?"
configure_notifications: "Configure notifications"
notifications_disabled: "We won't show this banner again, but you can always go to Settings to enable notifications."
notifications_turned_off: "Notifications were turned off, but you can always go to Settings to enable notifications."
notifications_success: "Success! You are now ready to receive desktop notifications."
notifications_denied: "Warp was denied permissions to send you notifications."
notifications_error: "Something went wrong while requesting permissions."
notifications_allow_prompt: "Don't forget to 'Allow' the permissions request to finish setting up notifications."
set_permissions: "Set permissions"
troubleshoot: "Troubleshoot"
ssh_enabled: "Warp SSH wrapper enabled"
ssh_disabled: "Warp SSH wrapper disabled"
shell_exited_prematurely: "Shell process exited prematurely!"
shell_init_output: "The output from Warp's initialization script is visible above to assist with debugging."
shell_exited: "Shell process exited"
view_in_warp: "View in Warp"
edit_in_warp: "Edit in Warp"
view_markdown: "Did you know that Warp can directly display Markdown files?"
edit_files: "Did you know that Warp can directly edit {display_name} files?"
edit_code: "Did you know that Warp can directly edit code?"
restricted_payment: "Restricted due to payment issue"
out_of_credits: "Out of credits"
explain_this: "Explain this to me."
help_fix: "Help me fix this."
help_install: "Help me install a binary/dependency. What information do I need to provide to you to do this?"
help_write_code: "Help me write some code. What information do I need to provide to you to do this?"
help_deploy: "Help me deploy my project. What information do I need to provide to you to do this?"
something_else: "Something else?"

# AI Agent Management
open_conversation: "Open conversation"
cancel_task: "Cancel task"
fork_conversation: "Fork conversation"
view_details: "View details"
copy_link_to_run: "Copy link to run"
getting_started_oz: "Getting started with Oz cloud agents"
oz_description: "Start Oz cloud agents directly in Warp from an integration (Linear, Slack)..."
oz_quick_start: "Quick start: Visit oz.warp.dev for a UI-based setup experience."
oz_manual_setup: "Manual setup: Create a Slack or Linear integration with the Oz CLI"
create_environment: "Create Environment"
create_integration: "Create an integration"
first_setup_environment: "First, set up an environment to create an integration."
task_completed: "Task completed."
waiting_for_input: "Waiting for input."
task_cancelled: "Task was cancelled."
something_went_wrong: "Something went wrong."

# Workspace - Dialogs
close_session: "Close session"
close_session_title: "Close session?"
close_session_desc: "You are about to close a session that is currently being shared. Closing it will end sharing for everyone."
delete_conversation: "Delete"
delete_conversation_title: "Delete conversation?"
delete_conversation_desc: "This conversation will be permanently deleted. This action cannot be undone."
rewind: "Rewind"
rewind_title: "Rewind"
rewind_desc: "Are you sure you want to rewind? This will restore your code and conversation to before this point, and cancel any commands the agent is currently running. A copy of the original conversation will be saved in your conversation history."
rewind_info: "Rewinding does not affect files edited manually or via shell commands."

# Workspace - Vertical Tabs
view_options: "View options"
tab_configs: "Tab configs"
no_tabs_open: "No tabs open"
no_tabs_match_search: "No tabs match your search."
untitled_tab: "Untitled tab"
pane_terminal: "Terminal"
pane_code: "Code"
pane_code_diff: "Code Diff"
pane_file: "File"
pane_notebook: "Notebook"
pane_workflow: "Workflow"
pane_settings: "Settings"
pane_env_vars: "Environment Variables"
pane_environments: "Environments"
pane_rules: "Rules"
pane_plan: "Plan"
pane_execution_profile: "Execution Profile"
pane_other: "Other"
unsaved: "Unsaved"
new_session: "New session"
branch: "Branch"
working_directory: "Working Directory"
command_conversation: "Command / Conversation"
view_as: "View as"
panes: "Panes"
tab_item: "Tab item"
focused_session: "Focused session"
summary: "Summary"
density: "Density"
pane_title_as: "Pane title as"
additional_metadata: "Additional metadata"
show: "Show"
requires_github_cli: "Requires the GitHub CLI to be installed and authenticated"
diff_stats: "Diff stats"
show_details_hover: "Show details on hover"

# Workspace - Left Panel
project_explorer: "Project explorer"
global_search: "Global search"
agent_conversations: "Agent conversations"
close_panel: "Close panel"
search_in_files: "Search in files"
toggle_case_sensitivity: "Toggle Case Sensitivity"
toggle_regex: "Toggle Regex"

# Workspace - Toolbar
edit_toolbar: "Edit toolbar"
available_items: "Available items"
tabs_panel: "Tabs Panel"
tools_panel: "Tools Panel"
agent_management: "Agent Management"
code_review: "Code Review"
notifications: "Notifications"

# Workspace - Home
welcome_warp_web: "Welcome to Warp on Web"
introducing_oz: "Introducing Oz"
oz_infinitely_scalable: "Infinitely scalable coding agent -- run in local sessions or in the cloud."
new_badge: "New"
use_codex: "Use Codex models in Warp"
codex_description: "Codex is OpenAI's most advanced agentic coding model for real-world engineering."
```

- [ ] **Step 2: 创建 zh-CN.yml**

```yaml
# locales/zh-CN.yml
# 简体中文翻译

settings:
  title: "设置"
  account: "账户"
  appearance: "外观"
  features: "功能"
  keybindings: "快捷键"
  privacy: "隐私"
  scripting: "脚本"
  billing_and_usage: "计费与用量"
  shared_blocks: "共享块"
  mcp_servers: "MCP 服务器"
  warp_drive: "Warp Drive"
  warp_agent: "Warp 智能体"
  profiles: "配置文件"
  knowledge: "知识库"
  third_party_cli_agents: "第三方 CLI 智能体"
  indexing_and_projects: "索引与项目"
  editor_and_code_review: "编辑器与代码审查"
  environments: "环境"
  oz_cloud_api_keys: "Oz 云 API 密钥"

settings_search_placeholder: "搜索"
settings_nav_agents: "智能体"
settings_nav_code: "代码"
settings_nav_cloud_platform: "云平台"
settings_no_match: "没有匹配的设置项。"
settings_try_different_keywords: "请尝试使用不同的关键词或检查是否有拼写错误。"

# Settings - Main Page
account: "账户"
sign_up: "注册"
free_plan: "免费"
compare_plans: "对比套餐"
contact_support: "联系支持"
manage_billing: "管理账单"
upgrade_to_turbo: "升级到 Turbo 套餐"
upgrade_to_lightspeed: "升级到 Lightspeed 套餐"
settings_sync: "设置同步"
refer_a_friend: "推荐好友"
version: "版本"
up_to_date: "已是最新版本"
check_for_updates: "检查更新"
checking_for_update: "正在检查更新..."
downloading_update: "正在下载更新..."
update_available: "有可用更新"
relaunch_warp: "重新启动 Warp"
updating: "更新中..."
installed_update: "已安装更新"
cant_install_update: "有新版本可用但无法安装"
update_manually: "手动更新 Warp"
cant_launch_update: "已安装新版本但无法启动。"
log_out: "退出登录"

# Settings - Appearance
themes: "主题"
icon: "图标"
window: "窗口"
input: "输入"
panes: "窗格"
blocks: "块"
text: "文本"
cursor: "光标"
tabs: "标签页"
full_screen_apps: "全屏应用"
compact_mode: "紧凑模式"
themes_sync_os: "主题：跟随系统"
cursor_blink: "光标闪烁"
zen_mode: "禅模式"
reset_to_default: "恢复默认"
pin_to_bottom: "固定到底部（Warp 模式）"
pin_to_top: "固定到顶部（反转模式）"
start_at_top: "从顶部开始（经典模式）"
never: "从不"
on_low_dpi: "低 DPI 显示器上"
on_high_dpi: "高 DPI 显示器上"
always: "总是"
when_windowed: "窗口化时"
only_on_hover: "仅悬停时"
only_for_named_colors: "仅对命名颜色"
right: "右"
left: "左"
show_tab_bar_always: "始终显示标签栏"
hide_tab_bar_fullscreen: "全屏时隐藏标签栏"
show_tab_bar_hover: "仅悬停时显示标签栏"

# Settings - Features
left_option_meta: "左侧 Option 键作为 Meta"
right_option_meta: "右侧 Option 键作为 Meta"
left_alt_meta: "左侧 Alt 键作为 Meta"
right_alt_meta: "右侧 Alt 键作为 Meta"
warp_ssh_wrapper: "Warp SSH 包装器"
vim_unnamed_register: "Vim 无名寄存器作为系统剪贴板"
vim_status_bar: "Vim 状态栏"
configure_hotkey: "配置全局快捷键"
make_default_terminal: "将 Warp 设为默认终端"
keybinding: "快捷键"
cancel: "取消"
save: "保存"
change_keybinding: "更改快捷键"
seconds: "秒"

# Settings - Privacy
secret_redaction: "密钥脱敏"
custom_secret_redaction: "自定义密钥脱敏"
help_improve_warp: "帮助改进 Warp"
analytics_required: "在免费套餐中，必须开启分析才能使用 AI 功能。"
manage_your_data: "管理你的数据"
visit_data_management: "访问数据管理页面"
privacy_policy: "隐私政策"
read_privacy_policy: "阅读 Warp 隐私政策"
add_regex_pattern: "添加正则表达式"
privacy: "隐私"
personal: "个人"
enterprise: "企业"
enterprise_redaction_locked: "企业密钥脱敏不可修改。"

# Settings - Referrals
invite_friend: "邀请好友使用 Warp"
referral_signup_cta: "注册参与 Warp 推荐计划"
failed_load_referral: "加载推荐码失败。"
copy_link: "复制链接"
send: "发送"
sending: "发送中..."
loading: "加载中..."
link_copied: "链接已复制。"
emails_sent_success: "邮件发送成功。"
emails_sent_failed: "邮件发送失败，请重试。"
referral_goodies: "推荐好友即可获得 Warp 专属礼品*"
current_referral: "当前推荐"
current_referrals: "当前推荐数"
restrictions_apply: "部分限制适用。"
exclusive_theme: "专属主题"
keycaps_stickers: "键帽 + 贴纸"
notebook: "笔记本"
baseball_cap: "棒球帽"
hoodie: "卫衣"
premium_hydro_flask: "高级保温杯"
backpack: "背包"
enter_email: "请输入邮箱。"
invalid_email: "请确保以下邮箱有效：{invalid_email}"

# Settings - Teams
team_name: "团队名称"
team_description: "创建团队后，你可以与团队成员协作进行智能体驱动的开发..."
leave_team: "退出团队"
delete_team: "删除团队"
create: "创建"
domains_comma_separated: "域名，逗号分隔"
emails_comma_separated: "邮箱，逗号分隔"
set: "设置"
invite: "邀请"
invalid_domains: "部分域名无效或已被添加。"
admin_invite_settings: "作为管理员，你可以选择是否允许团队成员通过邀请链接邀请他人。"
restrict_by_domain: "按域名限制——仅允许特定域名的用户通过邀请链接加入你的团队。"
email_invitations_valid: "邮件邀请有效期为 7 天。"
invalid_emails: "部分邮箱地址无效、已被邀请或已是团队成员。"
you_are_offline: "你当前处于离线状态。"

# Settings - Footer
open_settings_file: "打开设置文件"
open_file: "打开文件"
fix_with_oz: "使用 Oz 修复"

# Settings - Split Pane
split_pane_right: "向右分屏"
split_pane_left: "向左分屏"
split_pane_down: "向下分屏"
split_pane_up: "向上分屏"
close_pane: "关闭窗格"

# Inline Banners
learn_more: "了解更多"
enable: "启用"
dont_show_again: "不再显示"
today: "今天"
environment_started: "环境已启动"
remote_control_active: "远程控制已激活"
sharing_started: "共享已开始"
environment_ended: "环境已结束"
remote_control_stopped: "远程控制已停止"
sharing_ended: "共享已结束"
login_for_ai: "登录以使用 AI"
optimize_warp: "为当前代码库优化 Warp？"
optimize_warp_body: "通过让智能体理解你的代码库并为其生成规则，解锁更智能、更一致的回复。你也可以随时运行 /init 来完成此操作。"
optimize: "优化"
enable_alias_expansion: "启用别名展开"
warp_auto_expand: "Warp 可以自动展开别名。"
use_aws_bedrock: "使用 AWS Bedrock？"
aws_bedrock_body: "你的 Warp 管理员已为你的团队启用了 AWS Bedrock。"
log_into_aws: "登录 AWS"
aws_cli_required: "需要 AWS CLI 来验证你组织的 AWS Bedrock。请安装后继续。"
enable_vim: "启用 Warp 的 Vim 快捷键？"
configure_notifications: "配置通知"
notifications_disabled: "此横幅将不再显示，但你可以随时在设置中启用通知。"
notifications_turned_off: "通知已关闭，但你可以随时在设置中启用通知。"
notifications_success: "成功！你现在可以接收桌面通知了。"
notifications_denied: "Warp 被拒绝了发送通知的权限。"
notifications_error: "请求权限时出现错误。"
notifications_allow_prompt: "请记得点击「允许」以完成通知设置。"
set_permissions: "设置权限"
troubleshoot: "故障排除"
ssh_enabled: "Warp SSH 包装器已启用"
ssh_disabled: "Warp SSH 包装器已禁用"
shell_exited_prematurely: "Shell 进程提前退出！"
shell_init_output: "Warp 初始化脚本的输出可见于上方，以协助调试。"
shell_exited: "Shell 进程已退出"
view_in_warp: "在 Warp 中查看"
edit_in_warp: "在 Warp 中编辑"
view_markdown: "你知道吗？Warp 可以直接显示 Markdown 文件。"
edit_files: "你知道吗？Warp 可以直接编辑 {display_name} 文件。"
edit_code: "你知道吗？Warp 可以直接编辑代码。"
restricted_payment: "因付款问题受限"
out_of_credits: "额度已用完"
explain_this: "给我解释一下。"
help_fix: "帮我修复这个问题。"
help_install: "帮我安装一个二进制文件/依赖。我需要提供什么信息给你？"
help_write_code: "帮我写一些代码。我需要提供什么信息给你？"
help_deploy: "帮我部署项目。我需要提供什么信息给你？"
something_else: "其他？"

# AI Agent Management
open_conversation: "打开对话"
cancel_task: "取消任务"
fork_conversation: "分叉对话"
view_details: "查看详情"
copy_link_to_run: "复制运行链接"
getting_started_oz: "Oz 云智能体入门"
oz_description: "直接在 Warp 中通过集成（Linear、Slack）启动 Oz 云智能体..."
oz_quick_start: "快速开始：访问 oz.warp.dev 获取基于 UI 的设置体验。"
oz_manual_setup: "手动设置：使用 Oz CLI 创建 Slack 或 Linear 集成"
create_environment: "创建环境"
create_integration: "创建集成"
first_setup_environment: "首先，设置一个环境来创建集成。"
task_completed: "任务已完成。"
waiting_for_input: "等待输入。"
task_cancelled: "任务已取消。"
something_went_wrong: "出了点问题。"

# Workspace - Dialogs
close_session: "关闭会话"
close_session_title: "关闭会话？"
close_session_desc: "你即将关闭一个正在共享的会话。关闭将结束所有人的共享。"
delete_conversation: "删除"
delete_conversation_title: "删除对话？"
delete_conversation_desc: "此对话将被永久删除，此操作无法撤销。"
rewind: "回退"
rewind_title: "回退"
rewind_desc: "确定要回退吗？这将恢复你的代码和对话到此之前的状态，并取消智能体正在运行的命令。原始对话的副本将保存在你的对话历史中。"
rewind_info: "回退不会影响手动编辑或通过 Shell 命令编辑的文件。"

# Workspace - Vertical Tabs
view_options: "视图选项"
tab_configs: "标签配置"
no_tabs_open: "没有打开的标签页"
no_tabs_match_search: "没有匹配搜索的标签页。"
untitled_tab: "未命名标签页"
pane_terminal: "终端"
pane_code: "代码"
pane_code_diff: "代码对比"
pane_file: "文件"
pane_notebook: "笔记本"
pane_workflow: "工作流"
pane_settings: "设置"
pane_env_vars: "环境变量"
pane_environments: "环境"
pane_rules: "规则"
pane_plan: "计划"
pane_execution_profile: "执行配置"
pane_other: "其他"
unsaved: "未保存"
new_session: "新会话"
branch: "分支"
working_directory: "工作目录"
command_conversation: "命令 / 对话"
view_as: "视图方式"
panes: "窗格"
tab_item: "标签项"
focused_session: "当前会话"
summary: "摘要"
density: "密度"
pane_title_as: "窗格标题显示为"
additional_metadata: "附加信息"
show: "显示"
requires_github_cli: "需要安装并认证 GitHub CLI"
diff_stats: "差异统计"
show_details_hover: "悬停时显示详情"

# Workspace - Left Panel
project_explorer: "项目浏览器"
global_search: "全局搜索"
agent_conversations: "智能体对话"
close_panel: "关闭面板"
search_in_files: "在文件中搜索"
toggle_case_sensitivity: "切换大小写敏感"
toggle_regex: "切换正则表达式"

# Workspace - Toolbar
edit_toolbar: "编辑工具栏"
available_items: "可用项目"
tabs_panel: "标签栏"
tools_panel: "工具栏"
agent_management: "智能体管理"
code_review: "代码审查"
notifications: "通知"

# Workspace - Home
welcome_warp_web: "欢迎使用 Warp Web 版"
introducing_oz: "Oz 来了"
oz_infinitely_scalable: "无限扩展的编码智能体——在本地会话或云端运行。"
new_badge: "新"
use_codex: "在 Warp 中使用 Codex 模型"
codex_description: "Codex 是 OpenAI 最先进的智能体编码模型，专为真实工程场景打造。"
```

- [ ] **Step 3: 编译验证**

```bash
cargo check -p warp_core
```

Expected: 编译通过

- [ ] **Step 4: Commit**

```bash
git add locales/en.yml locales/zh-CN.yml
git commit -m "feat(i18n): add English and Chinese translation files"
```

---

## Task 3: 测试 i18n 基础设施

**Files:**
- Modify: `crates/warp_core/src/i18n/i18n_tests.rs`

- [ ] **Step 1: 运行测试**

```bash
cargo nextest run -p warp_core i18n
```

Expected: 测试通过

- [ ] **Step 2: 验证 locale 检测**

在 macOS 中文系统上运行：
```bash
cargo run -p warp_core --example locale_check 2>/dev/null || cargo test -p warp_core i18n -- --nocapture
```

Expected: 输出 `zh-CN`

- [ ] **Step 3: Commit（如有修改）**

```bash
git add crates/warp_core/src/i18n/
git commit -m "test(i18n): verify i18n infrastructure works"
```

---

## Task 4: Settings 模块 — SettingsSection Display

**Files:**
- Modify: `app/src/settings_view/mod.rs`

- [ ] **Step 1: 替换 SettingsSection Display impl**

读取 `app/src/settings_view/mod.rs`，找到 `impl fmt::Display for SettingsSection`（约 284-304 行），将每个 `write!(f, "...")` 替换为使用 `localize()`。

在文件顶部添加导入：
```rust
use warp_core::i18n::localize;
```

替换 Display impl 中的每个分支：
```rust
impl fmt::Display for SettingsSection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Account => write!(f, "{}", localize("settings.account")),
            Self::Appearance => write!(f, "{}", localize("settings.appearance")),
            Self::Features => write!(f, "{}", localize("settings.features")),
            Self::Keybindings => write!(f, "{}", localize("settings.keybindings")),
            Self::Privacy => write!(f, "{}", localize("settings.privacy")),
            Self::Scripting => write!(f, "{}", localize("settings.scripting")),
            Self::BillingAndUsage => write!(f, "{}", localize("settings.billing_and_usage")),
            Self::SharedBlocks => write!(f, "{}", localize("settings.shared_blocks")),
            Self::McpServers => write!(f, "{}", localize("settings.mcp_servers")),
            Self::WarpDrive => write!(f, "{}", localize("settings.warp_drive")),
            Self::WarpAgent => write!(f, "{}", localize("settings.warp_agent")),
            Self::Profiles => write!(f, "{}", localize("settings.profiles")),
            Self::Knowledge => write!(f, "{}", localize("settings.knowledge")),
            Self::ThirdPartyCliAgents => write!(f, "{}", localize("settings.third_party_cli_agents")),
            Self::IndexingAndProjects => write!(f, "{}", localize("settings.indexing_and_projects")),
            Self::EditorAndCodeReview => write!(f, "{}", localize("settings.editor_and_code_review")),
            Self::Environments => write!(f, "{}", localize("settings.environments")),
            Self::OzCloudApiKeys => write!(f, "{}", localize("settings.oz_cloud_api_keys")),
        }
    }
}
```

注意：`FromStr` impl（约 373-406 行）中的字符串也要保持一致，但 `FromStr` 用于解析输入，可能需要保留英文作为解析 key。请读取文件确认后再决定。

- [ ] **Step 2: 替换 mod.rs 中的其他字符串**

替换以下位置的字符串（使用 `localize()`）：
- "Search" placeholder → `localize("settings_search_placeholder")`
- "Agents", "Code", "Cloud platform" → `localize("settings_nav_agents")` 等
- "Split pane right/left/down/up", "Close pane" → `localize("split_pane_right")` 等
- "No settings match your search." → `localize("settings_no_match")`
- "Settings" pane header → `localize("settings.title")`

- [ ] **Step 3: 编译验证**

```bash
cargo check -p warp
```

Expected: 编译通过

- [ ] **Step 4: Commit**

```bash
git add app/src/settings_view/mod.rs
git commit -m "feat(i18n): localize SettingsSection display and nav strings"
```

---

## Task 5: Settings 模块 — main_page.rs

**Files:**
- Modify: `app/src/settings_view/main_page.rs`

- [ ] **Step 1: 添加导入**

在文件顶部添加：
```rust
use warp_core::i18n::localize;
```

- [ ] **Step 2: 替换所有用户可见字符串**

读取文件，将以下常量和字符串替换为 `localize()` 调用：

```rust
// 替换常量定义
const REFERRAL_CTA: &str = ...;  // → 改为函数调用 localize("...")

// 或者如果常量被多处引用，保持 const 但改为 localize 调用
// 注意：const 不能调用函数，需要改为 lazy_static 或 inline localize 调用
```

具体替换列表（约 30 个字符串）：
- "Account" → `localize("account")`
- "Sign up" → `localize("sign_up")`
- "Free" → `localize("free_plan")`
- "Compare plans" → `localize("compare_plans")`
- "Contact support" → `localize("contact_support")`
- "Manage billing" → `localize("manage_billing")`
- "Upgrade to Turbo plan" → `localize("upgrade_to_turbo")`
- "Upgrade to Lightspeed plan" → `localize("upgrade_to_lightspeed")`
- "Settings sync" → `localize("settings_sync")`
- "Refer a friend" → `localize("refer_a_friend")`
- "Version" → `localize("version")`
- "Up to date" → `localize("up_to_date")`
- "Check for updates" → `localize("check_for_updates")`
- "checking for update..." → `localize("checking_for_update")`
- "downloading update..." → `localize("downloading_update")`
- "Update available" → `localize("update_available")`
- "Relaunch Warp" → `localize("relaunch_warp")`
- "Updating..." → `localize("updating")`
- "Installed update" → `localize("installed_update")`
- "Update Warp manually" → `localize("update_manually")`
- "Log out" → `localize("log_out")`

- [ ] **Step 3: 编译验证**

```bash
cargo check -p warp
```

Expected: 编译通过

- [ ] **Step 4: Commit**

```bash
git add app/src/settings_view/main_page.rs
git commit -m "feat(i18n): localize settings main page strings"
```

---

## Task 6: Settings 模块 — appearance_page.rs

**Files:**
- Modify: `app/src/settings_view/appearance_page.rs`

- [ ] **Step 1: 添加导入**

```rust
use warp_core::i18n::localize;
```

- [ ] **Step 2: 替换 category 名称**

替换约 10 个 category 标签（约 1325-1491 行）：
- "Themes" → `localize("themes")`
- "Icon" → `localize("icon")`
- "Window" → `localize("window")`
- "Input" → `localize("input")`
- "Panes" → `localize("panes")`
- "Blocks" → `localize("blocks")`
- "Text" → `localize("text")`
- "Cursor" → `localize("cursor")`
- "Tabs" → `localize("tabs")`
- "Full-screen Apps" → `localize("full_screen_apps")`

- [ ] **Step 3: 替换 toggle 描述**

替换约 30 个 toggle 描述字符串（约 134-455 行）。

- [ ] **Step 4: 替换 dropdown 标签**

替换约 20 个 dropdown 选项标签。

- [ ] **Step 5: 替换其他字符串**

替换 "Reset to default" 等。

- [ ] **Step 6: 编译验证**

```bash
cargo check -p warp
```

Expected: 编译通过

- [ ] **Step 7: Commit**

```bash
git add app/src/settings_view/appearance_page.rs
git commit -m "feat(i18n): localize appearance page strings"
```

---

## Task 7: Settings 模块 — features_page.rs, privacy_page.rs, referrals_page.rs, teams_page.rs, settings_file_footer.rs

**Files:**
- Modify: `app/src/settings_view/features_page.rs`
- Modify: `app/src/settings_view/privacy_page.rs`
- Modify: `app/src/settings_view/referrals_page.rs`
- Modify: `app/src/settings_view/teams_page.rs`
- Modify: `app/src/settings_view/settings_file_footer.rs`

对每个文件重复以下步骤：

- [ ] **Step 1: features_page.rs — 添加导入并替换字符串**

添加 `use warp_core::i18n::localize;`，替换约 15 个字符串：
- "Left Option key is Meta" → `localize("left_option_meta")`
- "Right Option key is Meta" → `localize("right_option_meta")`
- "Warp SSH wrapper" → `localize("warp_ssh_wrapper")`
- "Vim unnamed register as system clipboard" → `localize("vim_unnamed_register")`
- "Vim status bar" → `localize("vim_status_bar")`
- "Configure Global Hotkey" → `localize("configure_hotkey")`
- "Make Warp the default terminal" → `localize("make_default_terminal")`
- "Keybinding" → `localize("keybinding")`
- "Cancel" → `localize("cancel")`
- "Save" → `localize("save")`
- "Change keybinding" → `localize("change_keybinding")`
- "seconds" → `localize("seconds")`

```bash
git add app/src/settings_view/features_page.rs
git commit -m "feat(i18n): localize features page strings"
```

- [ ] **Step 2: privacy_page.rs — 添加导入并替换字符串**

替换约 15 个字符串：
- "Secret redaction" → `localize("secret_redaction")`
- "Custom secret redaction" → `localize("custom_secret_redaction")`
- "Help improve Warp" → `localize("help_improve_warp")`
- "Manage your data" → `localize("manage_your_data")`
- "Privacy policy" → `localize("privacy_policy")`
- "Privacy" → `localize("privacy")`
- "Personal" → `localize("personal")`
- "Enterprise" → `localize("enterprise")`

```bash
git add app/src/settings_view/privacy_page.rs
git commit -m "feat(i18n): localize privacy page strings"
```

- [ ] **Step 3: referrals_page.rs — 添加导入并替换字符串**

替换约 25 个字符串。注意含参数的字符串如 `"Please ensure the following email is valid: {invalid_email}"` 需要用 `format!` 包装：
```rust
format!("{}", &localize("invalid_email").replace("{invalid_email}", &invalid_email))
```

```bash
git add app/src/settings_view/referrals_page.rs
git commit -m "feat(i18n): localize referrals page strings"
```

- [ ] **Step 4: teams_page.rs — 添加导入并替换字符串**

替换约 20 个字符串。

```bash
git add app/src/settings_view/teams_page.rs
git commit -m "feat(i18n): localize teams page strings"
```

- [ ] **Step 5: settings_file_footer.rs — 添加导入并替换字符串**

替换 3 个字符串：
- "Open settings file" → `localize("open_settings_file")`
- "Open file" → `localize("open_file")`
- "Fix with Oz" → `localize("fix_with_oz")`

```bash
git add app/src/settings_view/settings_file_footer.rs
git commit -m "feat(i18n): localize settings file footer strings"
```

- [ ] **Step 6: 编译验证**

```bash
cargo check -p warp
```

Expected: 编译通过

---

## Task 8: Inline Banners 模块

**Files:**
- Modify: `app/src/terminal/view/inline_banner/shared_sessions.rs`
- Modify: `app/src/terminal/view/inline_banner/anonymous_user_ai_sign_up.rs`
- Modify: `app/src/terminal/view/inline_banner/agent_mode_setup.rs`
- Modify: `app/src/terminal/view/inline_banner/alias_expansion.rs`
- Modify: `app/src/terminal/view/inline_banner/aws_bedrock_login.rs`
- Modify: `app/src/terminal/view/inline_banner/aws_cli_not_installed.rs`
- Modify: `app/src/terminal/view/inline_banner/vim_mode.rs`
- Modify: `app/src/terminal/view/inline_banner/notifications_discovery.rs`
- Modify: `app/src/terminal/view/inline_banner/notifications_error.rs`
- Modify: `app/src/terminal/view/inline_banner/ssh.rs`
- Modify: `app/src/terminal/view/inline_banner/shell_process_terminated.rs`
- Modify: `app/src/terminal/view/inline_banner/open_in_warp.rs`
- Modify: `app/src/terminal/view/inline_banner/prompt_suggestions.rs`

对每个文件重复以下步骤：

- [ ] **Step 1: shared_sessions.rs**

添加 `use warp_core::i18n::localize;`

替换：
- `"Today"` → `localize("today")`
- `"Environment started"` → `localize("environment_started")`
- `"Remote control active"` → `localize("remote_control_active")`
- `"Sharing started"` → `localize("sharing_started")`
- `"Environment ended"` → `localize("environment_ended")`
- `"Remote control stopped"` → `localize("remote_control_stopped")`
- `"Sharing ended"` → `localize("sharing_ended")`

注意：日期格式 `datetime.format("%B %e")` 暂不处理（按设计文档）。

```bash
git add app/src/terminal/view/inline_banner/shared_sessions.rs
git commit -m "feat(i18n): localize shared sessions banner"
```

- [ ] **Step 2: anonymous_user_ai_sign_up.rs**

替换：
- "Login for AI" → `localize("login_for_ai")`
- "Sign Up" → `localize("sign_up")`

```bash
git add app/src/terminal/view/inline_banner/anonymous_user_ai_sign_up.rs
git commit -m "feat(i18n): localize AI sign up banner"
```

- [ ] **Step 3: agent_mode_setup.rs**

替换 3 个字符串。

```bash
git add app/src/terminal/view/inline_banner/agent_mode_setup.rs
git commit -m "feat(i18n): localize agent mode setup banner"
```

- [ ] **Step 4: alias_expansion.rs**

替换 2 个字符串。

```bash
git add app/src/terminal/view/inline_banner/alias_expansion.rs
git commit -m "feat(i18n): localize alias expansion banner"
```

- [ ] **Step 5: aws_bedrock_login.rs**

替换 4 个字符串。

```bash
git add app/src/terminal/view/inline_banner/aws_bedrock_login.rs
git commit -m "feat(i18n): localize AWS Bedrock banner"
```

- [ ] **Step 6: aws_cli_not_installed.rs**

替换 2 个字符串。

```bash
git add app/src/terminal/view/inline_banner/aws_cli_not_installed.rs
git commit -m "feat(i18n): localize AWS CLI banner"
```

- [ ] **Step 7: vim_mode.rs**

替换 2 个字符串。

```bash
git add app/src/terminal/view/inline_banner/vim_mode.rs
git commit -m "feat(i18n): localize vim mode banner"
```

- [ ] **Step 8: notifications_discovery.rs**

替换约 10 个字符串。

```bash
git add app/src/terminal/view/inline_banner/notifications_discovery.rs
git commit -m "feat(i18n): localize notifications discovery banner"
```

- [ ] **Step 9: notifications_error.rs**

替换 2 个字符串。

```bash
git add app/src/terminal/view/inline_banner/notifications_error.rs
git commit -m "feat(i18n): localize notifications error banner"
```

- [ ] **Step 10: ssh.rs**

替换 4 个字符串。

```bash
git add app/src/terminal/view/inline_banner/ssh.rs
git commit -m "feat(i18n): localize SSH banner"
```

- [ ] **Step 11: shell_process_terminated.rs**

替换 3 个字符串。

```bash
git add app/src/terminal/view/inline_banner/shell_process_terminated.rs
git commit -m "feat(i18n): localize shell terminated banner"
```

- [ ] **Step 12: open_in_warp.rs**

替换约 5 个字符串。注意含参数的字符串：
```rust
// "Did you know that Warp can directly edit {display_name} files?"
format!("{}", &localize("edit_files").replace("{display_name}", &display_name))
```

```bash
git add app/src/terminal/view/inline_banner/open_in_warp.rs
git commit -m "feat(i18n): localize open in warp banner"
```

- [ ] **Step 13: prompt_suggestions.rs**

替换约 6 个字符串。

```bash
git add app/src/terminal/view/inline_banner/prompt_suggestions.rs
git commit -m "feat(i18n): localize prompt suggestions banner"
```

- [ ] **Step 14: 编译验证**

```bash
cargo check -p warp
```

Expected: 编译通过

---

## Task 9: AI Agent Management 模块

**Files:**
- Modify: `app/src/ai/agent_management/details_action_buttons.rs`
- Modify: `app/src/ai/agent_management/cloud_setup_guide_view.rs`
- Modify: `app/src/ai/agent_management/agent_management_model.rs`

- [ ] **Step 1: details_action_buttons.rs**

添加 `use warp_core::i18n::localize;`

替换 5 个字符串：
- "Open conversation" → `localize("open_conversation")`
- "Cancel task" → `localize("cancel_task")`
- "Fork conversation" → `localize("fork_conversation")`
- "View details" → `localize("view_details")`
- "Copy link to run" → `localize("copy_link_to_run")`

```bash
git add app/src/ai/agent_management/details_action_buttons.rs
git commit -m "feat(i18n): localize agent action buttons"
```

- [ ] **Step 2: cloud_setup_guide_view.rs**

替换约 15 个字符串：
- "Getting started with Oz cloud agents" → `localize("getting_started_oz")`
- "Start Oz cloud agents..." → `localize("oz_description")`
- "Quick start: ..." → `localize("oz_quick_start")`
- "Manual setup: ..." → `localize("oz_manual_setup")`
- "Create Environment" → `localize("create_environment")`
- "Create an integration" → `localize("create_integration")`
- "First, set up an environment..." → `localize("first_setup_environment")`

```bash
git add app/src/ai/agent_management/cloud_setup_guide_view.rs
git commit -m "feat(i18n): localize cloud setup guide"
```

- [ ] **Step 3: agent_management_model.rs**

替换 6 个通知字符串：
- "Task completed." → `localize("task_completed")`
- "Waiting for input." → `localize("waiting_for_input")`
- "Task was cancelled." → `localize("task_cancelled")`
- "Something went wrong." → `localize("something_went_wrong")`

```bash
git add app/src/ai/agent_management/agent_management_model.rs
git commit -m "feat(i18n): localize agent management notifications"
```

- [ ] **Step 4: 编译验证**

```bash
cargo check -p warp
```

Expected: 编译通过

---

## Task 10: Workspace 对话框模块

**Files:**
- Modify: `app/src/workspace/close_session_confirmation_dialog.rs`
- Modify: `app/src/workspace/delete_conversation_confirmation_dialog.rs`
- Modify: `app/src/workspace/rewind_confirmation_dialog.rs`

- [ ] **Step 1: close_session_confirmation_dialog.rs**

添加 `use warp_core::i18n::localize;`

替换 5 个字符串：
- "Don't show again." → `localize("dont_show_again")`
- "Close session" → `localize("close_session")`
- "Cancel" → `localize("cancel")`
- "Close session?" → `localize("close_session_title")`
- "You are about to close..." → `localize("close_session_desc")`

```bash
git add app/src/workspace/close_session_confirmation_dialog.rs
git commit -m "feat(i18n): localize close session dialog"
```

- [ ] **Step 2: delete_conversation_confirmation_dialog.rs**

替换 5 个字符串：
- "Cancel" → `localize("cancel")`
- "Delete" → `localize("delete_conversation")`
- "Delete '{}'?" → `format!("{}?", localize("delete_conversation"))` + 替换 `{}`
- "Delete conversation?" → `localize("delete_conversation_title")`
- "This conversation will be permanently deleted..." → `localize("delete_conversation_desc")`

注意：`"Delete '{}'?"` 是带参数的格式化字符串，需要特殊处理：
```rust
// 原代码
format!("Delete '{}'?", conversation_name)
// 改为
format!("{} '{}'?", localize("delete_conversation"), conversation_name)
```

```bash
git add app/src/workspace/delete_conversation_confirmation_dialog.rs
git commit -m "feat(i18n): localize delete conversation dialog"
```

- [ ] **Step 3: rewind_confirmation_dialog.rs**

替换 5 个字符串：
- "Rewind" (button) → `localize("rewind")`
- "Cancel" → `localize("cancel")`
- "Rewinding does not affect files..." → `localize("rewind_info")`
- "Rewind" (title) → `localize("rewind_title")`
- "Are you sure you want to rewind?..." → `localize("rewind_desc")`

```bash
git add app/src/workspace/rewind_confirmation_dialog.rs
git commit -m "feat(i18n): localize rewind dialog"
```

- [ ] **Step 4: 编译验证**

```bash
cargo check -p warp
```

Expected: 编译通过

---

## Task 11: Workspace 视图模块

**Files:**
- Modify: `app/src/workspace/view/vertical_tabs.rs`
- Modify: `app/src/workspace/view/left_panel.rs`
- Modify: `app/src/workspace/view/global_search/view.rs`
- Modify: `app/src/workspace/view/codex_modal.rs`
- Modify: `app/src/workspace/view/launch_modal/oz_launch.rs`

- [ ] **Step 1: vertical_tabs.rs**

添加 `use warp_core::i18n::localize;`

替换约 40 个字符串：
- "View options" → `localize("view_options")`
- "Tab configs" → `localize("tab_configs")`
- "No tabs open" → `localize("no_tabs_open")`
- "No tabs match your search." → `localize("no_tabs_match_search")`
- "Untitled tab" → `localize("untitled_tab")`
- Pane 类型标签（Terminal, Code, Code Diff 等）→ `localize("pane_terminal")` 等
- "Unsaved" → `localize("unsaved")`
- "New session" → `localize("new_session")`
- Subtitle 标签（Branch, Working Directory, Command / Conversation）→ `localize("branch")` 等
- "View as" → `localize("view_as")`
- "Panes" / "Tabs" → `localize("panes")` / `localize("tabs")`
- 其他标签

```bash
git add app/src/workspace/view/vertical_tabs.rs
git commit -m "feat(i18n): localize vertical tabs strings"
```

- [ ] **Step 2: left_panel.rs**

替换 6 个字符串：
- "Project explorer" → `localize("project_explorer")`
- "Global search" → `localize("global_search")`
- "Warp Drive" → `localize("warp_drive")`（注意：已在 settings 中有此 key）
- "Agent conversations" → `localize("agent_conversations")`
- "Close panel" → `localize("close_panel")`

```bash
git add app/src/workspace/view/left_panel.rs
git commit -m "feat(i18n): localize left panel tooltips"
```

- [ ] **Step 3: global_search/view.rs**

替换 3 个字符串：
- "Search in files" → `localize("search_in_files")`
- "Toggle Case Sensitivity" → `localize("toggle_case_sensitivity")`
- "Toggle Regex" → `localize("toggle_regex")`

```bash
git add app/src/workspace/view/global_search/view.rs
git commit -m "feat(i18n): localize global search strings"
```

- [ ] **Step 4: codex_modal.rs**

替换 3 个字符串：
- "New" → `localize("new_badge")`
- "Use Codex models in Warp" → `localize("use_codex")`
- "Codex is OpenAI's most advanced..." → `localize("codex_description")`

```bash
git add app/src/workspace/view/codex_modal.rs
git commit -m "feat(i18n): localize Codex modal"
```

- [ ] **Step 5: oz_launch.rs**

替换 2 个字符串：
- "Introducing Oz" → `localize("introducing_oz")`
- "Infinitely scalable coding agent..." → `localize("oz_infinitely_scalable")`

```bash
git add app/src/workspace/view/launch_modal/oz_launch.rs
git commit -m "feat(i18n): localize Oz launch modal"
```

- [ ] **Step 6: 编译验证**

```bash
cargo check -p warp
```

Expected: 编译通过

---

## Task 12: Workspace 工具栏和 Home 模块

**Files:**
- Modify: `app/src/workspace/header_toolbar_editor.rs`
- Modify: `app/src/workspace/header_toolbar_item.rs`
- Modify: `app/src/workspace/home.rs`

- [ ] **Step 1: header_toolbar_editor.rs**

替换 3 个字符串：
- "Edit toolbar" → `localize("edit_toolbar")`
- "Available items" → `localize("available_items")`

```bash
git add app/src/workspace/header_toolbar_editor.rs
git commit -m "feat(i18n): localize toolbar editor"
```

- [ ] **Step 2: header_toolbar_item.rs**

替换 5 个字符串：
- "Tabs Panel" → `localize("tabs_panel")`
- "Tools Panel" → `localize("tools_panel")`
- "Agent Management" → `localize("agent_management")`
- "Code Review" → `localize("code_review")`
- "Notifications" → `localize("notifications")`

```bash
git add app/src/workspace/header_toolbar_item.rs
git commit -m "feat(i18n): localize toolbar items"
```

- [ ] **Step 3: home.rs**

替换 1 个字符串：
- "Welcome to Warp on Web" → `localize("welcome_warp_web")`

```bash
git add app/src/workspace/home.rs
git commit -m "feat(i18n): localize home page"
```

- [ ] **Step 4: 编译验证**

```bash
cargo check -p warp
```

Expected: 编译通过

---

## Task 13: 初始化 i18n 系统

**Files:**
- Modify: `app/src/main.rs` 或 `app/src/lib.rs`（需确认入口点）

- [ ] **Step 1: 在应用启动时初始化 i18n**

读取 `app/src/main.rs` 或 `app/src/lib.rs`，找到程序入口点，在最开始的位置添加：

```rust
warp_core::i18n::init();
```

确保这行在所有 UI 代码之前执行。

- [ ] **Step 2: 编译验证**

```bash
cargo check -p warp
```

Expected: 编译通过

- [ ] **Step 3: Commit**

```bash
git add app/src/main.rs  # 或 lib.rs
git commit -m "feat(i18n): initialize i18n system at app startup"
```

---

## Task 14: 翻译覆盖率检查脚本

**Files:**
- Create: `script/check_i18n_coverage.sh`
- Modify: `./script/presubmit`

- [ ] **Step 1: 创建覆盖率检查脚本**

```bash
#!/usr/bin/env bash
# script/check_i18n_coverage.sh
# 检查 i18n 翻译覆盖率：代码中的 key 是否都在 YAML 文件中

set -euo pipefail

echo "=== i18n Coverage Check ==="

# 从代码中提取所有 localize("...") 调用的 key
CODE_KEYS=$(grep -rhoP 'localize\("([^"]+)"\)' --include='*.rs' crates/ app/ \
    | sed 's/localize("//;s/")//' \
    | sort -u)

# 从 YAML 文件中提取所有 key
# 简单的 YAML key 提取（顶层和二级）
EN_KEYS=$(grep -hoP '^\s+\w[\w_]*:' locales/en.yml \
    | sed 's/^\s*//;s/:$//' \
    | sort -u)

# 检查代码中有但 YAML 中没有的 key
MISSING=0
while IFS= read -r key; do
    if ! echo "$EN_KEYS" | grep -qx "$key"; then
        echo "  MISSING in YAML: $key"
        MISSING=$((MISSING + 1))
    fi
done <<< "$CODE_KEYS"

# 检查 YAML 中有但代码中没有的 key（废弃翻译）
UNUSED=0
while IFS= read -r key; do
    if ! echo "$CODE_KEYS" | grep -qx "$key"; then
        echo "  UNUSED in YAML: $key"
        UNUSED=$((UNUSED + 1))
    fi
done <<< "$EN_KEYS"

if [ $MISSING -gt 0 ]; then
    echo "ERROR: $MISSING keys missing from translation files"
    exit 1
fi

if [ $UNUSED -gt 0 ]; then
    echo "WARNING: $UNUSED unused keys in translation files"
fi

echo "=== i18n Coverage Check Passed ==="
```

- [ ] **Step 2: 添加执行权限**

```bash
chmod +x script/check_i18n_coverage.sh
```

- [ ] **Step 3: 集成到 presubmit**

读取 `./script/presubmit`，在测试检查之后添加：

```bash
echo "Running i18n coverage check..."
./script/check_i18n_coverage.sh || exit 1
```

- [ ] **Step 4: 测试脚本**

```bash
./script/check_i18n_coverage.sh
```

Expected: 输出 "i18n Coverage Check Passed"

- [ ] **Step 5: Commit**

```bash
git add script/check_i18n_coverage.sh ./script/presubmit
git commit -m "feat(i18n): add i18n coverage check to presubmit"
```

---

## Task 15: 全量编译和测试

- [ ] **Step 1: 全量编译**

```bash
cargo build
```

Expected: 编译通过

- [ ] **Step 2: 运行单元测试**

```bash
cargo nextest run --no-fail-fast --workspace --exclude command-signatures-v2
```

Expected: 所有测试通过

- [ ] **Step 3: 运行 doc 测试**

```bash
cargo test --doc
```

Expected: 通过

- [ ] **Step 4: 运行 presubmit**

```bash
./script/presubmit
```

Expected: 所有检查通过

- [ ] **Step 5: 运行覆盖率脚本**

```bash
./script/check_i18n_coverage.sh
```

Expected: 通过

- [ ] **Step 6: 最终 Commit**

```bash
git add -A
git commit -m "feat(i18n): complete Chinese localization for Warp UI"
```
