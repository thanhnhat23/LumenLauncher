<p align="center"><img src="icons/lumen.svg" width="84" height="84" alt="Lumen"></p>
<h1 align="center">Lumen Launcher + Client</h1>
<p align="center">Lumen là ứng dụng mở Minecraft Java Edition trên Windows. Bạn có thể tạo nhiều bản chơi riêng, mỗi bản có thế giới, mod và cài đặt riêng.</p>
<p align="center"><strong>Mục tiêu của Lumen là giúp bạn tìm ra cách chơi mượt hơn trên máy mình mà vẫn giữ được hình ảnh đẹp như cũ.</strong></p>
<p align="center"><a href="README.md">English</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.vi.md">Tiếng Việt</a></p>
<p align="center"><a href="#start">Bắt đầu</a> &nbsp; · &nbsp; <a href="#compare">Lumen khác gì các lựa chọn khác?</a> &nbsp; · &nbsp; <a href="#engineering">Dành cho lập trình viên</a></p>

![Lumen Launcher](website/launcher-start.png)

## Vì sao Minecraft báo 120 FPS mà vẫn khựng?

Bạn quay sang nhìn ngôi làng. Hình ảnh đứng lại một nhịp rồi nhảy sang góc nhìn mới. Nhìn lên góc màn hình, bạn vẫn thấy 120 FPS.

FPS cho biết mỗi giây game hiển thị bao nhiêu khung hình. Ở 120 FPS ổn định, cứ khoảng 8 mili giây bạn thấy một hình mới. Chỉ cần một lần phải chờ tới 80 mili giây, bạn đã cảm thấy khựng dù những hình sau hiện ra rất nhanh.

## Máy còn dư RAM, có nên cấp thêm cho Minecraft không?

Còn tùy game khựng vì điều gì. Nếu Java liên tục phải dừng để dọn bộ nhớ, cấp thêm RAM có thể hữu ích. Nếu card đồ họa đang bận vẽ bóng đổ, thêm RAM có thể chẳng thay đổi được gì. Để bạn khỏi phải đoán, Lumen dự kiến cho phép thử ngay trên máy mình trước khi lưu.

1. **Chọn điều bạn muốn cải thiện.** Có hôm bạn muốn game bớt khựng. Có hôm bạn lại muốn chừa RAM để vừa chơi vừa gọi Discord với bạn bè.
2. **Thử hai mức RAM.** Ví dụ, nếu bạn cho phép game dùng tối đa 6 GB, Lumen có thể thử lần lượt 4 GB và 6 GB trên bản sao thế giới của bạn. Mỗi lần thử đều bắt đầu ở cùng vị trí, nhìn về cùng một hướng. Bạn có thể dừng bất cứ lúc nào. Thế giới gốc vẫn nguyên vẹn.
3. **Xem kết quả rồi quyết định.** Nếu game bớt khựng rõ rệt qua nhiều lần thử ở mức 6 GB, bạn có thể lưu mức đó cho riêng bản đang chơi. Nếu không thấy khác biệt, cứ giữ 4 GB. Lưu rồi vẫn có thể đổi lại.

### Một lần đo thực tế cho thấy điều gì?

Trong một thử nghiệm trước đây, Lumen giữ nguyên giới hạn RAM ở cả hai lượt. Ở lượt sau, game dùng **ít hơn gần nửa GB RAM**, nhưng số lần xử lý chậm lại tăng từ một lên ba. Nếu bạn đang muốn chơi mượt hơn, kết quả này chưa đủ thuyết phục để đổi cài đặt.

<details>
<summary><strong>Số liệu của hai lượt đo</strong></summary>

| Lượt đo | Số lượt xử lý mỗi giây | RAM game đã dùng | Số lần xử lý lâu hơn 50 mili giây |
| --- | ---: | ---: | ---: |
| Lần đầu | 249.54 | 1949 MiB | 1 |
| Lần sau | 276.70 | 1474 MiB | 3 |

Cả hai lần đều giới hạn ở 4 GiB. Game có thể xử lý xong nhiều việc hơn trong một giây mà màn hình vẫn chưa kịp hiển thị thêm khung hình. Vì vậy, đừng đọc cột thứ hai như chỉ số FPS.

</details>

## Bây giờ tôi dùng Lumen để làm gì?

- **Chơi có hoặc không có mod.** Giữ một bản Minecraft nguyên gốc và một bản có mod. Khi muốn đổi, bạn chỉ cần chọn bản chơi, khỏi phải di chuyển từng tệp.
- **Tìm và quản lý mod.** Xem các bộ mod, kiểm tra tệp trùng và đọc nhật ký khi game không mở được.
- **Để Lumen chọn Java và điều chỉnh RAM.** Bạn có thể bật tự chỉnh RAM cho từng bản chơi dựa trên những lần chơi trước. Tính năng so sánh hai cấu hình và client riêng vẫn đang ở giai đoạn thiết kế.

| Tạo instance | Xem nhật ký |
| :---: | :---: |
| ![Tạo instance](website/launcher-wizard.png) | ![Xem nhật ký](website/launcher-log.png) |

## Minecraft chạy bằng Java, vậy Rust giúp gì?

Launcher là ứng dụng bạn mở để chọn bản chơi và bấm Chơi. Client là phần game chạy trên máy bạn. Lumen dùng Rust để chuẩn bị tệp và mở game. Sau đó launcher có thể tự đóng để trả lại RAM. Minecraft và các mod vẫn chạy bằng Java.

Đôi khi chỉ cần đổi cách lưu dữ liệu là đã tiết kiệm được RAM. Trong ví dụ bên dưới, cùng một lượng thông tin trước đây cần khoảng 28 MB, sau khi sắp xếp lại chỉ cần khoảng 8 MB. Cả hai cách đều dùng Java.

Về lâu dài, Lumen sẽ tìm xem bước nào làm game chậm. Nếu việc chuẩn bị địa hình để vẽ mất quá nhiều thời gian, nhóm sẽ thử dùng Rust cho riêng bước đó. Nếu card đồ họa còn dư sức, nó có thể giúp chọn những vật thể cần vẽ. Nếu cách mới chậm hơn hoặc làm hình ảnh hiển thị sai, Lumen sẽ quay về cách cũ.

<a id="compare"></a>

## Lumen khác gì các lựa chọn khác?

| | Ứng dụng này giúp gì cho bạn? | Lumen muốn làm thêm điều gì? |
| --- | --- | --- |
| [Horizon](https://github.com/horizon-rust/horizon/blob/main/docs/native-client.md) | Thử chơi Minecraft viết bằng Rust và so sánh các chế độ đồ họa. | Tiếp tục chơi bản Java với bộ mod quen thuộc. Chỉ thử Rust cho từng tác vụ và cho phép quay về cách cũ nếu mod hiển thị sai. |
| [Prism Launcher](https://prismlauncher.org/) | Quản lý nhiều bản Minecraft với mod và cài đặt riêng. | Thử xem đổi mức RAM có giúp từng bản chơi mượt hơn không và hoàn tác nếu cần. |
| [Modrinth App](https://modrinth.com/app) | Tìm, tạo và chia sẻ các bộ mod. | Kiểm tra nguyên nhân game chậm theo cùng một cách dù bạn tải bộ mod từ nhiều nơi. |
| [Lunar Client](https://www.lunarclient.com/features) | Chơi với các mod tích hợp sẵn và được cập nhật tự động. | Bắt đầu từ game nguyên bản rồi thử từng thay đổi để biết cái nào thực sự có ích. |

<a id="start"></a>

## Bắt đầu

> **[Build từ mã nguồn](#build)** → `dist/Lumen.exe`

Giải nén toàn bộ ZIP vào thư mục riêng. Giữ WebView2Loader.dll cạnh Lumen.exe rồi mở ứng dụng. Windows cần Edge WebView2 Runtime và curl.exe. Gói không chứa Minecraft hay Java. Sao lưu thế giới và tránh sửa thư viện từ hai launcher cùng lúc.

Mặc định là tiếng Anh. Chọn tiếng Anh, Nhật, Hàn hoặc Việt trên thanh trên cùng. Hãy lưu trước khi đổi vì giao diện sẽ tải lại. Website nhớ lựa chọn riêng. Nội dung thiếu bản dịch dùng tiếng Anh.

Thư viện mới dùng %APPDATA%/LumenLauncher. Nếu chưa có, Lumen có thể dùng thư viện PrismLauncher sẵn có tại chỗ. Đặt LUMEN_ROOT để đổi đường dẫn. LUMEN_PRISM_ROOT vẫn được hỗ trợ. Lumen đọc mmc-pack.json và metadata phiên bản, loader và Java từ Prism.

Ctrl+N tạo instance, Ctrl+L mở nhật ký, Esc đóng hộp thoại. Tắt Đóng Lumen khi chơi để xem log và dừng game do phiên hiện tại chạy. Mặc định Lumen thoát khi Java khởi động, trước khi game vào menu.

<details>
<summary><strong>Tài khoản và skin</strong></summary>

Chọn hồ sơ offline để chơi cục bộ hoặc máy chủ hỗ trợ. Giữ UUID cũ để giữ dữ liệu. Lumen đọc tên và UUID offline trong accounts.json rồi lưu hồ sơ đã chọn vào %LOCALAPPDATA%/LumenLauncher/profiles.json. Không có hồ sơ thì mở demo riêng.

Microsoft cần Application ID công khai, hỗ trợ tài khoản cá nhân, mã thiết bị và quyền Minecraft Services. Xác nhận ứng dụng trên trang Microsoft. Không nhập mật khẩu hay secret vào Lumen. Phiên hết khi thoát hoặc token hết hạn. Đăng xuất không dừng game. Không chia sẻ dòng lệnh có --accessToken.

Dùng PNG 64×64 hoặc 64×32 tối đa 1 MiB hoặc HTTPS trực tiếp không chuyển hướng. Lưu `config/offlineskins/<name>.png` và bản .bak. OfflineSkins cho Fabric 26.2 cần Loader 0.19.3+ và Fabric API 0.152.0+26.2. Dùng /offlineskins list trong game. Skin chỉ dùng cục bộ.

</details>

<details>
<summary><strong>Thư viện và nội dung</strong></summary>

Tạo bản phát hành, snapshot, thử nghiệm, beta hoặc alpha rồi chọn loader. Lumen cập nhật meta.prismlauncher.org khi mở, mỗi giờ và khi có mạng lại. Có danh sách lưu cục bộ. Không tự nâng bản đã cài. Cấu hình lưu ở lumen.json.

Cài ATLauncher, FTB hoặc Technic thành instance mới. Kiểm tra bản, dung lượng và tệp. Có thể hủy. Mẫu chỉ chép mod và cấu hình. Khám phá hiển thị mô tả, ảnh, giấy phép, phiên bản và phụ thuộc từ Modrinth hoặc CurseForge. Đặt riêng LUMEN_CURSEFORGE_API_KEY rồi khởi động lại để dùng API.

Chỉ nhập Prism ZIP hoặc MRPACK đáng tin cậy. MRPACK cần nguồn CDN Modrinth và bỏ qua tệp tùy chọn. Tự kiểm tra phụ thuộc. Sao lưu thế giới trước khi đổi loader hay phiên bản. Khôi phục phiên bản chỉ phục hồi cấu hình. Có thể khôi phục instance lưu trữ. ZIP trong Lumen/exports có thể chứa dữ liệu riêng tư.

Đóng game trước khi sửa. Tìm mod theo tên, ID, tệp, kiểm tra SHA-256 và trùng ID. Khi kiểm tra cập nhật, Lumen gửi SHA-512, loader và bản game tới Modrinth. Kiểm tra trước khi thay thế. Tệp cũ và ZIP ẩn dùng đuôi .disabled. Chọn lại gói đã khôi phục trong game.

Log, ghi chú, ghim, nhóm và máy chủ đánh dấu lưu trong %LOCALAPPDATA%/LumenLauncher. Xóa dữ liệu riêng tư trước khi xác nhận gửi lên mclo.gs. Ai có liên kết cũng đọc được.

Đã kiểm tra thư viện Minecraft 26.2 với Vanilla, Fabric 0.20.1, Quilt 0.31.0-beta.9, Forge 65.1.10 và NeoForge 26.2.0.95. Chưa bảo đảm chơi được tất cả. Bản cũ có thể cần Prism. Chưa hỗ trợ nhập ứng dụng FTB trực tiếp, lệnh tùy chỉnh, proxy, nâng gói tại chỗ, tệp hạn chế tải hay cài ZIP CurseForge.

</details>

---

<a id="engineering"></a>

## Dành cho lập trình viên

<details>
<summary><strong>Số liệu so sánh Java và Rust</strong></summary>

## Viết lại Java bằng Rust thực sự đem lại điều gì?

Giả sử một dịch vụ backend tiết kiệm 90% tài nguyên sau khi viết lại. Nếu đổi cả ngôn ngữ, cách bố trí dữ liệu và thuật toán cùng lúc, phần nào thực sự tạo ra khác biệt? Với máy chủ, chạy thêm được một tiến trình có thể giảm chi phí. Với người chơi, chỉ một khung hình trễ cũng đủ làm gián đoạn thao tác. Hai bài toán cần thước đo khác nhau.

Với một triệu cặp số nguyên, thí nghiệm Java bên dưới giảm từ 28.000.016 xuống 8.000.056 byte chỉ bằng cách thay mảng record bằng hai mảng nguyên thủy. Nếu mỗi phần tử Rust chiếm 8 byte, phần quản lý Vec chiếm 24 byte và dung lượng vừa đủ, tổng lý thuyết là 8.000.024 byte. Chênh lệch 32 byte này chưa tính chi phí bộ cấp phát. Vì vậy cần so với Java đã tối ưu trước khi chuyển việc sang mã native.

## Vì sao chọn Rust? Java dùng bộ nhớ ở đâu?

**Rust chạy phần launcher.** Khi đọc manifest, tìm thư viện, tính hash và khởi chạy tiến trình, mỗi tệp và vùng đệm có thời gian sử dụng khác nhau. Rust cho phép giải phóng chúng khi chủ sở hữu ra khỏi phạm vi. Tauri kết nối phần này với WebView2. Sau khi Java khởi động, Lumen có thể thoát để trả lại tài nguyên giao diện mà game vẫn chạy.

**Minecraft vẫn chạy trên JVM** để giữ khả năng tương thích với mod Java. Mảng tham chiếu đến nhiều đối tượng nhỏ tốn thêm chỗ cho con trỏ, header và phần căn chỉnh. Cấp phát nhanh có thể khiến GC chạy thường xuyên hơn. Nếu JVM tạm dừng đúng lúc dựng hình, một khung hình có thể bị trễ dù FPS trung bình cao. Cần đối chiếu thời điểm GC với thời gian từng khung hình vì tải GPU hoặc sinh chunk cũng có thể gây khựng.

</details>

<a id="spec"></a>

<details>
<summary><strong>Cách thiết kế phép so sánh</strong></summary>

## Đặc tả V1 • So sánh một thay đổi JVM

Lumen bắt đầu bằng cài đặt bạn vẫn dùng. Mỗi lần chỉ thử đổi một thứ, chẳng hạn giới hạn RAM hoặc lượng bộ nhớ Java dùng để ghi thông tin về từng đối tượng. Bấm Chơi như mọi ngày sẽ không tự chạy bài đo.

1. **Giữ nguyên cảnh chơi.** Lần đầu, Lumen sẽ hỗ trợ Minecraft 26.2 nguyên bản trên Windows 64 bit với Java 25. Mỗi lượt đều mở cùng một bản sao, đứng yên ở cùng vị trí và giữ nguyên góc nhìn, thời tiết, đồ họa. Lumen không dùng mod hoặc shader trong phép thử này và không dùng kết quả để tự chỉnh RAM cho lần chơi sau.

2. Mỗi lượt đều mở lại game. Khi thế giới đã hiện đầy đủ, chờ 60 giây rồi dùng F3 + L ghi ba đoạn, mỗi đoạn 10 giây. So sánh ba lần, luân phiên xem mức RAM nào được thử trước. Nếu bạn chuyển sang cửa sổ khác, bản ghi bị trùng hoặc thiếu hơn 10% số đo RAM, cần đo lại lần đó.

3. **Khi nào nên đổi?** Giả sử bạn chọn giảm khựng. Lumen xem những lúc game xử lý chậm nhất bằng cách xếp thời gian xử lý từ nhanh đến chậm và lấy mốc 99% (p99). Nếu bạn chọn tiết kiệm RAM, Lumen xem lượng RAM game dùng. Với mục tiêu đã chọn, cài đặt mới cần tốt hơn ở ít nhất hai trong ba lần so sánh và mức cải thiện ở giữa khi xếp ba kết quả phải đạt 10%. Tốc độ xử lý không được giảm quá 3%. Thời gian p99 và mức dùng RAM không được tăng quá 5%. Số lần xử lý quá 50 mili giây mỗi phút cũng không được tăng.

4. Bạn chọn lưu thì Lumen mới áp dụng, sau khi kiểm tra rằng cài đặt chưa bị thay đổi trong lúc thử. Hoàn tác sẽ khôi phục cả chế độ tự chỉnh RAM. Nếu kết quả thiếu ổn định, Lumen sẽ giải thích vì sao nên giữ cài đặt cũ.

### Ví dụ nghiệm thu tính năng so sánh

Nếu những lúc chậm nhất đã nhanh hơn 12%, 11% và 9% qua ba lần thử, còn mọi thứ khác vẫn như cũ, Lumen sẽ đề nghị lưu cài đặt mới. Nếu game dùng ít hơn 15% RAM nhưng chạy chậm đi 6%, Lumen sẽ khuyên bạn giữ nguyên. Nếu bạn hủy giữa chừng, thế giới, cài đặt và lịch sử chơi vẫn như trước.

</details>

<a id="runtime"></a>

<details>
<summary><strong>Cách client dự kiến chia việc</strong></summary>

## Runtime mục tiêu • Phân công Java, Rust và GPU

**Java giữ trạng thái game.** Lớp kết nối mỏng trên Fabric hoặc NeoForge lấy model tĩnh đã bake, blockstate và tham chiếu atlas sau khi nạp tài nguyên. Nạp lại tài nguyên làm mất hiệu lực mesh cũ. Java tiếp tục xử lý block động, renderer riêng và shader không tương thích. Nếu hai đường vẽ không ghép đúng, trả cả cảnh về renderer gốc.

**Rust tạo mesh theo lô.** Chỉ chuyển các phần chunk đã đổi qua vùng nhớ ngoài heap như MemorySegment. Gắn phiên bản cho tác vụ, bỏ kết quả lỗi thời và chỉ tái sử dụng bộ đệm khi bên đọc đã xong. So Java gốc, Java tối ưu và Rust trên cùng đầu vào, tính cả chi phí truyền và bộ nhớ native.

**GPU lọc hình học khả kiến.** Khi GPU còn dư tải, Vulkan compute lọc đối tượng rồi cấp lệnh vẽ gián tiếp ngay trên GPU, tránh đọc ngược về CPU. Giữ đường CPU nếu đồng bộ tốn hơn phần tiết kiệm, p99 tăng hoặc mất vật thể. Kiểm chứng riêng bộ mod đầy đủ có shader và Vanilla trước khi kích hoạt.

</details>

<details>
<summary><strong>Điều gì xảy ra khi bấm Chơi?</strong></summary>

## Điều gì dễ gặp khi đổi modpack?

Tối nay bạn muốn thử một modpack mới, ngày mai lại chơi tiếp thế giới cũ. Dùng chung thư mục mods có thể để sót JAR không tương thích. Một mức RAM chung cũng bỏ qua chênh lệch bộ nhớ giữa hai môi trường.

| Vấn đề | Cách Lumen xử lý | Cách kiểm chứng |
| --- | --- | --- |
| Đổi loader có thể ảnh hưởng thế giới cũ | Tạo instance từ mẫu, sao chép mod và cấu hình, giữ thế giới ở bản gốc. | So sánh hai thư mục saves trước khi chơi. |
| JVM từ chối tham số | Thử cấu hình đã lưu trực tiếp với Java trước khi vào game. | Chạy **Kiểm tra JVM** và đọc kết quả. |
| Phiên cũ làm sai lệch ước lượng RAM | Lọc theo phiên bản game, phiên bản chính của Java và dấu nhận dạng cấu hình. | [history_filter](src/jvm.rs) |

### Theo dõi một lần khởi chạy trong mã nguồn

1. [`ui/api.ts`](ui/api.ts) — Gửi ID instance, thao tác và ngôn ngữ qua IPC của Tauri.
2. [`src/main.rs`](src/main.rs) — Điều phối yêu cầu và xác định instance.
3. [`src/engine.rs`](src/engine.rs) — Xác định thư viện và tài nguyên, chuẩn bị tham số JVM rồi chạy Java.
4. [`src/jvm.rs`](src/jvm.rs) — Khi bật tự điều chỉnh, phân tích log GC cục bộ để tính mức heap cho lần sau.

</details>

<a id="performance"></a>

<details>
<summary><strong>Cách chọn mức RAM và đo hiệu năng</strong></summary>

## Java và hiệu năng

Để trống Java để tự chọn. Lumen có thể tải runtime Windows x64 còn thiếu từ Mojang theo metadata Prism. Có thể chọn G1 hoặc ZGC. Kiểm tra JVM thử cấu hình đã lưu mà không mở game.

Tự tối ưu tùy chọn theo instance. Java 9+ ghi tối đa ba phiên GC tại máy, hiển thị hai. Java 17+ có từ bốn luồng ưu tiên G1. G1 với Java 25+ thử header gọn. Tắt để dùng lại cấu hình thủ công.

RAM đã đặt là trần heap, không giới hạn toàn tiến trình. Mức đầu xét Vanilla 3 GiB, nửa RAM vật lý và RAM trống trừ 2 GiB. Nhắm tối thiểu 2 GiB khi trần cho phép. Kiểm tra RAM trống với gói lớn.

Chọn log chưa xoay, cùng game, Java chính, loader, tên và kích thước mod, từ 60 giây và 5 mẫu sau GC. Mục tiêu gấp đôi đỉnh sau GC cộng 512 MiB, làm tròn lên 256 MiB. Full GC hoặc P95 trên 25 ms ưu tiên tăng 512 MiB. Giảm theo lịch sử cần hai phiên và tối đa 512 MiB mỗi lần. P95 cần 20 lần dừng.

### Ví dụ tính heap từ ca kiểm thử · [`adaptive_budget`](src/jvm.rs)

Mọi giá trị dưới đây tính bằng MiB. Instance có mod dùng mức trần 4096 ở lần trước, đỉnh bộ nhớ còn dùng sau GC là 2300 và có Full GC. Máy có tổng 20000, còn trống 8000, người dùng giới hạn 8192.

```text
cap      = floor256(min(8192, 20000 / 2, 8000 − 2048)) = 5888 MiB
target   = ceil256(2 × 2300 + 512)                     = 5120 MiB
next     = min(5888, max(5120, 4096 + 512))           = 5120 MiB
```

Lần tiếp theo nhận **5120 MiB**. Nếu chỉ còn trống 4500 MiB, cùng ca kiểm thử cho **2304 MiB**. Mức trần này có thể quá thấp cho modpack. Hãy giải phóng RAM hoặc giảm tải trước khi thử lại.

### Phạm vi của phép đo

Đo 1 triệu phần tử 3 lần bằng Java Instrumentation trên Windows x64, Microsoft OpenJDK 25.0.5.1, G1 và heap 256 MiB. Số liệu tính bằng byte trong thử nghiệm mô phỏng, không dùng để dự đoán FPS.

| Bố trí bộ nhớ | Header thường | Header gọn |
|---|---:|---:|
| Record 2 số nguyên | 28 000 016 | 20 000 016 |
| Record 3 số nguyên | 28 000 016 | 28 000 016 |
| Hai mảng số nguyên | 8 000 056 | 8 000 048 |

Header gọn tiết kiệm **28,6%** với hai số nguyên, còn ba số nguyên tiết kiệm **0%** vì phần căn chỉnh chiếm chỗ vừa giảm. Hai mảng nguyên thủy chỉ dùng khoảng 8 MB ở cả hai chế độ. Cách bố trí dữ liệu có thể tác động lớn hơn cờ JVM. Lumen không viết lại cấu trúc đối tượng của Minecraft.

[`HeapLayout.java`](HeapLayout.java) · [`bench-layout.ps1`](bench-layout.ps1)

Lumen sao lưu options.txt vào lumen-backups trước khi đổi 5 thiết lập đồ họa. Giảm khoảng cách có thể ảnh hưởng tầm nhìn và hoạt động của trang trại. Kiểm tra riêng công tắc shader Iris.

LumenFrames-26.2.jar tùy chọn cần Fabric và Java 25. Công cụ đo khoảng cách giữa các lần runTick trên 256 khung hình, bỏ khoảng trên 2 giây và gửi 8 mẫu mỗi lần gọi JNI. Java tính p99 khi Rust không khả dụng. Chỉ số này không đo thời điểm GPU xuất hình.

So sánh sau khi làm nóng JVM trên cùng thế giới, lộ trình, độ phân giải và tầm nhìn. Ghi trung vị và p99 thời gian khung hình, thời gian dừng GC và đỉnh bộ nhớ tiến trình riêng cho Vanilla và bộ mod có shader. Chưa có kết quả chứng minh mức tăng FPS trong game.

</details>

<a id="tests"></a>

## Ca kiểm thử hồi quy

| Kiểm thử | Đầu vào | Kết quả mong đợi |
| --- | --- | --- |
| [`adaptive_budget`](src/jvm.rs) | Một rồi hai phiên tải nhẹ | 4096 → 4096 → 3584 MiB |
| [`history_filter`](src/jvm.rs) | Lịch sử Java 25, chạy Java 21 | Bỏ qua phiên cũ |
| [`skin_rejects_bad_image`](src/content.rs) | PNG skin không hợp lệ | Từ chối tệp |
| [`qa.mjs`](qa.mjs) | 120 mod mô phỏng | Lần đầu hiển thị dưới 25 dòng |

<a id="build"></a>

## Biên dịch và kiểm tra

Đóng Lumen. Cài Node.js 22.12 trở lên, npm, Edge, Rust stable Windows GNU x64 và MSYS2 UCRT64. Giao diện dùng Tauri 2, React, TypeScript, Tailwind CSS 4 và shadcn/Radix.

```powershell
$env:Path = "C:/msys64/ucrt64/bin;" + $env:Path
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

[Trang web](website/) · [GitHub Releases](https://github.com/thanhnhat23/LumenLauncher/releases) · [Báo lỗi](https://github.com/thanhnhat23/LumenLauncher/issues)

Lumen là launcher độc lập, phi lợi nhuận cho Minecraft Java Edition. Dự án không liên kết với Mojang hoặc Microsoft.
