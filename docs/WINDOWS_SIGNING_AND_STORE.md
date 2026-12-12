# Hướng dẫn Kích hoạt Ký số (SignPath) & Đưa lên Microsoft Store

Toàn bộ cấu trúc mã nguồn, chính sách (`CODE_SIGNING_POLICY.md`), bộ ảnh/manifest MSIX (`windows/msix/`) và GitHub Actions (`release.yml`, `build-msix.yml`) đã được cài đặt sẵn. Bạn chỉ cần **tự đăng nhập 2 cổng bên dưới** (vì cần xác minh tài khoản cá nhân/2FA) rồi điền mã cấu hình vào GitHub là hệ thống chạy tự động hoàn toàn.

---

## Cách 1: Ký chữ ký số MIỄN PHÍ cho file `.exe` qua SignPath Foundation

### Phần đã làm sẵn trong repo
- [CODE_SIGNING_POLICY.md](../CODE_SIGNING_POLICY.md): Chính sách minh bạch nguồn build, vai trò thành viên và cam kết quyền riêng tư theo đúng mẫu SignPath Foundation.
- [README.md](../README.md): Đã gắn liên kết `Code signing policy` và dòng công nhận SignPath.io / SignPath Foundation.
- [release.yml](../.github/workflows/release.yml): Job `build-windows` đã tích hợp `signpath/github-action-submit-signing-request@v3` (tự động bỏ qua nếu chưa gắn Secret, nên build bình thường không bao giờ bị lỗi trước khi bạn đăng ký xong).

### Các bước bạn cần tự đăng nhập & điền
1. **Đăng nhập / Đăng ký miễn phí tại SignPath Foundation**:
   - Truy cập: https://signpath.org/foundation (chọn **Apply for open source** / đăng nhập bằng tài khoản GitHub `@sswizzz` đã bật 2FA).
   - Điền link repository: `https://github.com/sswizzz/minesweeper-rs`
   - Điền link Code Signing Policy: `https://github.com/sswizzz/minesweeper-rs/blob/main/CODE_SIGNING_POLICY.md`
   - Cài đặt **SignPath GitHub App** cho repo `minesweeper-rs` khi được SignPath hướng dẫn và đợi email xét duyệt (thường vài ngày).
2. **Tạo Project & Signing Policy trên SignPath Dashboard**:
   - Tạo Project slug: `minesweeper-rs`
   - Gắn Signing Policy slug: `release-signing` (hoặc đặt tên theo ý bạn) và chọn artifact config cho `.exe` từ workflow `Release Multi-Platform`.
   - Lấy **Organization ID** và **API Token** (từ SignPath User Profile / CI User).
3. **Điền vào GitHub Repository Settings** (`https://github.com/sswizzz/minesweeper-rs/settings/secrets/actions`):
   - Tab **Secrets** → Thêm mới Secret:
     - `SIGNPATH_API_TOKEN` = *(API Token lấy từ SignPath)*
   - Tab **Variables** → Thêm mới Variable:
     - `SIGNPATH_ORGANIZATION_ID` = *(Organization ID lấy từ SignPath)*
     - *(Tùy chọn nếu đặt tên slug khác mặc định)*: `SIGNPATH_PROJECT_SLUG`, `SIGNPATH_SIGNING_POLICY_SLUG`
4. **Hoàn tất**: Từ lần push tag `v*` tiếp theo, file `minesweeper-rs-v*-windows-x64.exe` trong GitHub Releases sẽ được **tự động ký chữ ký số hợp lệ** mang tên *SignPath Foundation*.

---

## Cách 2: Phát hành lên Microsoft Store (File `.msix` — 100% không hiện cảnh báo ngay từ lượt tải đầu)

### Phần đã làm sẵn trong repo
- [AppxManifest.xml](../windows/msix/AppxManifest.xml) & 7 icon chuẩn kích thước (`44x44`, `50x50`, `150x150`, `310x150`, scale-200) tại `windows/msix/Assets/`.
- [build-msix.yml](../.github/workflows/build-msix.yml): Tự động build `minesweeper-rs.exe` bản MSVC x64 và đóng gói thành **`.msix` chưa ký** (đúng chuẩn Microsoft Store yêu cầu để Store tự ký bằng chứng chỉ hệ thống Windows).

### Các bước bạn cần tự đăng nhập & nộp Store
1. **Đăng nhập Microsoft Partner Center**:
   - Truy cập: https://partner.microsoft.com/dashboard
   - Đăng nhập tài khoản Microsoft và đăng ký **Developer account** (tài khoản cá nhân Microsoft Store hiện đang miễn phí tại nhiều khu vực hỗ trợ hoặc thu phí nhỏ tùy quốc gia).
2. **Tạo App mới & Giữ tên `Minesweeper RS`**:
   - Vào **Apps and games** → **New product** → **MSIX or PWA app** → giữ tên **Minesweeper RS**.
   - Vào mục **Product management → Product Identity**, sao chép chính xác 3 giá trị:
     - `Package/Identity/Name` (ví dụ `12345sswizzz.MinesweeperRS`)
     - `Package/Identity/Publisher` (ví dụ `CN=XXXXXXXX-XXXX-XXXX-XXXX-XXXXXXXXXXXX`)
     - `Package/Properties/PublisherDisplayName` (tên hiển thị nhà phát hành của bạn)
3. **Điền 3 giá trị đó vào GitHub Variables** (`https://github.com/sswizzz/minesweeper-rs/settings/variables/actions`):
   - `MSIX_IDENTITY_NAME` = *(Package/Identity/Name)*
   - `MSIX_PUBLISHER` = *(Package/Identity/Publisher)*
   - `MSIX_PUBLISHER_DISPLAY_NAME` = *(PublisherDisplayName)*
4. **Lấy file `.msix` & Upload lên Store**:
   - Vào tab **Actions** trên GitHub → chọn workflow **`Build Windows MSIX (Microsoft Store)`** → bấm **Run workflow** (hoặc push tag `v*` mới).
   - Tải artifact **`windows-msix-store`** (chứa file `minesweeper-rs-X.Y.Z.0-x64.msix`).
   - Quay lại Partner Center → tạo bản nộp (**Submission**) → tải file `.msix` đó lên mục **Packages**, điền mô tả/ảnh chụp màn hình/phân loại tuổi (PEGI 3 / Everyone) và bấm **Submit to the Store**.
   - Sau khi Microsoft duyệt (thường 1–3 ngày), người dùng cài từ **Microsoft Store** (hoặc tải file Store) sẽ **không bao giờ thấy bất kỳ cảnh báo SmartScreen nào**.
