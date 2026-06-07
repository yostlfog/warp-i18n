# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Warp is a cross-platform terminal emulator and agentic development environment written in Rust. It features a custom GPU-rendered UI framework (WarpUI), built-in AI/agent capabilities, cloud sync (Warp Drive), and MCP (Model Context Protocol) integration.

- **Rust toolchain**: 1.92.0 (pinned in `rust-toolchain.toml`)
- **Workspace**: Cargo workspace with 72 member crates under `crates/` plus the `app/` binary
- **License**: AGPL-3.0 (most code); MIT for `warpui_core` and `warpui` crates

## Development Commands

```bash
./script/bootstrap       # Platform-specific setup (run once)
./script/run             # Build and run Warp
./script/presubmit       # Full presubmit: fmt, clippy, clang-format, wgslfmt, nextest
./script/format          # Format Rust code (uses unstable cargo fmt features)
```

### Testing

```bash
cargo nextest run --no-fail-fast --workspace --exclude command-signatures-v2  # Unit tests
cargo nextest run -p warp_completer --features v2                             # Completer v2 tests
cargo test --doc                                                             # Doc tests
```

### Linting

```bash
cargo clippy --workspace --all-targets --all-features --tests -- -D warnings
./script/run-clang-format.py -r --extensions 'c,h,cpp,m' ./crates/warpui/src/ ./app/src/  # C/C++/ObjC
```

### Running with local warp-server

```bash
cargo run --features with_local_server
SERVER_ROOT_URL=http://localhost:8082 WS_SERVER_URL=ws://localhost:8082/graphql/v2 cargo run --features with_local_server
```

## Architecture

### UI Framework (WarpUI)

`crates/warpui_core/` and `crates/warpui/` implement a custom UI framework with an Entity-Component-Handle pattern:

- A global `App` object owns all views/models (entities)
- Views reference other views via `ViewHandle<T>`, not direct ownership
- `AppContext` provides temporary handle access during render/events
- Elements describe visual layout (Flutter-inspired)
- `MouseStateHandle` must be created once during construction and cloned everywhere mouse input is tracked — inline `MouseStateHandle::default()` during rendering breaks all mouse interactions

### Main App (`app/`)

Key modules: `terminal/` (emulation, shell mgmt), `ai/` (agent mode, codebase indexing), `drive/` (cloud sync), `auth/`, `settings/`, `workspace/`, `editor/`, `completer/`, `search/`, `notebooks/`, `code_review/`, `vim/`, `voice/`, `persistence/`.

### Key Crates

| Crate | Purpose |
|---|---|
| `warp_core` | Core utilities, platform abstractions, feature flags |
| `warp_terminal` | Terminal emulation model and shell management |
| `editor` | Text editing |
| `ai` | AI agent integration, diff validation, skills |
| `mcp` | Model Context Protocol (OAuth, runtime, SSE transport) |
| `persistence` | Diesel ORM with SQLite (130+ migrations in `crates/persistence/migrations/`) |
| `graphql` / `warp_graphql_schema` | GraphQL client and schema codegen from `crates/warp_graphql_schema/api/schema.graphql` |
| `settings` / `settings_value` | Settings system with derive macros |
| `warp_features` | Feature flag definitions |
| `ipc` | Inter-process communication |
| `lsp` | Language Server Protocol support |
| `vim` | Vim emulation |
| `warp_completer` | Command completion engine |
| `warp_ripgrep` | Ripgrep integration for search |

### Feature Flags

Defined in `warp_core/src/features.rs` as `FeatureFlag` enum variants. Prefer runtime `FeatureFlag::YourFlag.is_enabled()` checks over `#[cfg(...)]` — flags should toggle without recompilation. Use `#[cfg(...)]` only for platform-specific code or dependencies that don't exist when disabled.

Flag arrays: `DOGFOOD_FLAGS` (default-on for dogfood), `PREVIEW_FLAGS`, `RELEASE_FLAGS`.

## Coding Conventions

- Context params (`AppContext`, `ViewContext`, `ModelContext`) are named `ctx` and go last (exception: closures go last)
- Remove unused params entirely — don't prefix with `_`
- Use inline format args: `eprintln!("{message}")` not `eprintln!("{}", message)`
- Don't pass `Itertools::format` results to logging macros — use `iter.join(", ")` for reusable strings
- Don't remove existing comments when making unrelated changes
- Avoid unnecessary type annotations, especially in closure params
- When adding a toggleable setting, also add the Command Palette entry and context flags
- Exhaustive match statements: avoid wildcard `_` when possible
- When adding imports, place them at the top of the file; exception: inside `cfg`-guarded branches

## Terminal Model Locking

`TerminalModel` locks are the most common source of UI freezes (beach ball on macOS). Before adding `model.lock()`:

1. Verify no caller in the call stack already holds the lock
2. Prefer passing already-locked model references down the call stack
3. Keep lock scope as short as possible
4. Don't call functions that might also lock while holding the lock

## Testing Conventions

- Unit tests go in separate files: `*_tests.rs` or `*_test.rs`, included at the end of the module:
  ```rust
  #[cfg(test)]
  #[path = "filename_tests.rs"]
  mod tests;
  ```
- Integration tests use a custom framework in `crates/integration/` with the `integration_tests` feature flag
- Integration tests run with real GPU rendering (`WARPUI_USE_REAL_DISPLAY_IN_INTEGRATION_TESTS=1`)
- `cargo nextest` is the test runner; config at `.config/nextest.toml`

## PR Workflow

Run `./script/format` and `cargo clippy` before pushing. Both must pass. Use the PR template at `.github/pull_request_template.md`. Changelog entry prefixes: `CHANGELOG-NEW-FEATURE:`, `CHANGELOG-IMPROVEMENT:`, `CHANGELOG-BUG-FIX:`.
