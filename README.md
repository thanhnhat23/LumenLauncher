# Lumen Launcher 0.8.1 · Windows x64

[Mã nguồn website](website/) · [Các bản phát hành](https://github.com/thanhnhat23/LumenLauncher/releases) · [Báo lỗi](https://github.com/thanhnhat23/LumenLauncher/issues)

Lumen là launcher độc lập, phi lợi nhuận cho Minecraft Java Edition. Không liên kết với Mojang hay Microsoft.

## Lumen 0.8.1

Lumen là launcher độc lập. Máy mới sử dụng %APPDATA%/LumenLauncher. Nếu chưa có thư mục này và tìm thấy instance cũ ở thư viện PrismLauncher, Lumen tiếp tục dùng dữ liệu tại chỗ. Đặt LUMEN_ROOT thành đường dẫn thư viện riêng để chọn một vị trí khác trước khi mở ứng dụng. Biến LUMEN_PRISM_ROOT cũ vẫn được hỗ trợ. Định dạng mmc-pack.json và nguồn metadata phiên bản, loader và Java của Prism được dùng để tương thích. Bản tải không bao gồm Minecraft hoặc các runtime Java.

Trong Cài đặt, chọn Java, bộ thu gom và RAM rồi lưu. Mở Hiệu năng → Kiểm tra JVM để thử cấu hình đã lưu. Header gọn là lựa chọn thử nghiệm trong Lumen cho Java 25 trở lên. Ghi thời gian dừng GC là lựa chọn riêng từ Java 9, không cần cài mod. Chỉ ghi khi chạy game qua hồ sơ, không ghi phiên demo. Sau khi chơi, mở Hiệu năng để xem hai phiên gần nhất. P95 cần ít nhất 20 lần dừng. Log nằm trong %LOCALAPPDATA%/LumenLauncher/gc và có giới hạn dung lượng. Mức sử dụng heap và thời gian GC không phải FPS.

### Tự tối ưu JVM theo phiên chơi

Trong Cài đặt của từng instance, bật **Tự tối ưu JVM theo phiên chơi** rồi lưu. Tính năng này mặc định tắt. Lumen chỉ thay đổi tham số lúc khởi chạy. Tắt công tắc để dùng lại cấu hình thủ công. Chọn **Hiệu năng → Kiểm tra JVM** để xem cấu hình dự kiến với lượng RAM trống hiện tại.

- Từ Java 9, Lumen ghi GC cục bộ. Khi chọn GC tự động, máy có từ 4 luồng CPU và Java 17 trở lên ưu tiên G1. Với G1 và Java 25 trở lên, Lumen thử header gọn bằng chính JVM đã chọn và bỏ tuỳ chọn này nếu JVM từ chối.
- Mức RAM đã lưu là trần heap. Trước khi có lịch sử, Vanilla nhắm tới 3 GiB, bản có loader dùng trần đã đặt. Lumen xét thêm một nửa RAM vật lý và RAM trống trừ 2 GiB, giữ mức tối thiểu 2 GiB nếu trần cho phép. Đây là giới hạn heap, tiến trình còn cần bộ nhớ ngoài heap.
- Trong hai phiên gần nhất, chỉ dùng bản ghi chưa xoay log, cùng phiên bản Minecraft, Java chính, loader và danh sách tên cùng kích thước tệp mod. Cần mốc GC từ giây 60 và ít nhất 5 mẫu heap dạng M->M(M). Nếu GC không cung cấp mẫu phù hợp, Lumen dùng cấu hình theo máy.
- Mục tiêu heap bằng hai lần mức cao nhất sau GC cộng 512 MiB, làm tròn lên theo bước 256 MiB. Khi có Full GC hoặc P95 dừng GC trên 25 ms, Lumen thử tăng ít nhất 512 MiB trong giới hạn cho phép. Giảm theo lịch sử cần hai phiên và mỗi lần giảm tối đa 512 MiB. RAM trống thấp có thể giới hạn heap ngay lập tức.
- Các ngưỡng này là quy tắc thử nghiệm. Chúng không dự đoán FPS. Với modpack lớn, kiểm tra RAM trống trước khi chơi và đặt trần đủ cao.

Chạy ./bench-layout.ps1 -JdkHome <thư-mục-JDK-25> để đo kích thước đối tượng tổng hợp. Công cụ Java Instrumentation này chỉ chạy trong tiến trình thử nghiệm, không gắn vào game. Trên Microsoft OpenJDK 25.0.5.1 x64, ba lần mỗi cấu hình G1 với heap 256 MiB cho cùng kết quả.

| Mẫu một triệu phần tử | Header thường (byte) | Header gọn (byte) |
|---|---:|---:|
| Hai số nguyên mỗi đối tượng | 28.000.016 | 20.000.016 |
| Ba số nguyên mỗi đối tượng | 28.000.016 | 28.000.016 |
| Hai mảng nguyên thủy và đối tượng chứa | 8.000.056 | 8.000.048 |

## Cài đặt 0.8

Thư viện → Tạo instance → ATLauncher, FTB hoặc Technic. Chọn gói và bản phát hành, kiểm tra loader, số tệp và đặt tên. Lumen tải trong thư mục tạm rồi chuyển sang thư viện khi thành công. Có thể hủy trong hộp thoại. Phiên bản modpack mở lại nguồn của gói đã cài, tạo bản khác để bảo toàn dữ liệu. Tạo từ mẫu này sao chép mod và cấu hình, bỏ qua thế giới và ảnh chụp.

Khám phá → Xem chi tiết hiển thị mô tả, tác giả, ảnh, giấy phép và phiên bản do kho trả về. Tra cứu tệp cục bộ chỉ gửi SHA-512 tới Modrinth khi người dùng chọn. CurseForge cần LUMEN_CURSEFORGE_API_KEY. Không lưu key trong mã nguồn.

Cài đặt → để trống Java để tự chọn Java tương thích. Khi thiếu, Lumen tải runtime Windows x64 từ Mojang theo metadata Prism khi kiểm tra thư viện hoặc chơi. Thu gom bộ nhớ mặc định để JVM chọn. G1 và ZGC là tùy chọn từng instance. Không cần cài mod cho các tính năng này.

## Phạm vi so với Prism

Chưa tương đương hoàn toàn. Chưa có nhập trực tiếp thư mục ứng dụng FTB, FTB Legacy riêng, lệnh tùy chỉnh trước và sau khi chơi, proxy tùy chỉnh, cập nhật modpack tại chỗ hoặc bộ cài ZIP CurseForge. Gói cần máy chủ Solder ngoài danh sách hỗ trợ, bản vá JAR tùy biến, tệp chặn tải ngoài hay thành phần ATLauncher đặc biệt có thể không cài được. Khi dùng mẫu, kiểm tra cấu hình trước khi chia sẻ. Lumen không tự sao chép thế giới khi đổi modpack.

## Giao diện 0.7

Thanh bên luôn hiển thị. Ctrl+N tạo instance, Ctrl+L mở nhật ký Minecraft, Esc đóng lớp đang mở. Chọn instance để ghim, đổi nhóm, tạo lối tắt chơi offline hoặc mở bảng quản lý. Nhóm, ghim, ghi chú và máy chủ đánh dấu lưu riêng trong %LOCALAPPDATA%/LumenLauncher. Danh sách servers.dat được đọc riêng.

Trong Quản lý, hãy sao lưu thế giới trước khi đổi Minecraft hoặc loader. Khôi phục phiên bản chỉ khôi phục cấu hình gói trước đó, không hoàn tác thay đổi thế giới hay mod. Muốn theo dõi nhật ký và dừng game từ Lumen, hãy tắt tự đóng launcher khi chơi. Chỉ dừng được tiến trình do phiên Lumen hiện tại khởi chạy. Xem trước và xóa thông tin riêng tư trước khi chia sẻ nhật ký lên mclo.gs. Chỉ gửi khi bấm xác nhận.

Nhập ZIP và MRPACK từ máy. ATLauncher, FTB và Technic hỗ trợ tải trực tiếp trong Tạo instance. Biểu tượng gốc trong icons/lumen.svg, tạo tệp ICO bằng node make-icon.mjs.

Giải nén tất cả tệp và mở Lumen.exe. Giữ WebView2Loader.dll bên cạnh ứng dụng. Lumen chạy Java trực tiếp. Sao lưu thế giới trước khi đổi phiên bản và tránh chỉnh cùng một thư viện từ hai launcher.

## Giao diện

Tauri 2, React, TypeScript, Tailwind CSS 4 và các thành phần [shadcn/ui](https://ui.shadcn.com/) tùy biến trên Radix. Ảnh nền Lumen được vẽ bằng Canvas. Các trang phụ tải khi mở. Danh sách mod chỉ dựng các hàng gần vùng nhìn thấy. Lumen tắt tăng tốc GPU riêng cho WebView2 của launcher. Quá trình Java dùng cấu hình đồ họa của game.

Nút mũi tên cạnh Chơi ngay cho phép thay đổi tùy chọn Đóng Lumen khi chơi (mặc định bật). Lumen thoát sau khi tạo tiến trình Java thành công, trước khi biết game có vào được menu. Tắt tùy chọn này nếu cần theo dõi console. Có thể mở lại Lumen để đọc nhật ký. Cấu hình hiệu năng chỉ áp dụng khi bạn xác nhận.

## Hồ sơ offline

Lần mở đầu tiên, Lumen đọc hồ sơ có loại Offline trong accounts.json, chỉ sử dụng tên và UUID cục bộ. Chọn Tài khoản → Offline → Đặt mặc định để lưu các hồ sơ offline vào %LOCALAPPDATA%/LumenLauncher/profiles.json và ưu tiên bản cục bộ cho những lần sau. Không cần Client ID. Giữ cùng UUID giúp duy trì danh tính người chơi, nhưng chưa thử mở world của bạn. Hồ sơ offline chỉ dùng cho chơi cục bộ hoặc máy chủ hỗ trợ offline. Khi không có hồ sơ được chọn, ứng dụng chỉ mở demo trong thư mục riêng.

Bản hiện tại chuẩn bị thư viện và khởi chạy Java cho Vanilla, Fabric, Quilt, Forge và NeoForge hiện đại. Tự dựng classpath và kiểm tra tệp còn thiếu trong cache. Đã thử trực tiếp 26.2. Khi có đủ tài nguyên, Lumen khởi chạy không cần tải lại. Một số mod, dịch vụ của game vẫn có thể gọi mạng. Các phiên bản chưa cài cần kết nối để tải metadata, assets và thư viện. Chọn javaw.exe đúng phiên bản trong Cài đặt. Chưa có trình tải Java hoặc đồng bộ thời gian chơi của Prism.

## Tạo và quản lý instance

Thư viện → Tạo instance. Chọn Release, Snapshot, Thử nghiệm, Beta hoặc Alpha rồi chọn bản game. Bước hai chọn Vanilla hoặc mod loader. Forge, NeoForge và LiteLoader lọc theo bản game. Fabric và Quilt kiểm tra intermediary. Bản loader được đề xuất xếp trước. Lumen đọc chỉ mục từ meta.prismlauncher.org khi mở ứng dụng và tự kiểm tra định kỳ sau một giờ, cũng như khi có mạng trở lại. Danh sách đã lưu xuất hiện trước và lựa chọn đang dùng được giữ lại khi dữ liệu mới về. Dữ liệu lưu trong %LOCALAPPDATA%/LumenLauncher/catalog. Khi mất mạng dùng danh sách đã lưu. Bản mới cần metadata tương thích và Java phù hợp. Instance có sẵn không tự nâng cấp.

### Giới hạn tương thích

Đã kiểm tra classpath, bộ cài, tài nguyên và Java cho Minecraft 26.2 với Vanilla, Fabric 0.20.1, Quilt 0.31.0-beta.9, Forge 65.1.10 và NeoForge 26.2.0.95. Kiểm tra này chưa mở game đến menu. Java 25 không phù hợp cho mọi bản cũ. Chọn runtime theo bản game. Một số bản applet, LiteLoader và Forge cũ cần Prism để chạy. Các phiên bản thử nghiệm có thể phụ thuộc vào thành phần riêng chưa hỗ trợ. Không dùng world đang chơi để thử bản mới.

Tham khảo mã nguồn [Prism CustomPage](https://github.com/PrismLauncher/PrismLauncher/blob/40dc36e340238f6966c5f343d2ecd05712079fbc/launcher/ui/pages/modplatform/CustomPage.cpp) và [ForgeWrapper](https://github.com/PrismLauncher/ForgeWrapper). Đăng ký khóa CurseForge của ứng dụng qua [CurseForge Console](https://support.curseforge.com/support/solutions/articles/9000208346-about-the-curseforge-api-and-how-to-apply-for-a-key). Lumen không lấy khóa tích hợp từ Prism.

## Tài khoản và skin

Bấm tên người chơi ở góc trên phải. Hồ sơ offline tạo mới dùng UUID riêng. Để giữ đồ và dữ liệu world, chọn hồ sơ cũ. Trong Skin offline, chọn PNG 64×64 hoặc 64×32 tối đa 1 MiB, hoặc link HTTPS trực tiếp không chuyển hướng. Lumen lưu config/offlineskins/Tên.png và giữ bản trước trong .bak. Cài OfflineSkins qua nút riêng cho Fabric 26.2 nếu muốn dùng trong game. Yêu cầu Fabric Loader từ 0.19.3 và Fabric API từ 0.152.0+26.2. Dùng /offlineskins list trong game. Skin này chỉ dùng cục bộ.

Microsoft cần Application ID công khai của ứng dụng bạn kiểm soát, hỗ trợ tài khoản Microsoft cá nhân, public client device flow và có quyền truy cập Minecraft Services. Xác nhận trên trang Microsoft và chỉ khi bạn nhận ra ứng dụng. Không nhập mật khẩu hay client secret vào launcher. Lumen xác minh quyền sở hữu Java và hồ sơ Minecraft. Phiên hết khi thoát launcher hoặc token hết hạn. Lumen dùng tham số Java --accessToken cho game, tránh chia sẻ dòng lệnh tiến trình hoặc log. Chỉ dùng Java và mod đáng tin cậy. Nút đăng xuất bỏ phiên trong launcher, không kết thúc phiên game đang chạy.

## Nguồn nội dung và hiệu năng

Khám phá → Modrinth hoặc CurseForge. Danh sách tự tải theo phiên bản, nguồn và loại gói. Khi gõ, đợi 350 ms để cập nhật. Kết quả gần đây được giữ tối đa 3 phút. Có thể mở trang CurseForge và chọn Thêm từ máy để nhập JAR Fabric, Quilt, Forge, NeoForge hay ZIP tài nguyên hoặc shader. Xác nhận phiên bản game, nguồn và phụ thuộc trước khi chọn tệp. Tìm và cài trực tiếp qua API CurseForge cần biến môi trường LUMEN_CURSEFORGE_API_KEY do chủ ứng dụng cấu hình trước khi mở launcher. Không chia sẻ khóa. Chỉ nhận tệp có URL tải được phép và mã SHA-1 của nhà cung cấp. Chưa nhập trực tiếp ZIP modpack CurseForge. MRPACK và ZIP Prism dùng Thư viện.

Tạm ẩn và Khôi phục áp dụng cho ZIP tài nguyên hoặc shader. Chọn lại trong game nếu cần. Khi có config/iris.properties, vào Hiệu năng để bật hoặc tắt shader mà giữ lựa chọn gói. Cấu hình cũ ở lumen-backups/iris.properties.bak. So sánh cùng một world, vị trí, hướng nhìn, thời gian đo và khoảng cách dựng hình. Không đổi đồng thời cả preset và shader khi muốn biết nguyên nhân.

## Các mục chính

- Chơi ngay chạy Java trực tiếp. Tùy chọn có địa chỉ máy chủ và đóng Lumen sau khi khởi chạy. Nhật ký ở %LOCALAPPDATA%/LumenLauncher/logs. Đóng game trước khi sửa mod hoặc tùy chọn game. Cơ chế kiểm tra hiện tại cũng có thể chặn khi có ứng dụng Java khác đang chạy.
- Cài đặt lưu tên hiển thị riêng, giới hạn RAM, Java và độ phân giải vào lumen.json của từng instance. Có kiểm tra thư viện, console và trích lỗi gần đây. Tránh công khai toàn bộ log vì có thể có thông tin cá nhân.
- Thư viện tạo instance theo loader, nhập gói ZIP Prism và .mrpack cục bộ, sao chép, lưu trữ, khôi phục. Chỉ hỗ trợ gói Modrinth dùng nguồn CDN Modrinth, không tải mục optional. Bản nhập tách riêng, bỏ lệnh tùy chỉnh và đường dẫn Java của gói. Kiểm tra loader và Java trước khi chơi. Chỉ nhập gói tin cậy.
- Sao lưu ZIP world và xuất bản sao cá nhân vào Lumen/exports trong thư viện đang chọn. Xuất ZIP không bao gồm toàn bộ dữ liệu ngoài game. Bản sao có thể chứa dữ liệu cá nhân trong config hoặc world. Lưu trữ di chuyển thư mục instance ra khỏi thư viện dùng chung, có thể khôi phục lại từ Lumen.
- Mod hiển thị biểu tượng, tìm theo tên, ID và tên tệp. Có kiểm tra SHA-256, bật/tắt và nhận diện ID mod bị trùng. Khi bạn chọn kiểm tra cập nhật, Lumen gửi SHA-512 của mod, tên loader và phiên bản game tới Modrinth. Bản khác chưa chắc mới hơn bản tùy chỉnh, kiểm tra trước khi cài. Tệp cũ được đổi đuôi .disabled.
- Khám phá sử dụng Modrinth API v2. Kiểm tra SHA-512 khi tải. Xem phụ thuộc bắt buộc trước khi cài, chưa tự động giải quyết toàn bộ dependency. Chỉ cài mod từ nguồn bạn tin tưởng.
- Hiệu năng có hai preset cần xác nhận. Lumen thay đổi 5 khóa trong options.txt, lưu lại bản cũ trong lumen-backups rồi cho phép hoàn tác. Giảm tầm nhìn và khoảng mô phỏng có thể tác động tới trải nghiệm chơi.

## Đo hiệu năng

LumenFrames-26.2.jar là mod client thử nghiệm tùy chọn cho Fabric Minecraft 26.2, Java 25 trên Windows x64. Chỉ cài khi bấm nút trong Hiệu năng. Tắt bằng tab Mod. Mod đo khoảng cách thời gian giữa các lần gọi runTick, bỏ mẫu lớn hơn 2 giây, ghi FPS trung bình và p99 trong 256 khung hình gần nhất ra lumen-frames.txt. Số đo có thể gồm menu hoặc màn hình tải, không phải FPS GPU. Không thay đổi gameplay. JNI gọi Rust theo nhóm 8 mẫu. Nếu không tải được DLL, mod chuyển sang Java. 

So sánh preset trên cùng world và vị trí, cùng shader, thời tiết, góc nhìn, giới hạn FPS và thời gian chờ tải chunk. Đợi tải xong, đo vài cửa sổ liên tiếp khi đang chơi và so sánh cả FPS lẫn p99. Tầm nhìn thấp hơn có thể làm cảnh vật xa biến mất sớm, giảm simulation distance có thể ảnh hưởng hành vi thực thể trong thế giới đơn. Kết quả benchmark trong client/build.ps1 chỉ đo xử lý p99 trên dữ liệu tổng hợp.

## Build và kiểm thử

Chạy ./build.ps1 trong PowerShell. Cần Node.js 22.12+, npm, Microsoft Edge để kiểm thử giao diện, Rust stable GNU x64, MSYS2 UCRT64, dùng -WithMeter nếu muốn biên dịch thêm mod đo khung hình với các phụ thuộc trong client/build.ps1. Đặt LUMEN_TEST_JAVA tới java.exe của JDK 25 rồi chạy cargo test --release -- --include-ignored để chạy thêm kiểm thử Modrinth trực tuyến sau khi thêm C:/msys64/ucrt64/bin vào PATH. Chạy dist/Lumen.exe --check để xuất check.txt tại thư mục hiện hành. dist/Lumen.exe --play 26.1.1 khởi động instance tương ứng.

LUMEN_PRISM_ROOT cho phép chỉ định thư mục dữ liệu khác. Lumen dùng Windows curl.exe và Microsoft Edge WebView2 Runtime. Nếu đang mở Lumen, hãy thoát trước khi build lại để Windows cho phép ghi đè tệp chạy.

Tham khảo [Prism](https://prismlauncher.org/), [Modrinth](https://modrinth.com/app), [GDLauncher](https://gdlauncher.com/) và [API Modrinth](https://docs.modrinth.com/api/).
