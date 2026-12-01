# Design Spec: `vunamhung/rust-boilerplate` (Rust + GPUI)

## 1. Intent & Why
Xây dựng một **GitHub Template Repository** chuẩn mực cho các ứng dụng Desktop viết bằng **Rust + GPUI**, chắt lọc các thực hành tốt nhất từ `zed-industries/zed`, `longbridge/gpui-component`, và `astral-sh/uv`.

Mục tiêu cốt lõi là khi Boss bắt đầu bất kỳ dự án desktop nào mới, chỉ cần bấm **Use this template** là có ngay một bộ khung:
- **Nhanh nhất:** Compile incremental nhanh (nhờ tách crate + dev profile tối ưu), runtime 120 FPS GPU-accelerated.
- **Nhẹ nhất:** Binary release tối ưu (`LTO`, `strip`), tách feature `gpui` gọn gàng, không kéo rác webview/Electron.
- **Đẹp nhất:** Sẵn hệ thống Theme (Dark/Light/System), `gpui-component` (phong cách `shadcn/ui`), Command Palette, Toast, Settings, Layout chuẩn desktop.
- **Chuẩn Production (Batteries-Included):** Có sẵn SQLite migrations, Config persistence, Async Tokio bridge, i18n, Tracing + Crash/Panic handler, và GitHub Actions CI/CD đa nền tảng.

---

## 2. Goals, Non-Goals & Anti-Goals

### Goals
- Chạy được ngay (`cargo run`) thành một ứng dụng Desktop mẫu hoàn chỉnh (Sidebar + Main Workspace + Command Palette `Cmd/Ctrl+K` + Settings + Theme Switcher + Demo SQLite CRUD qua Async worker).
- Kiến trúc **Clean Multi-Crate Workspace** tách biệt hoàn toàn Business Logic (`core`) khỏi UI (`ui`/`app`) để unit test không cần khởi tạo GPU/Window.
- Thiết lập **Strict Lints & Tooling** (`clippy::pedantic`, `unwrap_used = "deny"`, `cargo-deny`, `justfile`, `rust-toolchain.toml`).
- Tự động hóa kiểm tra & đóng gói qua GitHub Actions (macOS, Linux, Windows).

### Non-Goals
- Không hỗ trợ Mobile (iOS/Android) hoặc Web/WASM trong template này (trọng tâm 100% Desktop).
- Không tự viết lại UI primitives từ đầu nếu `gpui-component` đã cung cấp tốt.
- Không nhồi nhét backend server/API web (Axum/Actix) vào boilerplate mặc định; chỉ giữ async worker client/local-first.

### Anti-Goals
- **Không để lệch phiên bản `gpui`:** Tuyệt đối đồng bộ một nguồn `gpui` duy nhất trong `[workspace.dependencies]` để tránh lỗi xung đột type giữa `gpui` và `gpui-component`.
- **Không file phình to khó bảo trì:** Giữ mỗi file Rust gọn, tách module rõ ràng, dễ đọc cho cả người và AI agent.
- **Không chậm chạp ở chế độ dev:** Tránh để `gpui`/`taffy` chạy ở `opt-level = 0` gây giật lag khi test UI.

---

## 3. Constraints
- **Language & Edition:** Rust `edition = "2024"`, pin toolchain qua `rust-toolchain.toml`.
- **UI Language:** 100% tiếng Anh trong toàn bộ UI strings, comments, docs của repo `rust-boilerplate`.
- **Code Structure:** Mỗi file mã nguồn giữ gọn gàng (ưu tiên <= 250 dòng), tuân thủ DRY & SOLID.
- **Cross-Platform:** Build & chạy tốt trên **macOS (Metal)**, **Linux (Vulkan/Wayland/X11)**, và **Windows (DirectX)**.

---

## 4. Approaches Considered

1. **Hướng A — Minimal Core:** Chỉ 1–2 crate với `gpui` thuần, lints và release profile.
   - *Trade-off:* Nhẹ nhất nhưng mỗi dự án mới đều phải tự dựng lại theme, component, persistence, async bridge, CI.
2. **Hướng B — Production App Kit:** Workspace 3–4 crate, có `gpui-component`, theme, config, async bridge, CI/CD; bỏ qua SQLite/i18n/crash handler.
   - *Trade-off:* Cân bằng, gọn nhẹ, nhưng vẫn thiếu hạ tầng dữ liệu & đa ngôn ngữ cho app hoàn chỉnh.
3. **Hướng C — Full Batteries-Included *(Đã chọn)*:** Workspace đầy đủ chuẩn công nghiệp gồm toàn bộ Hướng B cộng thêm SQLite + migrations, i18n, structured logging ra file xoay vòng, panic/crash hook, và CI/CD đa nền tảng.
   - *Lý do chọn:* Boss muốn công thức "xịn nhất" để build mọi app desktop đỉnh cao mà không phải tốn thời gian setup hạ tầng lặp đi lặp lại.

---

## 5. Architecture & Technical Design

### 5.1. Cargo Workspace Layout
Tách thành 4 crate với luồng phụ thuộc một chiều: `app` $\rightarrow$ `ui` & `infra` $\rightarrow$ `core`.

```text
rust-boilerplate/
├── .cargo/
│   └── config.toml          # Linker optimization (lld/mold/zld) & rustflags
├── .github/
│   └── workflows/
│       ├── ci.yml           # fmt, clippy, test, cargo-deny (macOS, Linux, Windows)
│       └── release.yml      # Build optimized dist binaries & artifacts
├── assets/
│   ├── icons/               # Custom SVG icons (embedded via rust-embed)
│   └── locales/             # i18n translation files (en.yml, ...)
├── crates/
│   ├── core/                # Pure domain models, traits, state & errors (NO gpui)
│   ├── infra/               # SQLite + migrations, Config (TOML/JSON), Tracing, Tokio bridge
│   ├── ui/                  # Theme tokens, Design system, reusable components, Views
│   └── app/                 # Binary entrypoint, GPUI App/Window lifecycle, Menus, Panic hook
├── Cargo.toml               # Workspace dependencies, lints, dev/release/dist profiles
├── deny.toml                # License & security audit rules (cargo-deny)
├── justfile                 # Dev shortcuts (dev, check, test, lint, dist)
├── rust-toolchain.toml      # Pinned stable Rust + clippy + rustfmt
└── README.md                # Quickstart & architecture guide
```

### 5.2. Công thức Tech Stack & Dependencies

| Thành phần | Lựa chọn | Vai trò & Lý do |
| :--- | :--- | :--- |
| **UI Engine** | `gpui` + `gpui-component` | Render GPU trực tiếp; có sẵn 60+ component hiện đại (`shadcn/ui` style), virtual list, dock, command palette. |
| **Async Bridge** | `tokio` + `async-channel` | Chạy tác vụ nặng (I/O, DB, HTTP) trên Tokio runtime nền, đẩy kết quả về GPUI UI thread qua `cx.spawn` + channel không block FPS. |
| **Database** | `rusqlite` (`bundled`) | Nhúng sẵn SQLite không phụ thuộc thư viện OS, kèm migration runner nhẹ theo `PRAGMA user_version`. |
| **Config & Paths** | `serde` + `toml` + `dirs` | Lưu settings chuẩn đường dẫn OS (`Application Support`, `~/.config`, `%APPDATA%`). |
| **Error Handling** | `thiserror` (`core`/`infra`) + `anyhow` (`app`) | Typed error sạch ở tầng thư viện, context error linh hoạt ở tầng app. |
| **Observability** | `tracing` + `tracing-subscriber` + `tracing-appender` | Log có cấu trúc ra console (dev) và rotating file log (prod). |
| **i18n** | `rust-i18n` | Macro compile-time cực nhẹ, zero runtime overhead, dễ mở rộng ngôn ngữ. |
| **Assets** | `rust-embed` + `gpui-component-assets` | Nhúng icon/font/locale thẳng vào binary release duy nhất. |

### 5.3. Tối ưu Build & Runtime ("Nhanh nhất & Nhẹ nhất")
Áp dụng kinh nghiệm thực chiến từ GPUI & `uv`:
- **Dev mượt 120 FPS nhưng compile nhanh:**
  - `[profile.dev.package."*"] opt-level = 2` (tối ưu `gpui`, `taffy`, `resvg`, `rusqlite` ngay khi dev).
  - Các crate nội bộ (`core`, `infra`, `ui`, `app`) giữ `opt-level = 0` để incremental rebuild chỉ mất vài giây.
- **Release & Dist tối ưu kích thước:**
  - `[profile.release]`: `lto = "thin"`, `strip = "symbols"`.
  - `[profile.dist]`: kế thừa `release`, `lto = "fat"`, `codegen-units = 1` cho CI release.
- **Strict Lints (`[workspace.lints]`):**
  - Rust: `unsafe_code = "deny"`, `rust_2018_idioms = "warn"`.
  - Clippy: `pedantic = "warn"`, `unwrap_used = "deny"`, `dbg_macro = "deny"`, `print_stdout = "warn"`.

### 5.4. Trải nghiệm ứng dụng mẫu (Out-of-the-Box App)
Khi chạy `just dev` (hoặc `cargo run`), app mẫu sẽ thể hiện đủ các pattern chuẩn:
1. **Window & Chrome chuẩn Desktop:** Custom titlebar, System/Dark/Light theme toggle, lưu kích thước & vị trí cửa sổ.
2. **Command Palette (`Cmd+K` / `Ctrl+K`):** Tìm kiếm nhanh action (đổi theme, mở settings, tạo record mới).
3. **Navigation & Workspace:** Sidebar gọn gàng + vùng nội dung chính (Home / Notes or Tasks demo dùng SQLite qua Async Bridge / Settings).
4. **Error & Toast System:** Thông báo lỗi/thành công mượt mà trên UI thay vì nuốt lỗi.
5. **Panic Hook:** Bắt panic trước khi thoát app, ghi log chi tiết vào file log.

---

## 6. Builder Decisions & Open Notes
- **Đồng bộ phiên bản `gpui` & `gpui-component`:** Khi triển khai sẽ kiểm tra phiên bản tương thích mới nhất giữa `gpui` và `gpui-component` (crates.io hoặc git rev) để đảm bảo `cargo check` pass 100% trên cả 3 OS.
- **GitHub Repo Setup:** Khởi tạo local git repo, tạo repo `vunamhung/rust-boilerplate` trên GitHub (via `gh repo create`), cấu hình nó thành **Template Repository** để Boss tái sử dụng chỉ bằng 1 click.

---

**Boss xem qua bản thiết kế trên nhé.** Nếu Boss đồng ý (hoặc muốn thêm/bớt phần nào như bỏ i18n, đổi loại DB, hoặc chỉnh cấu trúc crate), báo mình để mình chuyển sang bước lập kế hoạch chi tiết và bắt tay dựng repo `vunamhung/rust-boilerplate` luôn!
