# Minesweeper RS

A modern, minimalist **Minesweeper** mobile game written in **100% pure Rust** using [`egui`](https://github.com/emilk/egui) / `eframe` (OpenGL / OpenGL ES `glow` backend), packaged natively for **Android (`.apk`)** via `cargo-apk` and runnable directly on **Desktop** in a portrait phone preview (`412 × 892`).

[🇬🇧 English](#-english) · [🇻🇳 Tiếng Việt](#-tiếng-việt)

---

## 🇬🇧 English

### Features

- **Pure Rust Native App**: Built with `eframe` + `egui` 0.38 (`glow` backend) and `android-native-activity`, no Java/Kotlin or WebView required.
- **Modern Minimalist UI**:
  - **Dark / Light Mode** toggle with high-contrast Slate palettes and WCAG-friendly number colors (`1–8`).
  - Crisp **procedural vector icons** drawn with `egui::Painter` (mines, flags, sun/moon, shovel, reset, fit-to-screen).
  - Non-blocking win/loss overlay banner so you can inspect the final board.
- **Mobile-First Touch Controls**:
  - **Safe First-Click**: The first tap always opens a safe `3 × 3` area with zero mines.
  - **Thumb-Friendly `Dig` / `Flag` Toggle**: Large bottom bar buttons within easy thumb reach.
  - **Long-Press Flag (`350 ms`)**: Press and hold any hidden cell to flag/unflag it with a smooth circular progress ring, even in `Dig` mode.
  - **Chording**: Tap a revealed numbered tile when adjacent flags match its number to open surrounding cells quickly.
  - **Pan & Pinch-to-Zoom**: Drag with one finger to pan large boards and pinch with two fingers to zoom smoothly (`0.6x–2.5x`), plus a **Fit** button to recenter.
- **3 Portrait-Optimized Difficulties**:
  - **Easy**: `9 × 9` — 10 mines
  - **Medium**: `16 × 16` — 40 mines
  - **Hard**: `16 × 30` — 99 mines (tall portrait layout for phones)

### Controls

| Action | Android (Touch) | Desktop Preview (Mouse) |
| :--- | :--- | :--- |
| **Reveal / Chord** | Tap cell (`Dig` mode) | Left click |
| **Flag / Unflag** | Tap in `Flag` mode, or **hold `350 ms`** | Right click, `Flag` mode, or hold left button |
| **Pan Board** | Drag (`> 12 dp`) | Left-drag |
| **Zoom Board** | Pinch with 2 fingers | Mouse scroll wheel |
| **Reset View** | Tap **Fit** button | Click **Fit** button |

### Quick Start (Desktop Preview & Tests)

```bash
# Run unit tests
cargo test

# Run mobile portrait preview (412 x 892) on Windows / macOS / Linux
cargo run --release
```

> **Windows (`x86_64-pc-windows-gnu`) Tip:** If the repository sits inside a folder path with non-ASCII characters (such as `Tài liệu`), MinGW's `ld.exe` may fail to open output files. Set an ASCII `CARGO_TARGET_DIR` before running Cargo:
> ```powershell
> $env:CARGO_TARGET_DIR = "C:\temp\minesweeper-target"
> cargo run --release
> ```

### Build & Install Android APK

#### Prerequisites

1. Install **Android Studio** or **Android Command-Line Tools**, and install:
   - **Android SDK Platform** (API 35)
   - **Android SDK Build-Tools**
   - **Android NDK**
   - **Android Platform-Tools (`adb`)**
2. Set environment variables (`ANDROID_HOME` and `ANDROID_NDK_HOME` / `ANDROID_NDK_ROOT`).
3. Add the ARM64 Android target and install `cargo-apk`:

```bash
rustup target add aarch64-linux-android
cargo install cargo-apk
```

#### Build or Run on Device

```bash
# Build release APK -> target/release/apk/minesweeper-rs.apk
cargo apk build --release

# Or build and install directly to a USB-debugging Android phone
cargo apk run --release
```

### Project Structure

```text
minesweeper-rs/
├── Cargo.toml               # Crate config, dependencies & cargo-apk Android metadata
├── src/
│   ├── lib.rs               # Android entry point (android_main) & module exports
│   ├── main.rs              # Desktop phone-preview entry point (412x892)
│   ├── game/
│   │   ├── difficulty.rs    # Easy / Medium / Hard presets
│   │   └── board.rs         # Pure-Rust Minesweeper engine, BFS flood-fill, tests
│   └── ui/
│       ├── theme.rs         # Dark & Light minimalist color palettes
│       ├── icons.rs         # Procedural vector Painter icons & progress ring
│       ├── viewport.rs      # Camera pan/pinch-zoom & touch gesture state machine
│       └── app.rs           # eframe::App UI layout, HUD, board renderer & overlay
└── README.md
```

---

## 🇻🇳 Tiếng Việt

### Tính năng nổi bật

- **100% Rust Native**: Viết hoàn toàn bằng Rust sử dụng `eframe` + `egui` 0.38 (backend OpenGL / OpenGL ES `glow`) và `android-native-activity`, không cần Java/Kotlin hay WebView.
- **Giao diện Hiện đại Tối giản**:
  - Hỗ trợ chuyển đổi **Dark Mode / Light Mode** với bảng màu độ tương phản cao, các số `1–8` dễ phân biệt.
  - Toàn bộ **icon vector tự vẽ** bằng `egui::Painter` (mìn, cờ, mặt trời/trăng, nút mở ô, làm mới, căn giữa) sắc nét ở mọi độ phân giải màn hình.
  - Banner kết quả Thắng/Thua gọn nhẹ không che mất bàn cờ để bạn xem lại vị trí mìn.
- **Điều khiển tối ưu cho Cảm ứng Điện thoại**:
  - **First-click an toàn**: Lần chạm đầu tiên luôn mở vùng `3 × 3` an toàn, không bao giờ trúng mìn.
  - **Thanh chuyển `Dig` / `Flag` dưới đáy màn hình**: Nút lớn vừa tầm ngón cái để chơi bằng một tay.
  - **Nhấn giữ cắm cờ (`350 ms`)**: Nhấn giữ vào ô chưa mở để cắm/gỡ cờ ngay cả khi đang ở chế độ `Dig`, kèm vòng tròn tiến trình trực quan.
  - **Chording (Mở nhanh)**: Chạm vào ô số đã mở khi số cờ xung quanh bằng đúng số của ô đó để mở toàn bộ các ô lân cận.
  - **Kéo & Thu phóng mượt mà**: Kéo 1 ngón để di chuyển bảng lớn, chụm/tách 2 ngón (pinch-to-zoom `0.6x–2.5x`) bám đúng tâm tay, kèm nút **Fit** căn giữa nhanh.
- **3 Mức độ khó chuẩn màn hình dọc**:
  - **Easy**: `9 × 9` — 10 mìn
  - **Medium**: `16 × 16` — 40 mìn
  - **Hard**: `16 × 30` — 99 mìn (xếp dọc tối ưu cho điện thoại)

### Hướng dẫn điều khiển

| Thao tác | Trên điện thoại (Cảm ứng) | Chạy thử trên PC (Chuột) |
| :--- | :--- | :--- |
| **Mở ô / Chording** | Chạm ô (ở chế độ `Dig`) | Click chuột trái |
| **Cắm / Gỡ cờ** | Chạm ở chế độ `Flag` hoặc **nhấn giữ `350 ms`** | Chuột phải, chế độ `Flag`, hoặc giữ chuột trái |
| **Di chuyển bàn cờ** | Kéo ngón tay (`> 12 dp`) | Giữ chuột trái và kéo |
| **Phóng to / Thu nhỏ** | Chụm / tách 2 ngón tay | Cuộn con lăn chuột |
| **Căn giữa màn hình** | Chạm nút **Fit** | Bấm nút **Fit** |

### Chạy thử nhanh trên PC & Kiểm thử

```bash
# Chạy bộ unit test
cargo test

# Mở cửa sổ giả lập màn hình điện thoại (412 x 892) trên Windows / macOS / Linux
cargo run --release
```

> **Mẹo trên Windows (`x86_64-pc-windows-gnu`):** Nếu bạn để thư mục dự án trong đường dẫn có dấu tiếng Việt (ví dụ `OneDrive\Tài liệu`), `ld.exe` của MinGW có thể báo lỗi không mở được file. Hãy đặt biến `CARGO_TARGET_DIR` sang đường dẫn không dấu trước khi chạy:
> ```powershell
> $env:CARGO_TARGET_DIR = "C:\temp\minesweeper-target"
> cargo run --release
> ```

### Hướng dẫn Build file `.apk` cho Android

#### Chuẩn bị môi trường

1. Cài **Android Studio** hoặc **Android Command-Line Tools**, sau đó cài:
   - **Android SDK Platform** (API 35)
   - **Android SDK Build-Tools**
   - **Android NDK**
   - **Android Platform-Tools (`adb`)**
2. Thiết lập biến môi trường `ANDROID_HOME` và `ANDROID_NDK_HOME` (hoặc `ANDROID_NDK_ROOT`).
3. Cài target ARM64 cho Rust và công cụ `cargo-apk`:

```bash
rustup target add aarch64-linux-android
cargo install cargo-apk
```

#### Biên dịch & Cài đặt lên điện thoại

```bash
# Xuất file APK tại target/release/apk/minesweeper-rs.apk
cargo apk build --release

# Hoặc build và cài thẳng vào điện thoại đang bật USB Debugging
cargo apk run --release
```

### Cấu trúc dự án

```text
minesweeper-rs/
├── Cargo.toml               # Cấu hình crate, thư viện & metadata cargo-apk cho Android
├── src/
│   ├── lib.rs               # Điểm vào Android (android_main) & export module
│   ├── main.rs              # Điểm vào chạy thử trên Desktop (412x892)
│   ├── game/
│   │   ├── difficulty.rs    # Cấu hình 3 độ khó Easy / Medium / Hard
│   │   └── board.rs         # Lõi game thuần Rust, loang BFS & bộ unit test
│   └── ui/
│       ├── theme.rs         # Bảng màu Dark / Light Mode hiện đại
│       ├── icons.rs         # Icon vector tự vẽ & vòng tiến trình nhấn giữ
│       ├── viewport.rs      # Camera pan/pinch-zoom & xử lý cử chỉ cảm ứng
│       └── app.rs           # Giao diện chính eframe::App, HUD & canvas bàn cờ
└── README.md
```
