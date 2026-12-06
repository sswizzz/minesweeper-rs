**English** | [Tiếng Việt](README.vi.md)

# Minesweeper RS

<p align="center">
  <img src="assets/icon.png" alt="Minesweeper RS Logo" width="96" />
</p>

A classic 3D-bevel **Minesweeper** mobile game written in **100% pure Rust** using [`egui`](https://github.com/emilk/egui) / `eframe` (OpenGL / OpenGL ES `glow` backend), packaged natively for **Android (`.apk`)** via `cargo-apk` and runnable directly on **Desktop** in a portrait phone preview (`412 × 892`).

---

## Download (Android APK)

Pre-built signed `.apk` releases for ARM64 (`arm64-v8a`) Android devices are published on the [GitHub Releases](https://github.com/sswizzz/minesweeper-rs/releases/latest) page.

---

## Features

- **Classic 3D-Bevel Light, Dark & OLED Themes**:
  - **Light Mode**: Iconic Win95/WinXP silver (`#C0C0C0`) 3D raised/sunken bevels, bright red 7-segment LED counters, and chunky classic pixel-art numerals (`1–8`).
  - **Dark Mode**: High-contrast charcoal (`#384048`) 3D bevels with soft pastel pixel-art numbers tailored for night play.
  - **OLED Mode**: True black (`#000000`) background and revealed cells designed for AMOLED phone screens to save battery and maximize contrast.
  - **Reactive Smiley & Compact HUD**: Mine (Dig) and Red Flag mode buttons flank the reactive Smiley reset button right in the top status bar — leaving maximum edge-to-edge screen space for the board.
- **Multi-Language Settings**:
  - Open **Settings** (gear icon) anytime without resetting your current board.
  - Supports **6 languages** out of the box: **English**, **Vietnamese**, **Japanese**, **Korean**, **Simplified Chinese**, and **Spanish**, powered by the bundled `Be Vietnam Pro` font for crisp Vietnamese diacritics plus OS font fallback via `eframe/system_fonts`.
- **Mobile-First Touch Controls**:
  - **Auto-Fit Edge-to-Edge**: Boards fit cleanly inside the viewport at default `1.0x` zoom without wasted borders.
  - **Safe First-Click**: The first tap always opens a safe `3 × 3` area with zero mines.
  - **Long-Press Flag (`350 ms`)**: Press and hold any hidden cell to flag/unflag it with a circular progress ring, even while in `Dig` mode.
  - **Chording**: Tap a revealed numbered tile when adjacent flags match its number to open surrounding cells quickly.
  - **Pinch-to-Zoom & Pan**: Pinch with two fingers to zoom up to `3.0x` and drag with one finger to pan; tap the **Fit** button in the top bar when zoomed in to recenter.
- **3 Portrait-Optimized Difficulties**:
  - **Easy**: `9 × 9` — 10 mines
  - **Medium**: `16 × 16` — 40 mines
  - **Hard**: `16 × 30` — 99 mines (tall portrait layout for phones)

---

## Controls

| Action | Android (Touch) | Desktop Preview (Mouse) |
| :--- | :--- | :--- |
| **Reveal / Chord** | Tap cell (`Dig` mode) | Left click |
| **Flag / Unflag** | Tap in `Flag` mode, or **hold `350 ms`** | Right click, `Flag` mode, or hold left button |
| **Pan Board** | Drag (`> 12 dp`) | Left-drag |
| **Zoom Board** | Pinch with 2 fingers | Mouse scroll wheel |
| **Reset View** | Tap **Fit** button | Click **Fit** button |
| **New Game** | Tap the **Smiley** button | Click the **Smiley** button |

---

## Quick Start (Desktop Preview & Tests)

```bash
# Run unit tests
cargo test

# Run mobile portrait preview (412 x 892) on Windows / macOS / Linux
cargo run --release
```

> **Windows (`x86_64-pc-windows-gnu`) Tip:** If the repository sits inside a folder path containing non-ASCII characters, MinGW's `ld.exe` may fail to open output files. Set an ASCII `CARGO_TARGET_DIR` before running Cargo:
> ```powershell
> $env:CARGO_TARGET_DIR = "C:\temp\minesweeper-target"
> cargo run --release
> ```

---

## Build & Install Android APK

### Prerequisites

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

### Build or Run on Device

```bash
# Build debug APK
cargo apk build --lib

# Build release APK (requires CARGO_APK_RELEASE_KEYSTORE and CARGO_APK_RELEASE_KEYSTORE_PASSWORD)
cargo apk build --lib --release

# Or build and install directly to a USB-debugging Android phone
cargo apk run --lib --release
```

---

## Project Structure

```text
minesweeper-rs/
├── Cargo.toml               # Crate config, dependencies & cargo-apk Android metadata
├── LICENSE                  # GNU Affero General Public License v3.0 (AGPL-3.0)
├── README.md                # English documentation (primary)
├── README.vi.md             # Vietnamese documentation
├── android/
│   └── res/mipmap-*/        # Android launcher icons (mdpi to xxxhdpi)
├── assets/
│   ├── fonts/
│   │   └── BeVietnamPro-SemiBold.ttf
│   └── icon.png             # App logo (512x512)
└── src/
    ├── lib.rs               # Android entry point (android_main) & module exports
    ├── main.rs              # Desktop phone-preview entry point (412x892)
    ├── game/
    │   ├── difficulty.rs    # Easy / Medium / Hard presets
    │   └── board.rs         # Pure-Rust Minesweeper engine, BFS flood-fill, tests
    └── ui/
        ├── i18n.rs          # Multi-language localization strings (6 languages)
        ├── theme.rs         # Classic 3D-bevel Light & Dark palettes
        ├── icons.rs         # 3D bevels, 7-segment LED, smiley & vector icons
        ├── viewport.rs      # Camera pan/pinch-zoom & touch gesture state machine
        └── app.rs           # eframe::App UI layout, HUD, board & Settings modal
```

---

## License

This project is licensed under the **GNU Affero General Public License v3.0 (AGPL-3.0)** — see the [LICENSE](LICENSE) file for details.
