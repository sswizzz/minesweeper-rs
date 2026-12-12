**English** | [Tiếng Việt](README.vi.md)

# Minesweeper RS

<p align="center">
  <img src="assets/icon.png" alt="Minesweeper RS Logo" width="96" />
</p>

A classic 3D-bevel **Minesweeper** game written in **100% pure Rust** using [`egui`](https://github.com/emilk/egui) / `eframe` (OpenGL / OpenGL ES `glow` backend), unified in one codebase for **Android**, **Windows**, **macOS**, and **Linux**.

---

## Downloads (All Platforms in One Release)

Get pre-built binaries for all supported platforms on the [GitHub Releases](https://github.com/sswizzz/minesweeper-rs/releases/latest) page:

| Platform | Package | Target / Notes |
| :--- | :--- | :--- |
| **Android** | `minesweeper-rs-*-android-arm64.apk` | ARM64 (`arm64-v8a`), signed v1+v2+v3 APK |
| **Windows** | `minesweeper-rs-*-windows-x64.exe` | Portable 64-bit `.exe` (no installer required) |
| **macOS** | `minesweeper-rs-*-macos-universal.dmg` | Universal binary (Apple Silicon M1–M4 + Intel) |
| **Linux (Portable)** | `minesweeper-rs-*-linux-x64.tar.gz` | x86_64 archive (`./minesweeper-rs`, glibc 2.35+) |
| **Linux (Debian/Ubuntu)** | `minesweeper-rs-*-linux-amd64.deb` | `amd64` `.deb` package (`sudo apt install ./minesweeper-rs-*.deb`) |

> **macOS First Launch Note:** Because the `.app` is ad-hoc signed without a paid Apple Developer certificate, if Gatekeeper blocks opening it from Applications, run once in Terminal:
> ```bash
> xattr -cr "/Applications/Minesweeper RS.app"
> ```

---

## Features

- **Classic 3D-Bevel Dark, OLED & Light Themes**:
  - **Dark Mode**: High-contrast charcoal (`#384048`) 3D bevels with soft pastel pixel-art numbers.
  - **OLED Mode**: True black (`#000000`) background and revealed cells for AMOLED phones and OLED monitors.
  - **Light Mode**: Iconic Win95/WinXP silver (`#C0C0C0`) 3D raised/sunken bevels, bright red 7-segment LED counters, and chunky classic pixel-art numerals (`1–8`).
  - **Reactive Smiley Reset Button**: Happy, Surprised (pressing a cell or holding a `3 × 3` chord preview), Cool (Win), and Dead (`X` eyes on Loss).
- **Platform-Tailored Controls & Layouts**:
  - **Mobile (Android)**: Portrait-ergonomic `16 × 30` Hard grid, Dig/Flag buttons flanking the Smiley, safe first-click (`3 × 3`), `350 ms` long-press flag with circular progress ring, pinch-to-zoom (`1.0x–3.0x`) & pan, and a **Fit** button.
  - **Desktop (Windows / macOS / Linux)**: Classic `30 × 16` Hard grid + **Custom** grids (`9–40` × `9–24`), Left/Right instant click, **Middle Click or L+R Click** chording with live `3 × 3` depressed preview, cursor-anchored scroll zoom, keyboard shortcuts (`F2`/`R`/`Space`, `1`–`3`, `T`, `Esc`), auto-resizing window, and persistent **Best Times**.
- **6 Built-in Languages**:
  - **English**, **Tiếng Việt**, **日本語**, **한국어**, **简体中文**, and **Español**, powered by bundled `Be Vietnam Pro` plus OS font fallback.

---

## Controls

| Action | Desktop (Windows / macOS / Linux) | Android (Touch) |
| :--- | :--- | :--- |
| **Reveal / Chord** | Left click | Tap cell (`Dig` mode) or tap open number |
| **Flag / Unflag** | Right click (instant) | Tap in `Flag` mode or **hold `350 ms`** |
| **Classic 3×3 Chord** | **Middle click** or **Left + Right click** | Tap revealed numbered cell |
| **Zoom / Pan** | Mouse wheel / Drag | Pinch with 2 fingers / 1-finger drag |
| **New Game / Theme** | **Smiley**, `F2` / `R` / `Space` • `T` | **Smiley** button / Theme button |

---

## Building from Source

```bash
# Run unit tests
cargo test

# Run Desktop release build (Windows / macOS / Linux)
cargo run --release --bin minesweeper-rs
```

- **Linux prerequisites** (Debian/Ubuntu):
  ```bash
  sudo apt install pkg-config libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev \
    libxkbcommon-dev libfontconfig1-dev libwayland-dev libx11-dev libgl1-mesa-dev
  ```
- **Windows (`x86_64-pc-windows-gnu`) Tip**: If the workspace path contains non-ASCII characters, set an ASCII `CARGO_TARGET_DIR` first:
  ```powershell
  $env:CARGO_TARGET_DIR = "C:\temp\minesweeper-target"
  cargo build --release --bin minesweeper-rs
  ```
- **Android APK**: Build via `cargo apk build --lib --release` (`cargo-apk` 0.10.0 + Android SDK/NDK, `aarch64-linux-android`).

---

## Project Structure

```text
minesweeper-rs/
├── Cargo.toml                   # Unified Android + Desktop dependencies & metadata
├── build.rs                     # Embeds Windows .ico resource on #[cfg(windows)]
├── CODE_SIGNING_POLICY.md       # SignPath Foundation open-source code signing policy
├── LICENSE                      # GNU Affero General Public License v3.0 (AGPL-3.0)
├── README.md                    # English documentation
├── README.vi.md                 # Vietnamese documentation
├── .github/workflows/
│   ├── build-msix.yml           # Packages unsigned .msix for Microsoft Store submission
│   └── release.yml              # Unified CI/CD for Android, Windows, macOS & Linux
├── android/res/                 # Android launcher icons (mdpi..xxxhdpi)
├── assets/
│   ├── fonts/
│   │   └── BeVietnamPro-SemiBold.ttf
│   ├── icon.ico                 # Multi-resolution Windows icon (16-256 px)
│   └── icon.png                 # App icon (512x512)
├── docs/
│   └── WINDOWS_SIGNING_AND_STORE.md  # SignPath & Microsoft Store setup guide
├── windows/msix/                # Microsoft Store AppxManifest.xml & logo assets
└── src/
    ├── lib.rs                   # Shared library exports + android_main entry point
    ├── main.rs                  # Desktop GUI entry point (Windows / macOS / Linux)
    ├── storage.rs               # Cross-OS config & Best Times persistence
    ├── game/
    │   ├── difficulty.rs        # Adaptive Hard (16x30 Android / 30x16 Desktop) + Custom
    │   └── board.rs             # Pure-Rust Minesweeper engine, BFS flood-fill, tests
    └── ui/
        ├── mod.rs               # Selects mobile_app or desktop_app at compile time
        ├── i18n.rs              # 6-language localization table
        ├── theme.rs             # Dark, OLED & Light 3D-bevel palettes
        ├── icons.rs             # 3D bevels, 7-segment LED, smiley & chunky pixel digits
        ├── desktop_viewport.rs  # Desktop mouse chording, wheel zoom & drag-pan
        ├── desktop_app.rs       # Desktop UI, shortcuts, Custom grid & Best Times modal
        ├── mobile_viewport.rs   # Touch tap/hold/pinch-to-zoom gesture recognizer
        └── mobile_app.rs        # Mobile portrait UI & HUD
```

---

## Code Signing Policy

Free code signing provided by [SignPath.io](https://signpath.io), certificate by [SignPath Foundation](https://signpath.org).

See the full [Code signing policy](CODE_SIGNING_POLICY.md) and the [Windows signing & Microsoft Store setup guide](docs/WINDOWS_SIGNING_AND_STORE.md).

---

## License

This project is licensed under the **GNU Affero General Public License v3.0 (AGPL-3.0)** — see the [LICENSE](LICENSE) file for details.
