[English](README.md) | **Tiếng Việt**

# Minesweeper RS

<p align="center">
  <img src="assets/icon.png" alt="Minesweeper RS Logo" width="96" />
</p>

Game dò mìn **Minesweeper** cổ điển viền nổi 3D viết bằng **100% Rust thuần** sử dụng [`egui`](https://github.com/emilk/egui) / `eframe` (backend OpenGL / OpenGL ES `glow`), hợp nhất trên một mã nguồn duy nhất cho cả **Android**, **Windows**, **macOS** và **Linux**.

---

## Tải về (Đủ các nền tảng trong cùng 1 Release)

Tải file cài đặt sẵn cho hệ điều hành của bạn tại trang [GitHub Releases](https://github.com/sswizzz/minesweeper-rs/releases/latest):

| Nền tảng | File tải về | Ghi chú |
| :--- | :--- | :--- |
| **Android** | `minesweeper-rs-*-android-arm64.apk` | ARM64 (`arm64-v8a`), đã ký v1+v2+v3 APK |
| **Windows** | `minesweeper-rs-*-windows-x64.exe` | Portable 64-bit `.exe` (chạy thẳng không cần cài) |
| **macOS** | `minesweeper-rs-*-macos-universal.dmg` | Bản Universal (chạy native cả Apple Silicon M1–M4 & Intel) |
| **Linux (Portable)** | `minesweeper-rs-*-linux-x64.tar.gz` | Giải nén chạy ngay `./minesweeper-rs` (glibc 2.35+) |
| **Linux (Debian/Ubuntu)** | `minesweeper-rs-*-linux-amd64.deb` | Gói `.deb` (`sudo apt install ./minesweeper-rs-*.deb`) |

> **Lưu ý khi mở lần đầu trên macOS:** Do ứng dụng ký ad-hoc (không dùng chứng chỉ trả phí của Apple), nếu macOS báo chặn bảo mật khi mở từ Applications, hãy mở Terminal chạy 1 lần lệnh sau:
> ```bash
> xattr -cr "/Applications/Minesweeper RS.app"
> ```

---

## Tính năng nổi bật

- **3 Giao diện Cổ điển viền nổi 3D (Dark / OLED / Light)**:
  - **Dark Mode**: Tông xám than (`#384048`) viền nổi 3D độ tương phản cao, chữ số pixel dịu mắt.
  - **OLED Mode**: Nền đen tuyền tuyệt đối (`#000000`) cho màn hình AMOLED điện thoại và màn hình OLED PC.
  - **Light Mode**: Phong cách Win95/WinXP kinh điển nền xám bạc (`#C0C0C0`), đồng hồ LED 7 đoạn đỏ tươi và chữ số pixel đậm cổ điển (`1–8`).
  - **Nút Mặt cười phản hồi trạng thái**: Vui, Ngạc nhiên (`:O` khi nhấn ô hoặc giữ chording `3 × 3`), Đeo kính râm (Thắng), và Thua (`X_X`).
- **Tối ưu riêng cho Mobile & PC**:
  - **Android (Mobile)**: Độ khó Hard dọc `16 × 30` vừa màn hình điện thoại, nút Mở ô/Cắm cờ kẹp cạnh mặt cười, bấm giữ `350 ms` cắm cờ kèm vòng tròn tiến trình, chụm 2 ngón phóng to (`1.0x–3.0x`), nút **Fit** căn giữa.
  - **Desktop (Windows / macOS / Linux)**: Độ khó Hard ngang `30 × 16` + **Custom** (`9–40` × `9–24`), chuột giữa hoặc **Trái + Phải** chording `3 × 3`, cuộn chuột phóng to, phím tắt (`F2`/`R`/`Space`, `1`–`3`, `T`, `Esc`), cửa sổ tự co giãn và tự động lưu **Kỷ lục thời gian**.
- **6 ngôn ngữ tích hợp sẵn**:
  - **English**, **Tiếng Việt**, **日本語**, **한국어**, **简体中文**, và **Español** với font `Be Vietnam Pro` tích hợp sẵn.

---

## Cách điều khiển

| Thao tác | Desktop (Windows / macOS / Linux) | Android (Cảm ứng) |
| :--- | :--- | :--- |
| **Mở ô / Chording** | Chuột trái | Chạm ô (chế độ `Mở ô`) hoặc chạm ô số |
| **Cắm / Gỡ cờ** | Chuột phải (tức thì) | Chạm ở chế độ `Cắm cờ` hoặc **giữ `350 ms`** |
| **Chording 3×3** | **Chuột giữa** hoặc **Trái + Phải** | Chạm vào ô số đã mở |
| **Thu phóng / Di chuyển** | Con lăn chuột / Kéo bàn cờ | Chụm 2 ngón / Kéo 1 ngón |
| **Ván mới / Đổi theme** | **Mặt cười**, `F2` / `R` / `Space` • `T` | Nút **Mặt cười** / Nút đổi giao diện |

---

## Tự build từ mã nguồn

```bash
# Chạy bộ unit test
cargo test

# Chạy bản Release trên Desktop (Windows / macOS / Linux)
cargo run --release --bin minesweeper-rs
```

- **Thư viện cần có trên Linux** (Debian/Ubuntu):
  ```bash
  sudo apt install pkg-config libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev \
    libxkbcommon-dev libfontconfig1-dev libwayland-dev libx11-dev libgl1-mesa-dev
  ```
- **Mẹo trên Windows (`x86_64-pc-windows-gnu`)**: Nếu đường dẫn thư mục có dấu tiếng Việt, hãy đặt biến `CARGO_TARGET_DIR` sang đường dẫn không dấu trước khi build:
  ```powershell
  $env:CARGO_TARGET_DIR = "C:\temp\minesweeper-target"
  cargo build --release --bin minesweeper-rs
  ```
- **Android APK**: Build bằng `cargo apk build --lib --release` (`cargo-apk` 0.10.0 + Android SDK/NDK, `aarch64-linux-android`).

---

## Cấu trúc dự án

```text
minesweeper-rs/
├── Cargo.toml                   # Cấu hình & dependencies chung cho Android + Desktop
├── build.rs                     # Nhúng icon .ico trên Windows (#[cfg(windows)])
├── CODE_SIGNING_POLICY.md       # Chính sách ký chữ ký số nguồn mở SignPath Foundation
├── LICENSE                      # Giấy phép GNU Affero General Public License v3.0 (AGPL-3.0)
├── README.md                    # Tài liệu tiếng Anh (trang chính)
├── README.vi.md                 # Tài liệu tiếng Việt
├── .github/workflows/
│   ├── build-msix.yml           # Đóng gói file .msix cho Microsoft Store
│   └── release.yml              # CI/CD gộp build Android, Windows, macOS & Linux
├── android/res/                 # Icon Android launcher (mdpi..xxxhdpi)
├── assets/
│   ├── fonts/
│   │   └── BeVietnamPro-SemiBold.ttf
│   ├── icon.ico                 # Bộ icon Windows đa kích thước (16-256 px)
│   └── icon.png                 # Logo ứng dụng (512x512)
├── docs/
│   └── WINDOWS_SIGNING_AND_STORE.md  # Hướng dẫn ký số SignPath & nộp Microsoft Store
├── windows/msix/                # AppxManifest.xml & bộ logo cho Microsoft Store
└── src/
    ├── lib.rs                   # Export module dùng chung + điểm vào android_main
    ├── main.rs                  # Điểm vào Desktop GUI (Windows / macOS / Linux)
    ├── storage.rs               # Lưu cấu hình & kỷ lục chuẩn Windows / macOS / Linux
    ├── game/
    │   ├── difficulty.rs        # Hard tự thích ứng (16x30 Android / 30x16 Desktop) + Custom
    │   └── board.rs             # Lõi game thuần Rust, loang BFS & unit test
    └── ui/
        ├── mod.rs               # Chọn mobile_app hoặc desktop_app khi biên dịch
        ├── i18n.rs              # Bộ chuỗi 6 ngôn ngữ
        ├── theme.rs             # Bảng màu Dark / OLED / Light viền nổi 3D
        ├── icons.rs             # Viền nổi 3D, LED 7 đoạn, mặt cười & chữ số pixel
        ├── desktop_viewport.rs  # Xử lý chuột PC, chording, cuộn zoom & kéo bàn cờ
        ├── desktop_app.rs       # Giao diện Desktop, phím tắt, Custom & Best Times
        ├── mobile_viewport.rs   # Nhận diện chạm/giữ/chụm 2 ngón trên Mobile
        └── mobile_app.rs        # Giao diện & HUD dọc cho Android
```

---

## Chính sách Ký chữ ký số (Code Signing Policy)

Ký chữ ký số miễn phí được tài trợ bởi [SignPath.io](https://signpath.io), chứng chỉ bởi [SignPath Foundation](https://signpath.org).

Xem chi tiết [Code signing policy](CODE_SIGNING_POLICY.md) và [Hướng dẫn ký số SignPath & nộp Microsoft Store](docs/WINDOWS_SIGNING_AND_STORE.md).

---

## Giấy phép

Dự án được phát hành theo giấy phép **GNU Affero General Public License v3.0 (AGPL-3.0)** — xem chi tiết tại file [LICENSE](LICENSE).
