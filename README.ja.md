<p align="center"><img src="icons/lumen.svg" width="84" height="84" alt="Lumen"></p>
<h1 align="center">Lumen Launcher + Client</h1>
<p align="center">Lumen は Windows で Minecraft Java Edition を起動し、遊び方ごとにワールド、MOD、設定を分けて管理できるアプリです。</p>
<p align="center"><strong>目指すのは、景色の美しさを保ったまま、あなたの PC で滑らかに遊べる設定を見つけることです。</strong></p>
<p align="center"><a href="README.md">English</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.vi.md">Tiếng Việt</a></p>
<p align="center"><a href="#start">はじめに</a> &nbsp; · &nbsp; <a href="#compare">他の選択肢との比較</a> &nbsp; · &nbsp; <a href="#engineering">開発者向け</a></p>

![Lumen Launcher](website/launcher-start.png)

## 120 FPS でもカクつくのはなぜ？

村の方を向いた瞬間、画面が一瞬止まり、次の瞬間に視点が飛びます。それでも表示は 120 FPS。なぜでしょうか。

FPS は 1 秒間に表示する画像の枚数です。一定の 120 FPS なら約 8 ミリ秒ごとに画面が更新されます。たった 1 枚でも 80 ミリ秒かかると、ほかが速くても止まったように感じます。

## PC のメモリに余裕があれば、Minecraft にもっと割り当てるべき？

Java がメモリを空けるために何度も止まる場合は、増やすと改善するかもしれません。影の描画で GPU が忙しい場合は効果が小さいでしょう。設定を保存する前に、次の方法で試せるようにする計画です。

1. **目的を選びます。** カクつきを減らしたい日もあれば、通話用にメモリを残したい日もあります。
2. **設定した上限の範囲で 4 GB と 6 GB を試します。** ワールドのコピーで同じ景色を繰り返し表示します。元のセーブはそのままで、いつでも中止できます。
3. **結果を見て決めます。** 6 GB で繰り返し改善したら、この環境だけに保存できます。差がはっきりしなければ 4 GB のままにします。保存後も元に戻せます。

### 予備測定で分かったこと

以前の測定では、同じメモリ上限でも 2 回目は **約 0.5 GB** 節約できました。一方で、処理に長くかかった回数は 1 回から 3 回に増えました。メモリが空いても遊びにくくなっては困ります。設定を勧める前に再測定が必要です。

<details>
<summary><strong>2 回の測定の詳細</strong></summary>

| 測定 | クライアントループ/秒 | ゲームのメモリ使用量 | 50 ms 超の回数 |
| --- | ---: | ---: | ---: |
| 1 回目 | 249.54 | 1949 MiB | 1 |
| 2 回目 | 276.70 | 1474 MiB | 3 |

上限はどちらも 4 GiB でした。1 秒あたりの処理回数と 50 ミリ秒を超えた回数を数えました。実際に画面に表示された枚数とは異なる場合があります。

</details>

## 今できること

- **MOD ありでも、なしでも。** 通常の環境と MOD 入りの環境を分けて、ファイルを移動せずに切り替えられます。
- **MOD を探して管理。** パックを探し、重複ファイルを確認し、起動に失敗したらゲームの記録を読めます。
- **Java の選択とメモリ調整を任せる。** 環境ごとに自動調整を有効にすると、過去のプレイ記録を使います。比較機能と専用クライアントは計画段階です。

| 環境作成 | ログ表示 |
| :---: | :---: |
| ![環境作成](website/launcher-wizard.png) | ![ログ表示](website/launcher-log.png) |

## Java のゲームに Rust を使う理由

ランチャーは遊ぶ前に開くアプリで、クライアントは PC 上で動くゲーム本体です。Lumen は Rust でファイルを準備してゲームを起動します。起動後はランチャーを閉じてメモリを空けられます。Minecraft と MOD は引き続き Java で動きます。

Java のままでもデータの持ち方を変えるとメモリを節約できます。下の例では同じ情報を約 28 MB から約 8 MB に減らせました。

まず時間のかかる処理を特定します。地形の描画準備が遅ければその部分に Rust を試し、GPU に余力があれば何が見えるかの判定を任せます。遅くなる場合や見た目が変わる場合は元の方法に戻す計画です。

<a id="compare"></a>

## 他の選択肢との比較

| | 各アプリでできること | Lumen が目指すこと |
| --- | --- | --- |
| [Horizon](https://github.com/horizon-rust/horizon/blob/main/docs/native-client.md) | Rust で作られた Minecraft で描画設定を比較する。 | Java 版の MOD を使い続けながら一部の処理だけ Rust を試し、表示が崩れたら元に戻す。 |
| [Prism Launcher](https://prismlauncher.org/) | MOD や設定の違う環境を複数管理する。 | 環境ごとにメモリ上限の変更を試し、必要なら元に戻す。 |
| [Modrinth App](https://modrinth.com/app) | MOD パックを探し、作って共有する。 | 入手先が違うパックでも同じ手順で遅さを調べる。 |
| [Lunar Client](https://www.lunarclient.com/features) | 内蔵 MOD と自動更新を利用する。 | 元のゲームから始めて、どの変更が有効かを 1 つずつ試す。 |

<a id="start"></a>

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

---

<a id="engineering"></a>

## 開発者向け

<details>
<summary><strong>Java と Rust の比較データ</strong></summary>

## Java から Rust に移すと何が変わるか

サーバーの書き換えでリソースを 90% 削減できたとしても、言語、データ配置、アルゴリズムを同時に変えた場合、何が効いたのでしょうか。サーバーでは 1 台に多くのプロセスを収容するとコストが下がります。プレイヤーは 1 フレームの遅れにも気づきます。評価基準は異なります。

整数 2 個の組を 100 万件格納した Java 実験では、レコードから 2 本のプリミティブ配列に変えるだけで 28,000,016 バイトから 8,000,056 バイトに減りました。Rust で要素 8 バイト、管理部 24 バイト、余剰容量なしなら計算上 8,000,024 バイトです。差の 32 バイトにアロケーターの管理費は含みません。ネイティブ化の前に Java の配置を改善して比較します。

## Rust を選んだ理由と Java のメモリ消費

**ランチャーは Rust で動きます。** ライブラリ解決、マニフェスト読み込み、ハッシュ計算、起動には寿命の異なるリソースが必要です。Rust は所有者のスコープが終わるとファイルやバッファーを解放できます。Tauri が WebView2 の画面と接続します。Java 起動後はゲームを続けたままランチャーを終了し、画面のリソースを解放できます。

**Minecraft は JVM 上で動きます。** Java MOD の互換性を維持できます。小さなオブジェクトの配列には参照、ヘッダー、整列用の領域が必要です。割り当てが多いと GC が増え、平均 FPS が高くても描画中の停止でフレームが遅れます。GPU 負荷やチャンク生成でも似た症状が出るため、GC の停止とフレーム時間を照合します。

</details>

<a id="spec"></a>

<details>
<summary><strong>比較機能の設計</strong></summary>

## V1 仕様 • JVM 設定を 1 項目だけ比較

普段の設定から始め、メモリ上限か Java が各オブジェクトの管理に使う領域のどちらかだけを変更します。普段のプレイで測定が始まることはありません。

1. **シーンを隔離。** V1 は Windows x64、バニラ 26.2、Java 25 が対象です。MOD、エージェント、シェーダー、LumenFrames は使いません。毎回同じ静止シーンのコピーを復元し、視点、天候、画質、GC などを固定します。測定ログは自動調整から除外します。

2. 毎回ゲームを起動し直し、ワールドが表示されてから 60 秒待ちます。F3 + L で 10 秒ずつ 3 回記録します。先に試す設定を交互に変えながら 3 組を比較します。別のウィンドウへの切り替え、記録の重複、メモリ記録の 10% 超の欠損があれば再測定します。

3. **判定。** 選んだ指標（処理時間 p99 またはメモリ使用量）の改善率の中央値が 10% 以上、3 組中 2 組以上で改善が必要です。処理速度低下は 3% 以内、p99 とメモリ使用量の増加は 5% 以内とし、50 ms 超の頻度増加は認めません。これは提案段階の基準です。

4. 設定が変わっていないことを確認し、希望した場合のみ保存します。元に戻すと自動調整も復元します。結果が安定しない場合は、設定を維持した理由を示します。

### 比較機能の受け入れ例

他の指標が同じで p99 が 12%、11%、9% 改善 → 新しい設定を提案。メモリが 15% 減っても処理速度が 6% 低下 → 元の設定を維持。中止 → ワールド、設定、GC 履歴を保持。

</details>

<a id="runtime"></a>

<details>
<summary><strong>クライアントの処理分担</strong></summary>

## ランタイム設計 • Java、Rust、GPU の分担

**Java がゲーム状態を管理。** Fabric または NeoForge の薄い連携層が読み込み後の静的モデル、ブロック状態、アトラス参照を取得します。再読込で古いメッシュを無効化します。独自描画、アニメーション、非互換シェーダーは Java に残し、合成できない場合はシーン全体を元の描画に戻します。

**Rust がメッシュを一括生成。** 変更したセクションだけを MemorySegment などのヒープ外領域で渡します。世代で古い結果を破棄し、利用終了後に領域を再利用します。同じ入力で Java、最適化した Java、Rust を転送コストとネイティブメモリ込みで比較します。

**GPU が可視判定。** GPU に余力があれば Vulkan compute で候補を絞り、CPU に読み戻さず間接描画します。同期負荷が大きい場合、p99 悪化や描画欠落時は CPU を使います。有効化前にシェーダー付きの全 MOD 構成をバニラとは別に検証します。

</details>

<details>
<summary><strong>プレイを押すと何が起こる？</strong></summary>

## 環境を切り替えると何が起きるか

新しいパックを試した翌日に元のワールドで遊ぶとします。MOD フォルダーを共有すると非互換の JAR が残り、共通のヒープ上限では環境ごとのメモリ需要の違いも扱えません。

| 課題 | Lumen の対応 | 確認方法 |
| --- | --- | --- |
| ローダー更新が既存のセーブに影響する | テンプレートから別環境を作成し、設定と MOD だけを引き継ぎます。 | 起動前に両方の saves を比較します。 |
| JVM がオプションを拒否する | ゲーム起動前に保存済みの設定で Java を検査します。 | JVM 検査の結果を確認します。 |
| 古い履歴でヒープを誤算する | ゲーム版、Java のメジャー版、構成の識別値で履歴を絞ります。 | [history_filter](src/jvm.rs) |

### 起動処理をコードで追う

1. [`ui/api.ts`](ui/api.ts) — インスタンス ID、操作、言語を Tauri IPC で送信します。
2. [`src/main.rs`](src/main.rs) — 要求を振り分け、対象の環境を特定します。
3. [`src/engine.rs`](src/engine.rs) — ライブラリとアセットを解決し、JVM 引数を用意して Java を起動します。
4. [`src/jvm.rs`](src/jvm.rs) — 自動調整時はローカル GC ログを解析して次の起動に反映します。

</details>

<a id="performance"></a>

<details>
<summary><strong>メモリ設定と測定値</strong></summary>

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

</details>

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

## 参考資料

[Prism Launcher](https://prismlauncher.org/) · [CustomPage](https://github.com/PrismLauncher/PrismLauncher/blob/40dc36e340238f6966c5f343d2ecd05712079fbc/launcher/ui/pages/modplatform/CustomPage.cpp) · [ForgeWrapper](https://github.com/PrismLauncher/ForgeWrapper) · [Modrinth](https://modrinth.com/app) · [Modrinth API](https://docs.modrinth.com/api/) · [GDLauncher](https://gdlauncher.com/) · [CurseForge Console](https://support.curseforge.com/support/solutions/articles/9000208346-about-the-curseforge-api-and-how-to-apply-for-a-key) · [shadcn/ui](https://ui.shadcn.com/)

[ウェブサイト](website/) · [GitHub Releases](https://github.com/thanhnhat23/LumenLauncher/releases) · [問題報告](https://github.com/thanhnhat23/LumenLauncher/issues)

LumenはMinecraft Java版向けの独立した非営利ランチャーです。MojangやMicrosoftとは関係ありません。
