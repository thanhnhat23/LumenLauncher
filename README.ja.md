<p align="center"><img src="icons/lumen.svg" width="84" height="84" alt="Lumen"></p>
<h1 align="center">Lumen Launcher</h1>
<p align="center">Lumen は Windows 用の Minecraft Java Edition ランチャーです。バニラと MOD 環境を分け、互換性のある Java を選び、各環境の GC 履歴に応じてヒープを調整できます。</p>
<p align="center"><strong>Windows x64</strong> &nbsp; · &nbsp; Rust &nbsp; · &nbsp; Tauri 2 &nbsp; · &nbsp; React &nbsp; · &nbsp; v0.8.1</p>
<p align="center"><a href="README.md">English</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.vi.md">Tiếng Việt</a></p>
<p align="center"><a href="#build"><strong>ソースからビルド</strong></a> &nbsp; · &nbsp; <a href="#performance">Javaとパフォーマンス</a> &nbsp; · &nbsp; <a href="#tests">回帰テスト</a></p>

![Lumen Launcher](website/launcher-start.png)

## 環境を切り替えると何が起きるか

新しいパックを試した翌日に元のワールドで遊ぶとします。MOD フォルダーを共有すると非互換の JAR が残り、共通のヒープ上限では環境ごとのメモリ需要の違いも扱えません。

| 課題 | Lumen の対応 | 確認方法 |
| --- | --- | --- |
| ローダー更新が既存のセーブに影響する | テンプレートから別環境を作成し、設定と MOD だけを引き継ぎます。 | 起動前に両方の saves を比較します。 |
| JVM がオプションを拒否する | ゲーム起動前に保存済みの設定で Java を検査します。 | JVM 検査の結果を確認します。 |
| 古い履歴でヒープを誤算する | ゲーム版、Java のメジャー版、構成の識別値で履歴を絞ります。 | [history_filter](src/jvm.rs) |

| 環境作成 | ログ表示 |
| :---: | :---: |
| ![環境作成](website/launcher-wizard.png) | ![ログ表示](website/launcher-log.png) |

## Rust を選んだ理由と Java のメモリ消費

**ランチャーは Rust で動きます。** ライブラリ解決、マニフェスト読み込み、ハッシュ計算、起動には寿命の異なるリソースが必要です。Rust は所有者のスコープが終わるとファイルやバッファーを解放できます。Tauri が WebView2 の画面と接続します。Java 起動後はゲームを続けたままランチャーを終了し、画面のリソースを解放できます。

**Minecraft は JVM 上で動きます。** Java MOD の互換性を維持できます。小さなオブジェクトの配列には参照、ヘッダー、整列用の領域が必要です。割り当てが多いと GC が増え、平均 FPS が高くても描画中の停止でフレームが遅れます。GPU 負荷やチャンク生成でも似た症状が出るため、GC の停止とフレーム時間を照合します。

### 起動処理をコードで追う

1. [`ui/api.ts`](ui/api.ts) — インスタンス ID、操作、言語を Tauri IPC で送信します。
2. [`src/main.rs`](src/main.rs) — 要求を振り分け、対象の環境を特定します。
3. [`src/engine.rs`](src/engine.rs) — ライブラリとアセットを解決し、JVM 引数を用意して Java を起動します。
4. [`src/jvm.rs`](src/jvm.rs) — 自動調整時はローカル GC ログを解析して次の起動に反映します。

## はじめに

> **[ソースからビルド](#build)** → `dist/Lumen.exe`

専用フォルダーにZIPを展開し、WebView2Loader.dllをLumen.exeの隣に置いて起動します。Edge WebView2 Runtimeとcurl.exeが必要です。MinecraftとJavaは別途必要です。ワールドをバックアップし、複数のランチャーから同時に編集しないでください。

既定は英語です。上部で英語、日本語、韓国語、ベトナム語を選択できます。画面を再読み込みするので先に編集内容を保存してください。サイトの設定は別です。未翻訳の項目は英語で表示します。

新規ライブラリは %APPDATA%/LumenLauncher を使用します。未作成の場合は既存のPrismLauncherライブラリをそのまま使えます。LUMEN_ROOTで指定し、従来のLUMEN_PRISM_ROOTも使えます。mmc-pack.jsonとPrismのバージョン、ローダー、Java情報に対応します。

Ctrl+Nで新規作成、Ctrl+Lでログ、Escで閉じます。ログ追跡や現在のセッションで起動したゲームの停止には「起動時にLumenを閉じる」をオフにします。既定ではメニュー表示前、Java起動時に終了します。

<details>
<summary><strong>アカウントとスキン</strong></summary>

アカウントでローカル用または対応サーバー用のオフラインプロフィールを選択。データを維持するには旧UUIDを使います。accounts.jsonのオフライン名とUUIDを読み、選択した設定を %LOCALAPPDATA%/LumenLauncher/profiles.json に保存します。未選択時は別フォルダーでデモを起動します。

Microsoft認証には公開アプリID、個人アカウント、デバイス認証とMinecraft Services権限が必要です。Microsoft側でアプリを確認し、パスワードやシークレットはLumenに入力しないでください。終了時か期限切れでセッションが終了します。ログアウトしてもゲームは続きます。--accessTokenを含むコマンドを共有しないでください。

64×64または64×32のPNG（1 MiB以内）または転送のないHTTPS画像を選択。`config/offlineskins/<name>.png`に保存し.bakでバックアップします。Fabric 26.2のOfflineSkinsにはLoader 0.19.3以上とFabric API 0.152.0+26.2が必要です。ゲーム内で /offlineskins list を実行。ローカル専用です。

</details>

<details>
<summary><strong>ライブラリとコンテンツ</strong></summary>

正式版、スナップショット、実験版、ベータ、アルファと対応ローダーを選択。起動時、1時間ごと、再接続時にmeta.prismlauncher.orgを確認します。キャッシュも利用可能です。導入済みの版は自動更新しません。設定はlumen.jsonに保存。

ATLauncher、FTB、Technicのパックを新規導入。版、容量、ファイルを確認し、必要ならダイアログで中止。テンプレートはModと設定のみ複製。「探す」でModrinthやCurseForgeの詳細、画像、ライセンス、版と依存関係を確認。直接APIを使うにはLUMEN_CURSEFORGE_API_KEYを非公開で設定して再起動します。

信頼できるPrism ZIPかMRPACKを取り込みます。MRPACKはModrinth CDNのみ、任意ファイルは除外。依存関係を確認し、変更前にワールドをバックアップ。版を戻しても設定だけが復元されます。保管したインスタンスは復元可能です。Lumen/exportsのZIPに個人情報が含まれることがあります。

編集前にゲームを閉じます。名前、ID、ファイルで検索し、SHA-256と重複を確認。更新確認ではSHA-512、ローダーとゲーム版をModrinthに送信。差し替え前に確認してください。旧ファイルと非表示ZIPには.disabledが付きます。復元後にゲームで選択します。

ログ、メモ、固定、グループ、ブックマークは %LOCALAPPDATA%/LumenLauncher に保存。mclo.gsへの共有前に個人情報を削除してください。リンクを知る人は誰でも閲覧できます。

26.2のVanilla、Fabric 0.20.1、Quilt 0.31.0-beta.9、Forge 65.1.10、NeoForge 26.2.0.95でライブラリを確認。プレイの保証はありません。旧版はPrismが必要な場合があります。FTBアプリ直接取込、起動スクリプト、プロキシ、パック上書き更新、制限付き取得、CurseForge ZIPは未対応。

</details>

<a id="performance"></a>

## Javaとパフォーマンス

Javaのパスを空欄にすると自動選択します。Prism情報を使いMojangからWindows x64ランタイムを取得できます。必要ならG1かZGCを指定。「JVMを確認」でゲームを開かず設定を試せます。

インスタンスごとに自動調整を有効にできます。Java 9以上でGCを最大3回分記録し2回分表示。Java 17以上で4スレッド以上ならG1を優先。Java 25以上のG1では圧縮ヘッダーを確認。オフで手動設定に戻ります。

RAM設定はヒープ上限です。初期目標はVanillaで3 GiB、物理RAMの半分、空きから2 GiBを引いた値を考慮。上限内で最低2 GiBを目指します。大型パックでは空き容量を確認してください。

同じゲーム、Javaメジャー版、ローダー、Mod名とサイズで未ローテーションの60秒以上、GC後5件以上の記録を使用。GC後の最大値の2倍に512 MiBを加え256 MiB単位で切り上げ。Full GCかP95が25 ms超なら512 MiB増加を優先。削減には2回分必要で1回最大512 MiB。P95には20回以上必要。

### ヒープテストの計算例 · [`adaptive_budget`](src/jvm.rs)

単位はすべて MiB です。MOD 環境の前回上限は 4096、GC 後の最大使用量は 2300 で Full GC が発生しました。総量 20000、空き 8000、ユーザー上限 8192 とします。

```text
cap      = floor256(min(8192, 20000 / 2, 8000 − 2048)) = 5888 MiB
target   = ceil256(2 × 2300 + 512)                     = 5120 MiB
next     = min(5888, max(5120, 4096 + 512))           = 5120 MiB
```

次の上限は **5120 MiB** です。空きが 4500 MiB の場合は **2304 MiB** です。パックに不足する場合はメモリを空けるか負荷を減らしてください。

### ベンチマークの測定範囲

Windows x64、Microsoft OpenJDK 25.0.5.1、G1、ヒープ 256 MiB で Java Instrumentation を使い 100 万件を 3 回測定しました。単位はバイトです。ゲームの FPS は推定できません。

| メモリ配置 | 通常ヘッダー | 圧縮ヘッダー |
|---|---:|---:|
| 整数 2 個のレコード | 28 000 016 | 20 000 016 |
| 整数 3 個のレコード | 28 000 016 | 28 000 016 |
| 整数配列 2 本 | 8 000 056 | 8 000 048 |

整数 2 個では **28.6%** 削減できましたが、3 個では整列のため **0%** でした。プリミティブ配列 2 本はどちらも約 8 MB です。データ配置は JVM オプションより大きく影響する場合があります。Lumen は Minecraft のオブジェクトを書き換えません。

[`HeapLayout.java`](HeapLayout.java) · [`bench-layout.ps1`](bench-layout.ps1)

Lumen は描画設定 5 項目を変更する前に options.txt を lumen-backups に保存します。距離を短くすると視界や農場の稼働範囲が変わります。Iris のシェーダー設定も確認してください。

任意の LumenFrames-26.2.jar には Fabric と Java 25 が必要です。256 フレームの runTick 間隔から 2 秒超を除き、JNI に 8 件ずつ送ります。Rust が使えない場合は Java で p99 を計算します。GPU の表示時刻は測定しません。

同じワールド、経路、解像度、描画距離でウォームアップ後に比較します。フレーム時間の中央値と p99、GC 停止、プロセスの最大メモリをバニラとシェーダー環境で別々に記録します。ゲーム内 FPS の向上は未確認です。

<a id="tests"></a>

## 回帰テスト

| テスト | 入力 | 期待結果 |
| --- | --- | --- |
| [`adaptive_budget`](src/jvm.rs) | 軽負荷の履歴が 1 回から 2 回に増加 | 4096 → 4096 → 3584 MiB |
| [`history_filter`](src/jvm.rs) | Java 25 の履歴で Java 21 を起動 | 履歴を除外 |
| [`skin_rejects_bad_image`](src/content.rs) | 無効なスキン PNG | ファイルを拒否 |
| [`qa.mjs`](qa.mjs) | 模擬 MOD 120 件 | 初期描画は 25 行未満 |

<a id="build"></a>

## ビルドと検証

Lumen を閉じて Node.js 22.12 以上、npm、Edge、Windows GNU x64 用の安定版 Rust、MSYS2 UCRT64 をインストールします。UI は Tauri 2、React、TypeScript、Tailwind CSS 4、shadcn/Radix を使用します。

```powershell
$env:Path = "C:/msys64/ucrt64/bin;" + $env:Path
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

## 研究案 • チャンクのネイティブ処理

計測でメッシュ生成が CPU のボトルネックと分かった場合、変更したセクションを共有バッファーにまとめて Rust に渡す案です。CPU 時間の削減とコピー、同期、GPU 転送のコストを比較します。特殊モデルやシェーダー用に Java 描画を残します。現在は設計段階です。

## 参考資料

[Prism Launcher](https://prismlauncher.org/) · [CustomPage](https://github.com/PrismLauncher/PrismLauncher/blob/40dc36e340238f6966c5f343d2ecd05712079fbc/launcher/ui/pages/modplatform/CustomPage.cpp) · [ForgeWrapper](https://github.com/PrismLauncher/ForgeWrapper) · [Modrinth](https://modrinth.com/app) · [Modrinth API](https://docs.modrinth.com/api/) · [GDLauncher](https://gdlauncher.com/) · [CurseForge Console](https://support.curseforge.com/support/solutions/articles/9000208346-about-the-curseforge-api-and-how-to-apply-for-a-key) · [shadcn/ui](https://ui.shadcn.com/)

[ウェブサイト](website/) · [GitHub Releases](https://github.com/thanhnhat23/LumenLauncher/releases) · [問題報告](https://github.com/thanhnhat23/LumenLauncher/issues)

LumenはMinecraft Java版向けの独立した非営利ランチャーです。MojangやMicrosoftとは関係ありません。
