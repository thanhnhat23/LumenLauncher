# Lumen Launcher 0.8.1 · Windows x64

[English](README.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Tiếng Việt](README.vi.md)

[ウェブサイト](website/) · [GitHub Releases](https://github.com/thanhnhat23/LumenLauncher/releases) · [問題報告](https://github.com/thanhnhat23/LumenLauncher/issues)

LumenはMinecraft Java版向けの独立した非営利ランチャーです。MojangやMicrosoftとは関係ありません。

## はじめに

専用フォルダーにZIPを展開し、WebView2Loader.dllをLumen.exeの隣に置いて起動します。Edge WebView2 Runtimeとcurl.exeが必要です。MinecraftとJavaは別途必要です。ワールドをバックアップし、複数のランチャーから同時に編集しないでください。

既定は英語です。上部で英語、日本語、韓国語、ベトナム語を選択できます。画面を再読み込みするので先に編集内容を保存してください。サイトの設定は別です。未翻訳の項目は英語で表示します。

新規ライブラリは %APPDATA%/LumenLauncher を使用します。未作成の場合は既存のPrismLauncherライブラリをそのまま使えます。LUMEN_ROOTで指定し、従来のLUMEN_PRISM_ROOTも使えます。mmc-pack.jsonとPrismのバージョン、ローダー、Java情報に対応します。

Ctrl+Nで新規作成、Ctrl+Lでログ、Escで閉じます。ログ追跡や現在のセッションで起動したゲームの停止には「起動時にLumenを閉じる」をオフにします。既定ではメニュー表示前、Java起動時に終了します。

## アカウントとスキン

アカウントでローカル用または対応サーバー用のオフラインプロフィールを選択。データを維持するには旧UUIDを使います。accounts.jsonのオフライン名とUUIDを読み、選択した設定を %LOCALAPPDATA%/LumenLauncher/profiles.json に保存します。未選択時は別フォルダーでデモを起動します。

Microsoft認証には公開アプリID、個人アカウント、デバイス認証とMinecraft Services権限が必要です。Microsoft側でアプリを確認し、パスワードやシークレットはLumenに入力しないでください。終了時か期限切れでセッションが終了します。ログアウトしてもゲームは続きます。--accessTokenを含むコマンドを共有しないでください。

64×64または64×32のPNG（1 MiB以内）または転送のないHTTPS画像を選択。`config/offlineskins/<name>.png`に保存し.bakでバックアップします。Fabric 26.2のOfflineSkinsにはLoader 0.19.3以上とFabric API 0.152.0+26.2が必要です。ゲーム内で /offlineskins list を実行。ローカル専用です。

## ライブラリとコンテンツ

正式版、スナップショット、実験版、ベータ、アルファと対応ローダーを選択。起動時、1時間ごと、再接続時にmeta.prismlauncher.orgを確認します。キャッシュも利用可能です。導入済みの版は自動更新しません。設定はlumen.jsonに保存。

ATLauncher、FTB、Technicのパックを新規導入。版、容量、ファイルを確認し、必要ならダイアログで中止。テンプレートはModと設定のみ複製。「探す」でModrinthやCurseForgeの詳細、画像、ライセンス、版と依存関係を確認。直接APIを使うにはLUMEN_CURSEFORGE_API_KEYを非公開で設定して再起動します。

信頼できるPrism ZIPかMRPACKを取り込みます。MRPACKはModrinth CDNのみ、任意ファイルは除外。依存関係を確認し、変更前にワールドをバックアップ。版を戻しても設定だけが復元されます。保管したインスタンスは復元可能です。Lumen/exportsのZIPに個人情報が含まれることがあります。

編集前にゲームを閉じます。名前、ID、ファイルで検索し、SHA-256と重複を確認。更新確認ではSHA-512、ローダーとゲーム版をModrinthに送信。差し替え前に確認してください。旧ファイルと非表示ZIPには.disabledが付きます。復元後にゲームで選択します。

ログ、メモ、固定、グループ、ブックマークは %LOCALAPPDATA%/LumenLauncher に保存。mclo.gsへの共有前に個人情報を削除してください。リンクを知る人は誰でも閲覧できます。

26.2のVanilla、Fabric 0.20.1、Quilt 0.31.0-beta.9、Forge 65.1.10、NeoForge 26.2.0.95でライブラリを確認。プレイの保証はありません。旧版はPrismが必要な場合があります。FTBアプリ直接取込、起動スクリプト、プロキシ、パック上書き更新、制限付き取得、CurseForge ZIPは未対応。

## Javaとパフォーマンス

Javaのパスを空欄にすると自動選択します。Prism情報を使いMojangからWindows x64ランタイムを取得できます。必要ならG1かZGCを指定。「JVMを確認」でゲームを開かず設定を試せます。

インスタンスごとに自動調整を有効にできます。Java 9以上でGCを最大3回分記録し2回分表示。Java 17以上で4スレッド以上ならG1を優先。Java 25以上のG1では圧縮ヘッダーを確認。オフで手動設定に戻ります。

RAM設定はヒープ上限です。初期目標はVanillaで3 GiB、物理RAMの半分、空きから2 GiBを引いた値を考慮。上限内で最低2 GiBを目指します。大型パックでは空き容量を確認してください。

同じゲーム、Javaメジャー版、ローダー、Mod名とサイズで未ローテーションの60秒以上、GC後5件以上の記録を使用。GC後の最大値の2倍に512 MiBを加え256 MiB単位で切り上げ。Full GCかP95が25 ms超なら512 MiB増加を優先。削減には2回分必要で1回最大512 MiB。P95には20回以上必要。

Lumen は描画設定 5 項目を変更する前に options.txt を lumen-backups に保存します。距離を短くすると視界や農場の稼働範囲が変わります。Iris のシェーダー設定も確認してください。

任意の LumenFrames-26.2.jar には Fabric と Java 25 が必要です。256 フレームの runTick 間隔から 2 秒超を除き、JNI に 8 件ずつ送ります。Rust が使えない場合は Java で p99 を計算します。GPU の表示時刻は測定しません。

Windows x64、Microsoft OpenJDK 25.0.5.1、G1、ヒープ 256 MiB で Java Instrumentation を使い 100 万件を 3 回測定しました。単位はバイトです。ゲームの FPS は推定できません。

| メモリ配置 | 通常ヘッダー | 圧縮ヘッダー |
|---|---:|---:|
| 整数 2 個のレコード | 28 000 016 | 20 000 016 |
| 整数 3 個のレコード | 28 000 016 | 28 000 016 |
| 整数配列 2 本 | 8 000 056 | 8 000 048 |

## ビルドと検証

Lumen を閉じて Node.js 22.12 以上、npm、Edge、Windows GNU x64 用の安定版 Rust、MSYS2 UCRT64 をインストールします。UI は Tauri 2、React、TypeScript、Tailwind CSS 4、shadcn/Radix を使用します。

```powershell
npm.cmd ci
npm.cmd run build
npm.cmd test
cargo test --release --locked -j 4
./build.ps1
```

以下のパスを環境に合わせてください。オンラインテストには接続が必要です。-WithMeter の要件は client/build.ps1 にあります。ビルド言語は LUMEN_LANG で en、ja、ko、vi を指定します。

```powershell
$env:Path = "C:/msys64/ucrt64/bin;" + $env:Path
$env:LUMEN_TEST_JAVA = "C:/jdk-25/bin/java.exe"
cargo test --release --locked -j 4 -- --include-ignored
./build.ps1 -WithMeter
./bench-layout.ps1 -JdkHome "C:/jdk-25"
./dist/Lumen.exe --check
./dist/Lumen.exe --play 26.1.1
```

--check は check.txt に書き込みます。--play にはインスタンス ID を指定します。

英語を基準に、同じ変更で日本語、韓国語、ベトナム語も更新します。locales/ui、locales/rust、website/i18n.js、ビルドメッセージ、README 4 言語を同期してください。

## 参考資料

[Prism Launcher](https://prismlauncher.org/) · [CustomPage](https://github.com/PrismLauncher/PrismLauncher/blob/40dc36e340238f6966c5f343d2ecd05712079fbc/launcher/ui/pages/modplatform/CustomPage.cpp) · [ForgeWrapper](https://github.com/PrismLauncher/ForgeWrapper) · [Modrinth](https://modrinth.com/app) · [Modrinth API](https://docs.modrinth.com/api/) · [GDLauncher](https://gdlauncher.com/) · [CurseForge Console](https://support.curseforge.com/support/solutions/articles/9000208346-about-the-curseforge-api-and-how-to-apply-for-a-key) · [shadcn/ui](https://ui.shadcn.com/)
