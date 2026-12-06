[English](README.md) | **Tiếng Việt**

# Minesweeper RS

<p align="center">
  <img src="assets/logo.png" alt="Minesweeper RS Logo" width="96" />
</p>

Game dò mìn **Minesweeper** phong cách cổ điển viền nổi 3D viết bằng **100% Rust thuần** sử dụng [`egui`](https://github.com/emilk/egui) / `eframe` (backend OpenGL / OpenGL ES `glow`), đóng gói trực tiếp ra file **Android `.apk`** bằng `cargo-apk` và chạy thử được ngay trên **PC** với cửa sổ giả lập điện thoại dọc (`412 × 892`).

---

## Tải về (Android APK)

File `.apk` đã ký sẵn cho điện thoại Android ARM64 (`arm64-v8a`) được phát hành tại trang [GitHub Releases](https://github.com/sswizzz/minesweeper-rs/releases/latest).

---

## Tính năng nổi bật

- **Giao diện Cổ điển viền nổi 3D (Light & Dark Mode)**:
  - **Light Mode**: Phong cách Win95/WinXP kinh điển nền xám bạc (`#C0C0C0`), viền nổi/lõm 3D sắc nét, đồng hồ LED 7 đoạn đỏ tươi và bảng màu số `1–8` quen thuộc.
  - **Dark Mode**: Tông xám than (`#384048`) viền nổi 3D độ tương phản cao cùng màu số dịu mắt khi chơi ban đêm.
  - **Nút Mặt Cười phản hồi trạng thái**: Tự đổi biểu cảm Vui (Happy), Ngạc nhiên (`:O` khi đang nhấn giữ ô), Đeo kính râm (Cool khi thắng), và Thua (`X_X` khi nổ mìn).
- **Cài đặt Đa ngôn ngữ trong game**:
  - Mở **Cài đặt (Settings)** (nút bánh răng) bất cứ lúc nào mà không làm mất ván đang chơi.
  - Hỗ trợ sẵn **6 ngôn ngữ**: **English**, **Tiếng Việt**, **日本語**, **한국어**, **简体中文**, và **Español**, tự động nạp font hệ thống qua `eframe/system_fonts`.
- **Điều khiển tối ưu cho Cảm ứng Điện thoại**:
  - **First-click an toàn**: Lần chạm đầu tiên luôn mở vùng `3 × 3` an toàn, không bao giờ trúng mìn.
  - **Thanh chuyển `Mở ô` / `Cắm cờ` dưới đáy màn hình**: Nút viền nổi 3D lớn vừa tầm ngón cái để chơi bằng một tay.
  - **Nhấn giữ cắm cờ (`350 ms`)**: Nhấn giữ vào ô chưa mở để cắm/gỡ cờ ngay cả khi đang ở chế độ mở ô, kèm vòng tròn tiến trình trực quan.
  - **Chording (Mở nhanh)**: Chạm vào ô số đã mở khi số cờ xung quanh bằng đúng số của ô đó để mở toàn bộ các ô lân cận.
  - **Kéo & Thu phóng mượt mà**: Kéo 1 ngón để di chuyển bảng lớn, chụm/tách 2 ngón (pinch-to-zoom `0.6x–2.5x`) bám đúng tâm tay, kèm nút căn giữa nhanh.
- **3 Mức độ khó chuẩn màn hình dọc**:
  - **Dễ (Easy)**: `9 × 9` — 10 mìn
  - **Trung bình (Medium)**: `16 × 16` — 40 mìn
  - **Khó (Hard)**: `16 × 30` — 99 mìn (xếp dọc tối ưu cho điện thoại)

---

## Hướng dẫn điều khiển

| Thao tác | Trên điện thoại (Cảm ứng) | Chạy thử trên PC (Chuột) |
| :--- | :--- | :--- |
| **Mở ô / Chording** | Chạm ô (ở chế độ `Mở ô`) | Click chuột trái |
| **Cắm / Gỡ cờ** | Chạm ở chế độ `Cắm cờ` hoặc **nhấn giữ `350 ms`** | Chuột phải, chế độ `Cắm cờ`, hoặc giữ chuột trái |
| **Di chuyển bàn cờ** | Kéo ngón tay (`> 12 dp`) | Giữ chuột trái và kéo |
| **Phóng to / Thu nhỏ** | Chụm / tách 2 ngón tay | Cuộn con lăn chuột |
| **Căn giữa màn hình** | Chạm nút căn giữa (`%`) | Bấm nút căn giữa (`%`) |
| **Ván mới** | Chạm nút **Mặt cười** | Click nút **Mặt cười** |

---

## Chạy thử nhanh trên PC & Kiểm thử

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

---

## Hướng dẫn Build file `.apk` cho Android

### Chuẩn bị môi trường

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

### Biên dịch & Cài đặt lên điện thoại

```bash
# Xuất file APK bản debug
cargo apk build --lib

# Xuất file APK bản release (cần cấu hình CARGO_APK_RELEASE_KEYSTORE và CARGO_APK_RELEASE_KEYSTORE_PASSWORD)
cargo apk build --lib --release

# Hoặc build và cài thẳng vào điện thoại đang bật USB Debugging
cargo apk run --lib --release
```

---

## Cấu trúc dự án

```text
minesweeper-rs/
├── Cargo.toml               # Cấu hình crate, thư viện & metadata cargo-apk cho Android
├── LICENSE                  # Giấy phép GNU Affero General Public License v3.0 (AGPL-3.0)
├── README.md                # Tài liệu tiếng Anh (trang chính)
├── README.vi.md             # Tài liệu tiếng Việt
├── android/
│   └── res/mipmap-*/        # Bộ icon ứng dụng Android (mdpi đến xxxhdpi)
├── assets/
│   └── logo.png             # Logo ứng dụng (512x512)
└── src/
    ├── lib.rs               # Điểm vào Android (android_main) & export module
    ├── main.rs              # Điểm vào chạy thử trên Desktop (412x892)
    ├── game/
    │   ├── difficulty.rs    # Cấu hình 3 độ khó Easy / Medium / Hard
    │   └── board.rs         # Lõi game thuần Rust, loang BFS & bộ unit test
    └── ui/
        ├── i18n.rs          # Bộ chuỗi đa ngôn ngữ (6 ngôn ngữ)
        ├── theme.rs         # Bảng màu Light / Dark viền nổi 3D cổ điển
        ├── icons.rs         # Viền nổi 3D, LED 7 đoạn, mặt cười & icon vector
        ├── viewport.rs      # Camera pan/pinch-zoom & xử lý cử chỉ cảm ứng
        └── app.rs           # Giao diện chính eframe::App, HUD, bàn cờ & hộp thoại Cài đặt
```

---

## Giấy phép

Dự án được phát hành theo giấy phép **GNU Affero General Public License v3.0 (AGPL-3.0)** — xem chi tiết tại file [LICENSE](LICENSE).
