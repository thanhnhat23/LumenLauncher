# Lumen Launcher 0.8.1 · Windows x64

[English](README.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Tiếng Việt](README.vi.md)

[Trang web](website/) · [GitHub Releases](https://github.com/thanhnhat23/LumenLauncher/releases) · [Báo lỗi](https://github.com/thanhnhat23/LumenLauncher/issues)

Lumen là launcher độc lập, phi lợi nhuận cho Minecraft Java Edition. Dự án không liên kết với Mojang hoặc Microsoft.

## Bắt đầu

Giải nén toàn bộ ZIP vào thư mục riêng. Giữ WebView2Loader.dll cạnh Lumen.exe rồi mở ứng dụng. Windows cần Edge WebView2 Runtime và curl.exe. Gói không chứa Minecraft hay Java. Sao lưu thế giới và tránh sửa thư viện từ hai launcher cùng lúc.

Mặc định là tiếng Anh. Chọn tiếng Anh, Nhật, Hàn hoặc Việt trên thanh trên cùng. Hãy lưu trước khi đổi vì giao diện sẽ tải lại. Website nhớ lựa chọn riêng. Nội dung thiếu bản dịch dùng tiếng Anh.

Thư viện mới dùng %APPDATA%/LumenLauncher. Nếu chưa có, Lumen có thể dùng thư viện PrismLauncher sẵn có tại chỗ. Đặt LUMEN_ROOT để đổi đường dẫn. LUMEN_PRISM_ROOT vẫn được hỗ trợ. Lumen đọc mmc-pack.json và metadata phiên bản, loader và Java từ Prism.

Ctrl+N tạo instance, Ctrl+L mở nhật ký, Esc đóng hộp thoại. Tắt Đóng Lumen khi chơi để xem log và dừng game do phiên hiện tại chạy. Mặc định Lumen thoát khi Java khởi động, trước khi game vào menu.

## Tài khoản và skin

Chọn hồ sơ offline để chơi cục bộ hoặc máy chủ hỗ trợ. Giữ UUID cũ để giữ dữ liệu. Lumen đọc tên và UUID offline trong accounts.json rồi lưu hồ sơ đã chọn vào %LOCALAPPDATA%/LumenLauncher/profiles.json. Không có hồ sơ thì mở demo riêng.

Microsoft cần Application ID công khai, hỗ trợ tài khoản cá nhân, mã thiết bị và quyền Minecraft Services. Xác nhận ứng dụng trên trang Microsoft. Không nhập mật khẩu hay secret vào Lumen. Phiên hết khi thoát hoặc token hết hạn. Đăng xuất không dừng game. Không chia sẻ dòng lệnh có --accessToken.

Dùng PNG 64×64 hoặc 64×32 tối đa 1 MiB hoặc HTTPS trực tiếp không chuyển hướng. Lưu `config/offlineskins/<name>.png` và bản .bak. OfflineSkins cho Fabric 26.2 cần Loader 0.19.3+ và Fabric API 0.152.0+26.2. Dùng /offlineskins list trong game. Skin chỉ dùng cục bộ.

## Thư viện và nội dung

Tạo bản phát hành, snapshot, thử nghiệm, beta hoặc alpha rồi chọn loader. Lumen cập nhật meta.prismlauncher.org khi mở, mỗi giờ và khi có mạng lại. Có danh sách lưu cục bộ. Không tự nâng bản đã cài. Cấu hình lưu ở lumen.json.

Cài ATLauncher, FTB hoặc Technic thành instance mới. Kiểm tra bản, dung lượng và tệp. Có thể hủy. Mẫu chỉ chép mod và cấu hình. Khám phá hiển thị mô tả, ảnh, giấy phép, phiên bản và phụ thuộc từ Modrinth hoặc CurseForge. Đặt riêng LUMEN_CURSEFORGE_API_KEY rồi khởi động lại để dùng API.

Chỉ nhập Prism ZIP hoặc MRPACK đáng tin cậy. MRPACK cần nguồn CDN Modrinth và bỏ qua tệp tùy chọn. Tự kiểm tra phụ thuộc. Sao lưu thế giới trước khi đổi loader hay phiên bản. Khôi phục phiên bản chỉ phục hồi cấu hình. Có thể khôi phục instance lưu trữ. ZIP trong Lumen/exports có thể chứa dữ liệu riêng tư.

Đóng game trước khi sửa. Tìm mod theo tên, ID, tệp, kiểm tra SHA-256 và trùng ID. Khi kiểm tra cập nhật, Lumen gửi SHA-512, loader và bản game tới Modrinth. Kiểm tra trước khi thay thế. Tệp cũ và ZIP ẩn dùng đuôi .disabled. Chọn lại gói đã khôi phục trong game.

Log, ghi chú, ghim, nhóm và máy chủ đánh dấu lưu trong %LOCALAPPDATA%/LumenLauncher. Xóa dữ liệu riêng tư trước khi xác nhận gửi lên mclo.gs. Ai có liên kết cũng đọc được.

Đã kiểm tra thư viện Minecraft 26.2 với Vanilla, Fabric 0.20.1, Quilt 0.31.0-beta.9, Forge 65.1.10 và NeoForge 26.2.0.95. Chưa bảo đảm chơi được tất cả. Bản cũ có thể cần Prism. Chưa hỗ trợ nhập ứng dụng FTB trực tiếp, lệnh tùy chỉnh, proxy, nâng gói tại chỗ, tệp hạn chế tải hay cài ZIP CurseForge.

## Java và hiệu năng

Để trống Java để tự chọn. Lumen có thể tải runtime Windows x64 còn thiếu từ Mojang theo metadata Prism. Có thể chọn G1 hoặc ZGC. Kiểm tra JVM thử cấu hình đã lưu mà không mở game.

Tự tối ưu tùy chọn theo instance. Java 9+ ghi tối đa ba phiên GC tại máy, hiển thị hai. Java 17+ có từ bốn luồng ưu tiên G1. G1 với Java 25+ thử header gọn. Tắt để dùng lại cấu hình thủ công.

RAM đã đặt là trần heap, không giới hạn toàn tiến trình. Mức đầu xét Vanilla 3 GiB, nửa RAM vật lý và RAM trống trừ 2 GiB. Nhắm tối thiểu 2 GiB khi trần cho phép. Kiểm tra RAM trống với gói lớn.

Chọn log chưa xoay, cùng game, Java chính, loader, tên và kích thước mod, từ 60 giây và 5 mẫu sau GC. Mục tiêu gấp đôi đỉnh sau GC cộng 512 MiB, làm tròn lên 256 MiB. Full GC hoặc P95 trên 25 ms ưu tiên tăng 512 MiB. Giảm theo lịch sử cần hai phiên và tối đa 512 MiB mỗi lần. P95 cần 20 lần dừng.

Lumen sao lưu options.txt vào lumen-backups trước khi đổi 5 thiết lập đồ họa. Giảm khoảng cách có thể ảnh hưởng tầm nhìn và hoạt động của trang trại. Kiểm tra riêng công tắc shader Iris.

LumenFrames-26.2.jar tùy chọn cần Fabric và Java 25. Công cụ đo khoảng cách giữa các lần runTick trên 256 khung hình, bỏ khoảng trên 2 giây và gửi 8 mẫu mỗi lần gọi JNI. Java tính p99 khi Rust không khả dụng. Chỉ số này không đo thời điểm GPU xuất hình.

Đo 1 triệu phần tử 3 lần bằng Java Instrumentation trên Windows x64, Microsoft OpenJDK 25.0.5.1, G1 và heap 256 MiB. Số liệu tính bằng byte trong thử nghiệm mô phỏng, không dùng để dự đoán FPS.

| Bố trí bộ nhớ | Header thường | Header gọn |
|---|---:|---:|
| Record 2 số nguyên | 28 000 016 | 20 000 016 |
| Record 3 số nguyên | 28 000 016 | 28 000 016 |
| Hai mảng số nguyên | 8 000 056 | 8 000 048 |

## Biên dịch và kiểm tra

Đóng Lumen. Cài Node.js 22.12 trở lên, npm, Edge, Rust stable Windows GNU x64 và MSYS2 UCRT64. Giao diện dùng Tauri 2, React, TypeScript, Tailwind CSS 4 và shadcn/Radix.

```powershell
npm.cmd ci
npm.cmd run build
npm.cmd test
cargo test --release --locked -j 4
./build.ps1
```

Thay đường dẫn ví dụ cho phù hợp. Kiểm thử trực tuyến cần mạng. Xem điều kiện dùng -WithMeter trong client/build.ps1. Đặt LUMEN_LANG thành en, ja, ko hoặc vi để chọn ngôn ngữ thông báo khi build.

```powershell
$env:Path = "C:/msys64/ucrt64/bin;" + $env:Path
$env:LUMEN_TEST_JAVA = "C:/jdk-25/bin/java.exe"
cargo test --release --locked -j 4 -- --include-ignored
./build.ps1 -WithMeter
./bench-layout.ps1 -JdkHome "C:/jdk-25"
./dist/Lumen.exe --check
./dist/Lumen.exe --play 26.1.1
```

--check ghi check.txt. --play nhận ID instance.

Soạn bản tiếng Anh trước và cập nhật Nhật, Hàn, Việt trong cùng thay đổi. Đồng bộ locales/ui, locales/rust, website/i18n.js, thông báo build và cả 4 bản README.

## Tài liệu tham khảo

[Prism Launcher](https://prismlauncher.org/) · [CustomPage](https://github.com/PrismLauncher/PrismLauncher/blob/40dc36e340238f6966c5f343d2ecd05712079fbc/launcher/ui/pages/modplatform/CustomPage.cpp) · [ForgeWrapper](https://github.com/PrismLauncher/ForgeWrapper) · [Modrinth](https://modrinth.com/app) · [Modrinth API](https://docs.modrinth.com/api/) · [GDLauncher](https://gdlauncher.com/) · [CurseForge Console](https://support.curseforge.com/support/solutions/articles/9000208346-about-the-curseforge-api-and-how-to-apply-for-a-key) · [shadcn/ui](https://ui.shadcn.com/)
