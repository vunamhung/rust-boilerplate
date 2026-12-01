# Rust Boilerplate (GPUI Desktop) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build and publish `vunamhung/rust-boilerplate` as a production-ready, high-performance Rust + GPUI desktop application GitHub Template Repository.

**Architecture:** Clean 4-crate Cargo workspace (`app` -> `ui` & `infra` -> `core`) keeping pure domain logic free of GPUI dependencies for fast unit testing, while pairing `gpui` + `gpui-component` with a Tokio async bridge, SQLite migrations, TOML config persistence, `rust-i18n`, and `tracing` file logging.

**Tech Stack:** Rust (`edition = "2024"`), `gpui`, `gpui-component` (`0.12.0`), `tokio`, `async-channel`, `rusqlite` (`bundled`), `serde` + `toml` + `dirs`, `thiserror` + `anyhow`, `tracing` + `tracing-appender`, `rust-i18n`, `rust-embed`, `just`, GitHub Actions.

**Spec:** [rust-boilerplate-design.md](file:///Users/hungvn6.sc/.gemini/antigravity/brain/1a0ed86f-c944-4ecb-bd40-2d10b1bfc137/rust-boilerplate-design.md)

## Global Constraints

- Rust `edition = "2024"`, toolchain pinned via `rust-toolchain.toml`.
- Target directory: `/Users/hungvn6.sc/github/mine/rust-boilerplate`, remote `github.com/vunamhung/rust-boilerplate` (Template Repository).
- 100% English for all UI strings, comments, and documentation in `rust-boilerplate`.
- Keep source files focused and concise (<= 250 lines per file), DRY and SOLID.
- Single synchronized `gpui` dependency version across `[workspace.dependencies]` matching `gpui-component = "0.12.0"`.
- Cross-platform support: macOS (Metal), Linux (Vulkan/Wayland/X11), Windows (DirectX).
- Strict workspace lints: `unsafe_code = "deny"`, `clippy::pedantic = "warn"`, `clippy::unwrap_used = "deny"`, `clippy::dbg_macro = "deny"`.

## Review Focus

- Missing or corrupted `config.toml` on startup must not panic; missing returns defaults and corrupted returns a typed error.
- Re-running SQLite migrations on an already-migrated database must be idempotent (`PRAGMA user_version`).
- Blank or whitespace-only user input (e.g., note title) must be rejected at the `core` validation boundary.
- Restoring corrupted/zero-sized window geometry from config must clamp to safe minimum dimensions.
- Dropping a receiver or closing the async bridge channel during shutdown must fail cleanly without panicking.

---

### Task 1: Workspace Scaffold, Profiles, Lints & Tooling

**Files:**
- Create: `/Users/hungvn6.sc/github/mine/rust-boilerplate/Cargo.toml`
- Create: `/Users/hungvn6.sc/github/mine/rust-boilerplate/rust-toolchain.toml`
- Create: `/Users/hungvn6.sc/github/mine/rust-boilerplate/.cargo/config.toml`
- Create: `/Users/hungvn6.sc/github/mine/rust-boilerplate/deny.toml`
- Create: `/Users/hungvn6.sc/github/mine/rust-boilerplate/justfile`
- Create: `/Users/hungvn6.sc/github/mine/rust-boilerplate/.gitignore`
- Create: `/Users/hungvn6.sc/github/mine/rust-boilerplate/docs/superpowers/specs/2026-12-01-rust-boilerplate-design.md`
- Create: `/Users/hungvn6.sc/github/mine/rust-boilerplate/docs/superpowers/plans/2026-12-01-rust-boilerplate-plan.md`

**Interfaces:**
- Produces: Workspace dependency table (`gpui`, `gpui-component`, `tokio`, `async-channel`, `rusqlite`, `serde`, `toml`, `dirs`, `thiserror`, `anyhow`, `tracing`, `tracing-subscriber`, `tracing-appender`, `rust-i18n`, `rust-embed`, `tempfile`), `[profile.dev.package."*"] opt-level = 2`, `[profile.release]`, `[profile.dist]`, and `[workspace.lints]`.

- [ ] **Step 1: Initialize repository and copy design/plan docs**
  Create `/Users/hungvn6.sc/github/mine/rust-boilerplate`, run `git init -b main`, and copy the approved design doc and plan into `docs/superpowers/`.

- [ ] **Step 2: Write workspace `Cargo.toml`, `rust-toolchain.toml`, `.cargo/config.toml`, `deny.toml`, `justfile`, `.gitignore`**
  Configure `members = ["crates/core", "crates/infra", "crates/ui", "crates/app"]`, `edition = "2024"`, `[workspace.dependencies]`, `[workspace.lints]`, dev/release/dist profiles, and `justfile` recipes (`dev`, `check`, `test`, `lint`, `fmt`, `deny`, `dist`).

- [ ] **Step 3: Verify workspace metadata & dependency resolution**
  Run: `cargo metadata --no-deps --format-version 1` (once stub crates exist or after Task 2 stub) — verify JSON outputs cleanly with 0 errors.

- [ ] **Step 4: Commit**
  `git add -A && git commit -m "chore: initialize workspace scaffold, profiles, lints, and tooling"`

---

### Task 2: `core` Crate — Domain Models, State & Typed Errors

**Files:**
- Create: `/Users/hungvn6.sc/github/mine/rust-boilerplate/crates/core/Cargo.toml`
- Create: `/Users/hungvn6.sc/github/mine/rust-boilerplate/crates/core/src/lib.rs`
- Create: `/Users/hungvn6.sc/github/mine/rust-boilerplate/crates/core/src/error.rs`
- Create: `/Users/hungvn6.sc/github/mine/rust-boilerplate/crates/core/src/models.rs`
- Create: `/Users/hungvn6.sc/github/mine/rust-boilerplate/crates/core/src/settings.rs`

**Interfaces:**
- Produces:
  - `CoreError` (`Validation(String)`, `NotFound(String)`, `Storage(String)`, `Config(String)`)
  - `Note { id: i64, title: String, completed: bool, created_at: i64 }`
  - `NewNote::try_new(title: impl Into<String>) -> Result<Self, CoreError>`
  - `ThemePreference` (`System`, `Light`, `Dark`)
  - `WindowGeometry { width: f32, height: f32 }` with `WindowGeometry::clamped(self) -> Self`
  - `AppConfig { theme: ThemePreference, locale: String, window: WindowGeometry }`

- [ ] **Step 1: Write failing unit tests in `crates/core/src/models.rs` and `crates/core/src/settings.rs`**
  - `test_note_title_rejects_blank`: `NewNote::try_new("   ")` returns `Err(CoreError::Validation(_))`.
  - `test_note_title_trims_whitespace`: `NewNote::try_new("  Hello  ")` returns `Ok` with `"Hello"`.
  - `test_window_bounds_clamped_to_minimum`: `WindowGeometry { width: 100.0, height: -5.0 }.clamped()` returns `width >= 640.0, height >= 480.0`.
  - `test_app_config_default_values`: `AppConfig::default()` has `ThemePreference::System` and `locale == "en"`.

- [ ] **Step 2: Run tests to verify failure**
  Run: `cargo test -p app-core`
  Expected: FAIL (module/types not implemented yet).

- [ ] **Step 3: Implement `error.rs`, `models.rs`, `settings.rs`, `lib.rs` (zero `gpui` dependency)**
  Implement `CoreError` with `thiserror::Error`, `NewNote::try_new`, `Note`, `ThemePreference`, `WindowGeometry::clamped`, and `AppConfig` with `serde::{Serialize, Deserialize}`.

- [ ] **Step 4: Run tests and clippy to verify pass**
  Run: `cargo test -p app-core && cargo clippy -p app-core --all-targets -- -D warnings`
  Expected: All 4+ tests PASS, 0 clippy warnings.

- [ ] **Step 5: Commit**
  `git add crates/core && git commit -m "feat(core): add domain models, settings, and typed errors"`

---

### Task 3: `infra` Crate — Config, SQLite Migrations, Tracing & Tokio Bridge

**Files:**
- Create: `/Users/hungvn6.sc/github/mine/rust-boilerplate/crates/infra/Cargo.toml`
- Create: `/Users/hungvn6.sc/github/mine/rust-boilerplate/crates/infra/src/lib.rs`
- Create: `/Users/hungvn6.sc/github/mine/rust-boilerplate/crates/infra/src/config.rs`
- Create: `/Users/hungvn6.sc/github/mine/rust-boilerplate/crates/infra/src/db.rs`
- Create: `/Users/hungvn6.sc/github/mine/rust-boilerplate/crates/infra/src/logging.rs`
- Create: `/Users/hungvn6.sc/github/mine/rust-boilerplate/crates/infra/src/runtime.rs`

**Interfaces:**
- Consumes: `app_core::{AppConfig, CoreError, NewNote, Note}`
- Produces:
  - `ConfigStore::new(path: PathBuf) -> Self`, `load(&self) -> Result<AppConfig, CoreError>`, `save(&self, cfg: &AppConfig) -> Result<(), CoreError>`, `default_config_path(app_name: &str) -> PathBuf`
  - `Database::open(path: &Path) -> Result<Self, CoreError>`, `Database::open_in_memory() -> Result<Self, CoreError>`, `create_note(&self, note: NewNote) -> Result<Note, CoreError>`, `list_notes(&self) -> Result<Vec<Note>, CoreError>`, `toggle_note(&self, id: i64) -> Result<Note, CoreError>`, `delete_note(&self, id: i64) -> Result<(), CoreError>`
  - `init_logging(log_dir: &Path) -> Result<tracing_appender::non_blocking::WorkerGuard, anyhow::Error>`
  - `AsyncRuntime::new() -> Result<Self, anyhow::Error>`, `spawn<F>(&self, fut: F)`

- [ ] **Step 1: Write failing tests in `config.rs`, `db.rs`, and `runtime.rs`**
  - `test_load_missing_config_returns_default`: loading a non-existent path returns `Ok(AppConfig::default())`.
  - `test_load_corrupted_config_returns_error`: invalid TOML returns `Err(CoreError::Config(_))`.
  - `test_save_and_load_config_roundtrip`: save then load in `tempfile::tempdir()` matches.
  - `test_migrations_are_idempotent`: opening/migrating twice keeps `PRAGMA user_version == 1` without error.
  - `test_db_crud_lifecycle`: create, list, toggle, delete note in-memory.
  - `test_runtime_handles_closed_channel_gracefully`: spawning a task that tries to send on a closed `async_channel` completes without panic.

- [ ] **Step 2: Run tests to verify failure**
  Run: `cargo test -p app-infra`
  Expected: FAIL.

- [ ] **Step 3: Implement `config.rs`, `db.rs`, `logging.rs`, `runtime.rs`, `lib.rs`**
  - Use `rusqlite` (`bundled`) with `PRAGMA foreign_keys = ON`, `PRAGMA journal_mode = WAL` (file DB), and `PRAGMA user_version` migration runner.
  - Use `tracing-subscriber` + `tracing-appender::rolling::daily` for non-blocking rotating logs.

- [ ] **Step 4: Run tests and clippy to verify pass**
  Run: `cargo test -p app-infra && cargo clippy -p app-infra --all-targets -- -D warnings`
  Expected: All 6+ tests PASS, 0 clippy warnings.

- [ ] **Step 5: Commit**
  `git add crates/infra && git commit -m "feat(infra): add config store, sqlite migrations, tracing, and tokio bridge"`

---

### Task 4: `ui` Crate — Assets, i18n, Theme System & Desktop Components

**Files:**
- Create: `/Users/hungvn6.sc/github/mine/rust-boilerplate/assets/locales/en.yml`
- Create: `/Users/hungvn6.sc/github/mine/rust-boilerplate/assets/icons/.gitkeep`
- Create: `/Users/hungvn6.sc/github/mine/rust-boilerplate/crates/ui/Cargo.toml`
- Create: `/Users/hungvn6.sc/github/mine/rust-boilerplate/crates/ui/src/lib.rs`
- Create: `/Users/hungvn6.sc/github/mine/rust-boilerplate/crates/ui/src/assets.rs`
- Create: `/Users/hungvn6.sc/github/mine/rust-boilerplate/crates/ui/src/theme.rs`
- Create: `/Users/hungvn6.sc/github/mine/rust-boilerplate/crates/ui/src/i18n.rs`
- Create: `/Users/hungvn6.sc/github/mine/rust-boilerplate/crates/ui/src/command_palette.rs`
- Create: `/Users/hungvn6.sc/github/mine/rust-boilerplate/crates/ui/src/workspace_view.rs`

**Interfaces:**
- Consumes: `app_core::{AppConfig, NewNote, Note, ThemePreference}`, `app_infra::{AsyncRuntime, ConfigStore, Database}`
- Produces:
  - `EmbeddedAssets` implementing `gpui::AssetSource` (combining `rust-embed` custom icons + `gpui_component_assets`)
  - `apply_theme(pref: ThemePreference, window: &mut Window, cx: &mut App)`
  - `init_i18n(locale: &str)`
  - `WorkspaceView` implementing `gpui::Render` (Sidebar, Notes workspace with async DB CRUD, Theme toggle, `Cmd/Ctrl+K` Command Palette, Toast notifications).

- [ ] **Step 1: Create `assets/locales/en.yml` and `crates/ui/Cargo.toml`**
  Include `gpui`, `gpui-component`, `gpui-component-assets` (or `gpui-kit-assets`), `rust-embed`, `rust-i18n`, `app-core`, `app-infra`.

- [ ] **Step 2: Implement `assets.rs`, `theme.rs`, `i18n.rs`**
  Keep each file under 150 lines, English-only strings, no `unwrap()`.

- [ ] **Step 3: Implement `command_palette.rs` and `workspace_view.rs`**
  Wire `WorkspaceView` with `gpui-component` (`Button`, `Input`, `Root`, `Theme`, notifications) and async `Database` operations via `AsyncRuntime` + `cx.spawn`.

- [ ] **Step 4: Verify compilation and lints**
  Run: `cargo check -p app-ui && cargo clippy -p app-ui --all-targets -- -D warnings`
  Expected: Compiles cleanly with 0 warnings.

- [ ] **Step 5: Commit**
  `git add assets crates/ui && git commit -m "feat(ui): add embedded assets, i18n, theme system, and workspace view"`

---

### Task 5: `app` Crate — GPUI Entrypoint, Panic Hook & Window Lifecycle

**Files:**
- Create: `/Users/hungvn6.sc/github/mine/rust-boilerplate/crates/app/Cargo.toml`
- Create: `/Users/hungvn6.sc/github/mine/rust-boilerplate/crates/app/src/main.rs`
- Create: `/Users/hungvn6.sc/github/mine/rust-boilerplate/crates/app/src/panic_hook.rs`

**Interfaces:**
- Consumes: `app_core::*`, `app_infra::*`, `app_ui::{EmbeddedAssets, WorkspaceView, apply_theme, init_i18n}`
- Produces: Executable binary `rust-boilerplate` that initializes panic hook, rotating logs, config, SQLite DB, Tokio runtime, GPUI `Application` with `EmbeddedAssets`, `gpui_component::init(cx)`, and opens the main `Root`-wrapped window with clamped saved geometry.

- [ ] **Step 1: Implement `crates/app/Cargo.toml`, `src/panic_hook.rs`, `src/main.rs`**
  Ensure `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` in `main.rs` for clean Windows GUI launch.

- [ ] **Step 2: Verify full workspace build, tests, and clippy**
  Run: `cargo test --workspace && cargo clippy --workspace --all-targets -- -D warnings && cargo check --workspace`
  Expected: All unit tests pass, 0 clippy warnings, full binary compiles cleanly.

- [ ] **Step 3: Commit**
  `git add crates/app && git commit -m "feat(app): add GPUI application entrypoint, panic hook, and window lifecycle"`

---

### Task 6: CI/CD Workflows, Documentation & GitHub Template Repository

**Files:**
- Create: `/Users/hungvn6.sc/github/mine/rust-boilerplate/.github/workflows/ci.yml`
- Create: `/Users/hungvn6.sc/github/mine/rust-boilerplate/.github/workflows/release.yml`
- Create: `/Users/hungvn6.sc/github/mine/rust-boilerplate/README.md`
- Create: `/Users/hungvn6.sc/github/mine/rust-boilerplate/AGENTS.md`

**Interfaces:**
- Produces: Cross-platform CI (`macos-latest`, `ubuntu-latest`, `windows-latest`), release build workflow using `--profile dist`, comprehensive `README.md`, and `github.com/vunamhung/rust-boilerplate` configured as a GitHub Template Repository.

- [ ] **Step 1: Create `.github/workflows/ci.yml` and `.github/workflows/release.yml`**
  Include Linux system dependencies for GPUI (`libxkbcommon-dev`, `libwayland-dev`, `libvulkan-dev`, `libfontconfig1-dev`, etc.), `rust-cache`, `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and `cargo-deny`.

- [ ] **Step 2: Write `README.md` and `AGENTS.md`**
  Document quickstart (`just dev`), architecture diagram, crate responsibilities, build profiles, and conventions.

- [ ] **Step 3: Run full final local verification**
  Run: `cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`
  Expected: 100% pass.

- [ ] **Step 4: Commit and publish to GitHub as Template Repository**
  ```bash
  git add .github README.md AGENTS.md
  git commit -m "docs(ci): add cross-platform CI/CD workflows, README, and agent guide"
  gh repo create vunamhung/rust-boilerplate --public --source=. --remote=origin --push --description "Production-ready Rust + GPUI desktop application boilerplate"
  gh repo edit vunamhung/rust-boilerplate --enable-template
  ```
