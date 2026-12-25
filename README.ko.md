<p align="center"><img src="icons/lumen.svg" width="84" height="84" alt="Lumen"></p>
<h1 align="center">Lumen Launcher</h1>
<p align="center">Lumen은 Windows용 Minecraft Java Edition 런처입니다. 바닐라와 모드 환경을 분리하고 호환되는 Java를 선택하며 각 인스턴스의 GC 기록으로 힙을 조정합니다.</p>
<p align="center"><strong>Windows x64</strong> &nbsp; · &nbsp; Rust &nbsp; · &nbsp; Tauri 2 &nbsp; · &nbsp; React &nbsp; · &nbsp; v0.8.1</p>
<p align="center"><a href="README.md">English</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.vi.md">Tiếng Việt</a></p>
<p align="center"><a href="#build"><strong>소스에서 빌드</strong></a> &nbsp; · &nbsp; <a href="#performance">Java 및 성능</a> &nbsp; · &nbsp; <a href="#tests">회귀 테스트</a></p>

![Lumen Launcher](website/launcher-start.png)

## 모드팩을 바꿀 때 생기는 문제

오늘 새 팩을 시험하고 내일 기존 월드로 돌아간다고 해 보세요. 모드 폴더를 공유하면 호환되지 않는 JAR이 남을 수 있습니다. 힙 상한을 하나로 고정하면 두 환경의 메모리 수요 차이도 반영할 수 없습니다.

| 문제 | Lumen의 처리 방식 | 확인 방법 |
| --- | --- | --- |
| 로더 업데이트가 기존 저장 파일에 영향을 줌 | 템플릿에서 설정과 모드를 복사하고 저장 파일은 원래 환경에 둡니다. | 실행 전에 두 saves 폴더를 비교합니다. |
| 선택한 JVM이 옵션을 거부함 | 저장된 설정으로 게임 시작 전에 Java를 검사합니다. | JVM 검사 결과를 확인합니다. |
| 이전 세션이 힙 추정치를 왜곡함 | 게임 버전, Java 주 버전과 프로필 식별값으로 기록을 거릅니다. | [history_filter](src/jvm.rs) |

| 인스턴스 생성 | 로그 보기 |
| :---: | :---: |
| ![인스턴스 생성](website/launcher-wizard.png) | ![로그 보기](website/launcher-log.png) |

## Rust를 선택한 이유와 Java 메모리 사용처

**런처는 Rust로 동작합니다.** 라이브러리 확인, 매니페스트 읽기, 파일 해시 계산과 프로세스 실행에 필요한 자원의 수명은 서로 다릅니다. Rust에서는 소유자의 범위가 끝날 때 파일 핸들과 버퍼를 해제할 수 있습니다. Tauri가 WebView2 화면과 연결합니다. Java 실행 후 런처를 종료하면 게임은 계속 실행되고 UI 자원은 해제됩니다.

**Minecraft는 JVM에서 실행됩니다.** Java 모드 생태계와의 호환성을 유지합니다. 작은 객체의 배열에는 참조, 헤더, 정렬 공간이 필요합니다. 할당이 잦으면 GC가 늘어나고 평균 FPS가 높아도 렌더링 도중 일시 정지로 프레임이 늦어질 수 있습니다. GPU 부하와 청크 생성도 비슷한 현상을 일으키므로 GC 중단 시점과 프레임 시간을 비교하세요.

### 코드로 살펴보는 실행 과정

1. [`ui/api.ts`](ui/api.ts) — Tauri IPC로 인스턴스 ID, 작업과 언어를 보냅니다.
2. [`src/main.rs`](src/main.rs) — 요청을 분배하고 대상 인스턴스를 찾습니다.
3. [`src/engine.rs`](src/engine.rs) — 라이브러리와 에셋을 확인하고 JVM 인수를 준비해 Java를 실행합니다.
4. [`src/jvm.rs`](src/jvm.rs) — 자동 조정이 켜져 있으면 로컬 GC 로그를 분석해 다음 실행에 반영합니다.

## 시작하기

> **[소스에서 빌드](#build)** → `dist/Lumen.exe`

ZIP을 별도 폴더에 풀고 WebView2Loader.dll을 Lumen.exe 옆에 두고 실행하세요. Edge WebView2 Runtime과 curl.exe가 필요합니다. Minecraft와 Java는 포함되지 않습니다. 월드를 백업하고 두 런처에서 동시에 편집하지 마세요.

기본 언어는 영어입니다. 상단에서 영어, 일본어, 한국어, 베트남어를 선택하세요. 화면이 새로 고쳐지므로 먼저 저장하세요. 웹사이트 설정은 별도입니다. 누락된 번역에는 영어가 표시됩니다.

새 라이브러리는 %APPDATA%/LumenLauncher를 사용합니다. 없으면 기존 PrismLauncher 라이브러리를 그대로 사용할 수 있습니다. LUMEN_ROOT로 변경하며 LUMEN_PRISM_ROOT도 지원합니다. mmc-pack.json 및 Prism 버전, 로더, Java 정보를 사용합니다.

Ctrl+N으로 생성, Ctrl+L로 로그 열기, Esc로 닫기. 로그를 보거나 이번 세션의 게임을 종료하려면 ‘실행 시 Lumen 닫기’를 끄세요. 기본적으로 게임 메뉴가 뜨기 전 Java 실행 직후 닫힙니다.

<details>
<summary><strong>계정 및 스킨</strong></summary>

계정 메뉴에서 로컬 또는 지원 서버용 오프라인 프로필을 선택하세요. 데이터를 유지하려면 기존 UUID를 사용하세요. accounts.json의 오프라인 이름과 UUID를 읽고 선택한 프로필을 %LOCALAPPDATA%/LumenLauncher/profiles.json에 저장합니다. 프로필 없이는 별도 폴더에서 체험판이 실행됩니다.

Microsoft 로그인에는 공개 앱 ID, 개인 계정 지원, 기기 코드 흐름 및 Minecraft Services 권한이 필요합니다. Microsoft에서 앱을 확인하세요. Lumen에 암호나 비밀 키를 입력하지 마세요. 종료 또는 토큰 만료 시 세션이 끝납니다. 로그아웃해도 게임은 계속됩니다. --accessToken이 포함된 명령을 공유하지 마세요.

64×64 또는 64×32 PNG(최대 1 MiB)나 리디렉션 없는 HTTPS 이미지를 사용하세요. `config/offlineskins/<name>.png`에 저장하고 .bak으로 백업합니다. Fabric 26.2용 OfflineSkins에는 Loader 0.19.3 이상과 Fabric API 0.152.0+26.2가 필요합니다. 게임에서 /offlineskins list 실행. 로컬 전용입니다.

</details>

<details>
<summary><strong>라이브러리 및 콘텐츠</strong></summary>

정식, 스냅샷, 실험, 베타, 알파 중 하나와 호환 로더를 선택하세요. 시작, 매시간 및 재연결 시 meta.prismlauncher.org를 갱신합니다. 캐시를 사용할 수 있으며 설치 버전은 자동 변경되지 않습니다. 설정은 lumen.json에 저장합니다.

ATLauncher, FTB, Technic 팩을 새로 설치합니다. 버전, 크기, 파일을 확인하고 창에서 취소할 수 있습니다. 템플릿은 모드와 설정만 복사합니다. 탐색에서 Modrinth와 CurseForge의 설명, 사진, 라이선스, 버전 및 의존성을 확인하세요. API를 직접 사용하려면 LUMEN_CURSEFORGE_API_KEY를 비공개로 설정하고 재시작하세요.

신뢰할 수 있는 Prism ZIP 또는 MRPACK을 가져오세요. MRPACK은 Modrinth CDN만 지원하고 선택 파일은 제외합니다. 의존성을 확인하고 버전이나 로더 변경 전 월드를 백업하세요. 버전 복원은 설정만 복원합니다. 보관된 인스턴스는 복원할 수 있습니다. Lumen/exports의 ZIP에 개인 정보가 포함될 수 있습니다.

변경 전 게임을 닫으세요. 이름, ID, 파일로 모드를 검색하고 SHA-256 및 중복을 확인합니다. 업데이트 확인 시 SHA-512, 로더와 게임 버전을 Modrinth에 보냅니다. 교체 전 확인하세요. 이전 파일과 숨겨진 ZIP은 .disabled를 사용합니다. 복원 후 게임에서 다시 선택하세요.

로그, 메모, 고정, 그룹과 북마크는 %LOCALAPPDATA%/LumenLauncher에 저장됩니다. mclo.gs 공유 전 개인 정보를 삭제하세요. 링크를 가진 누구나 읽을 수 있습니다.

26.2 Vanilla, Fabric 0.20.1, Quilt 0.31.0-beta.9, Forge 65.1.10, NeoForge 26.2.0.95에서 라이브러리를 검사했습니다. 플레이를 보장하지 않습니다. 구버전은 Prism이 필요할 수 있습니다. FTB 앱 직접 가져오기, 사용자 실행 명령, 프록시, 팩 덮어쓰기 업데이트, 제한 다운로드, CurseForge ZIP 설치는 지원하지 않습니다.

</details>

<a id="performance"></a>

## Java 및 성능

Java 경로를 비우면 자동 선택합니다. Prism 정보를 사용해 Mojang에서 Windows x64 런타임을 받을 수 있습니다. 필요하면 G1 또는 ZGC를 지정하세요. JVM 확인은 게임 실행 없이 설정을 검사합니다.

인스턴스별로 자동 최적화를 켤 수 있습니다. Java 9 이상에서 GC 기록 3개를 저장하고 2개를 표시합니다. Java 17 이상 4스레드부터 G1을 우선하며 Java 25 이상 G1은 압축 헤더를 검사합니다. 끄면 수동 설정으로 복귀합니다.

RAM 설정은 힙 상한입니다. 초기 목표는 Vanilla 3 GiB, 물리 RAM의 절반과 여유 RAM에서 2 GiB를 뺀 값을 고려합니다. 상한이 허용하면 최소 2 GiB를 목표로 합니다. 대형 팩은 여유 RAM을 확인하세요.

게임, Java 주 버전, 로더, 모드 이름과 크기가 같고 순환되지 않은 60초 이상, GC 후 표본 5개 이상의 기록을 사용합니다. GC 후 최댓값 2배에 512 MiB를 더해 256 MiB 단위로 올립니다. Full GC 또는 P95 25 ms 초과 시 512 MiB 증가를 우선합니다. 감소는 2개 세션 필요, 한 번에 최대 512 MiB. P95는 중단 20회부터 계산합니다.

### 힙 테스트 계산 예시 · [`adaptive_budget`](src/jvm.rs)

단위는 MiB입니다. 모드 환경의 이전 상한은 4096, GC 후 최대 사용량은 2300이며 Full GC가 발생했습니다. 전체 20000, 사용 가능 8000, 사용자 상한 8192를 가정합니다.

```text
cap      = floor256(min(8192, 20000 / 2, 8000 − 2048)) = 5888 MiB
target   = ceil256(2 × 2300 + 512)                     = 5120 MiB
next     = min(5888, max(5120, 4096 + 512))           = 5120 MiB
```

다음 실행 상한은 **5120 MiB**입니다. 여유 메모리가 4500 MiB이면 **2304 MiB**로 줄어듭니다. 팩에 부족하다면 메모리를 확보하거나 부하를 줄이세요.

### 벤치마크 측정 범위

Windows x64, Microsoft OpenJDK 25.0.5.1, G1, 힙 256 MiB에서 Java Instrumentation으로 100만 항목을 세 번 측정했습니다. 단위는 바이트이며 게임 FPS를 예측할 수 없습니다.

| 메모리 구조 | 일반 헤더 | 압축 헤더 |
|---|---:|---:|
| 정수 2개 레코드 | 28 000 016 | 20 000 016 |
| 정수 3개 레코드 | 28 000 016 | 28 000 016 |
| 정수 배열 2개 | 8 000 056 | 8 000 048 |

정수 2개는 **28.6%** 절감했지만 3개는 정렬 때문에 **0%**였습니다. 기본형 배열 두 개는 두 설정 모두 약 8 MB입니다. 데이터 배치가 JVM 옵션보다 큰 차이를 만들 수 있습니다. Lumen은 Minecraft 객체를 재작성하지 않습니다.

[`HeapLayout.java`](HeapLayout.java) · [`bench-layout.ps1`](bench-layout.ps1)

그래픽 설정 5개를 변경하기 전에 options.txt를 lumen-backups에 백업합니다. 거리를 줄이면 시야와 농장 작동 범위가 달라집니다. Iris 셰이더 설정도 확인하세요.

선택 사항인 LumenFrames-26.2.jar에는 Fabric과 Java 25가 필요합니다. 256프레임의 runTick 간격에서 2초 초과 구간을 빼고 JNI로 8개씩 보냅니다. Rust를 쓸 수 없으면 Java로 p99를 계산합니다. GPU 표시 시점은 측정하지 않습니다.

같은 월드, 경로, 해상도와 렌더 거리에서 준비 실행 후 비교합니다. 바닐라와 셰이더 환경별로 프레임 시간 중앙값과 p99, GC 중단 시간, 프로세스 최대 메모리를 기록합니다. 게임 FPS 향상은 입증되지 않았습니다.

<a id="tests"></a>

## 회귀 테스트

| 테스트 | 입력 | 예상 결과 |
| --- | --- | --- |
| [`adaptive_budget`](src/jvm.rs) | 가벼운 세션 1회와 2회 | 4096 → 4096 → 3584 MiB |
| [`history_filter`](src/jvm.rs) | Java 25 기록으로 Java 21 실행 | 이전 기록 제외 |
| [`skin_rejects_bad_image`](src/content.rs) | 잘못된 스킨 PNG | 파일 거부 |
| [`qa.mjs`](qa.mjs) | 모의 모드 120개 | 초기 렌더링 25행 미만 |

<a id="build"></a>

## 빌드 및 검증

Lumen을 닫고 Node.js 22.12 이상, npm, Edge, Windows GNU x64용 Rust 안정판과 MSYS2 UCRT64를 설치하세요. UI는 Tauri 2, React, TypeScript, Tailwind CSS 4, shadcn/Radix를 사용합니다.

```powershell
$env:Path = "C:/msys64/ucrt64/bin;" + $env:Path
npm.cmd ci
npm.cmd run build
npm.cmd test
cargo test --release --locked -j 4
./build.ps1
```

예시 경로를 수정하세요. 온라인 테스트에는 네트워크가 필요합니다. -WithMeter 요구 사항은 client/build.ps1을 참고하세요. 빌드 언어는 LUMEN_LANG에 en, ja, ko 또는 vi를 지정합니다.

```powershell
$env:Path = "C:/msys64/ucrt64/bin;" + $env:Path
$env:LUMEN_TEST_JAVA = "C:/jdk-25/bin/java.exe"
cargo test --release --locked -j 4 -- --include-ignored
./build.ps1 -WithMeter
./bench-layout.ps1 -JdkHome "C:/jdk-25"
./dist/Lumen.exe --check
./dist/Lumen.exe --play 26.1.1
```

--check는 check.txt에 기록합니다. --play에는 인스턴스 ID를 지정하세요.

영어를 기준으로 같은 변경에서 일본어, 한국어, 베트남어를 추가하세요. locales/ui, locales/rust, website/i18n.js, 빌드 메시지와 README 네 가지를 동기화하세요.

## 연구 구상 • 네이티브 청크 처리

메시 생성이 CPU 병목으로 확인되면 변경된 섹션을 공유 버퍼에 모아 Rust 작업자에게 전달하는 방안을 검토합니다. CPU 시간 절감량과 복사, 동기화, GPU 전송 비용을 비교합니다. 특수 모델과 셰이더에는 Java 렌더러를 유지합니다. 아직 설계 단계입니다.

## 참고 자료

[Prism Launcher](https://prismlauncher.org/) · [CustomPage](https://github.com/PrismLauncher/PrismLauncher/blob/40dc36e340238f6966c5f343d2ecd05712079fbc/launcher/ui/pages/modplatform/CustomPage.cpp) · [ForgeWrapper](https://github.com/PrismLauncher/ForgeWrapper) · [Modrinth](https://modrinth.com/app) · [Modrinth API](https://docs.modrinth.com/api/) · [GDLauncher](https://gdlauncher.com/) · [CurseForge Console](https://support.curseforge.com/support/solutions/articles/9000208346-about-the-curseforge-api-and-how-to-apply-for-a-key) · [shadcn/ui](https://ui.shadcn.com/)

[웹사이트](website/) · [GitHub Releases](https://github.com/thanhnhat23/LumenLauncher/releases) · [문제 신고](https://github.com/thanhnhat23/LumenLauncher/issues)

Lumen은 Minecraft Java Edition용 독립 비영리 런처입니다. Mojang 및 Microsoft와 관련이 없습니다.
