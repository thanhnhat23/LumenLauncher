# Lumen Launcher 0.8.1 · Windows x64

[English](README.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Tiếng Việt](README.vi.md)

[웹사이트](website/) · [GitHub Releases](https://github.com/thanhnhat23/LumenLauncher/releases) · [문제 신고](https://github.com/thanhnhat23/LumenLauncher/issues)

Lumen은 Minecraft Java Edition용 독립 비영리 런처입니다. Mojang 및 Microsoft와 관련이 없습니다.

## 시작하기

ZIP을 별도 폴더에 풀고 WebView2Loader.dll을 Lumen.exe 옆에 두고 실행하세요. Edge WebView2 Runtime과 curl.exe가 필요합니다. Minecraft와 Java는 포함되지 않습니다. 월드를 백업하고 두 런처에서 동시에 편집하지 마세요.

기본 언어는 영어입니다. 상단에서 영어, 일본어, 한국어, 베트남어를 선택하세요. 화면이 새로 고쳐지므로 먼저 저장하세요. 웹사이트 설정은 별도입니다. 누락된 번역에는 영어가 표시됩니다.

새 라이브러리는 %APPDATA%/LumenLauncher를 사용합니다. 없으면 기존 PrismLauncher 라이브러리를 그대로 사용할 수 있습니다. LUMEN_ROOT로 변경하며 LUMEN_PRISM_ROOT도 지원합니다. mmc-pack.json 및 Prism 버전, 로더, Java 정보를 사용합니다.

Ctrl+N으로 생성, Ctrl+L로 로그 열기, Esc로 닫기. 로그를 보거나 이번 세션의 게임을 종료하려면 ‘실행 시 Lumen 닫기’를 끄세요. 기본적으로 게임 메뉴가 뜨기 전 Java 실행 직후 닫힙니다.

## 계정 및 스킨

계정 메뉴에서 로컬 또는 지원 서버용 오프라인 프로필을 선택하세요. 데이터를 유지하려면 기존 UUID를 사용하세요. accounts.json의 오프라인 이름과 UUID를 읽고 선택한 프로필을 %LOCALAPPDATA%/LumenLauncher/profiles.json에 저장합니다. 프로필 없이는 별도 폴더에서 체험판이 실행됩니다.

Microsoft 로그인에는 공개 앱 ID, 개인 계정 지원, 기기 코드 흐름 및 Minecraft Services 권한이 필요합니다. Microsoft에서 앱을 확인하세요. Lumen에 암호나 비밀 키를 입력하지 마세요. 종료 또는 토큰 만료 시 세션이 끝납니다. 로그아웃해도 게임은 계속됩니다. --accessToken이 포함된 명령을 공유하지 마세요.

64×64 또는 64×32 PNG(최대 1 MiB)나 리디렉션 없는 HTTPS 이미지를 사용하세요. `config/offlineskins/<name>.png`에 저장하고 .bak으로 백업합니다. Fabric 26.2용 OfflineSkins에는 Loader 0.19.3 이상과 Fabric API 0.152.0+26.2가 필요합니다. 게임에서 /offlineskins list 실행. 로컬 전용입니다.

## 라이브러리 및 콘텐츠

정식, 스냅샷, 실험, 베타, 알파 중 하나와 호환 로더를 선택하세요. 시작, 매시간 및 재연결 시 meta.prismlauncher.org를 갱신합니다. 캐시를 사용할 수 있으며 설치 버전은 자동 변경되지 않습니다. 설정은 lumen.json에 저장합니다.

ATLauncher, FTB, Technic 팩을 새로 설치합니다. 버전, 크기, 파일을 확인하고 창에서 취소할 수 있습니다. 템플릿은 모드와 설정만 복사합니다. 탐색에서 Modrinth와 CurseForge의 설명, 사진, 라이선스, 버전 및 의존성을 확인하세요. API를 직접 사용하려면 LUMEN_CURSEFORGE_API_KEY를 비공개로 설정하고 재시작하세요.

신뢰할 수 있는 Prism ZIP 또는 MRPACK을 가져오세요. MRPACK은 Modrinth CDN만 지원하고 선택 파일은 제외합니다. 의존성을 확인하고 버전이나 로더 변경 전 월드를 백업하세요. 버전 복원은 설정만 복원합니다. 보관된 인스턴스는 복원할 수 있습니다. Lumen/exports의 ZIP에 개인 정보가 포함될 수 있습니다.

변경 전 게임을 닫으세요. 이름, ID, 파일로 모드를 검색하고 SHA-256 및 중복을 확인합니다. 업데이트 확인 시 SHA-512, 로더와 게임 버전을 Modrinth에 보냅니다. 교체 전 확인하세요. 이전 파일과 숨겨진 ZIP은 .disabled를 사용합니다. 복원 후 게임에서 다시 선택하세요.

로그, 메모, 고정, 그룹과 북마크는 %LOCALAPPDATA%/LumenLauncher에 저장됩니다. mclo.gs 공유 전 개인 정보를 삭제하세요. 링크를 가진 누구나 읽을 수 있습니다.

26.2 Vanilla, Fabric 0.20.1, Quilt 0.31.0-beta.9, Forge 65.1.10, NeoForge 26.2.0.95에서 라이브러리를 검사했습니다. 플레이를 보장하지 않습니다. 구버전은 Prism이 필요할 수 있습니다. FTB 앱 직접 가져오기, 사용자 실행 명령, 프록시, 팩 덮어쓰기 업데이트, 제한 다운로드, CurseForge ZIP 설치는 지원하지 않습니다.

## Java 및 성능

Java 경로를 비우면 자동 선택합니다. Prism 정보를 사용해 Mojang에서 Windows x64 런타임을 받을 수 있습니다. 필요하면 G1 또는 ZGC를 지정하세요. JVM 확인은 게임 실행 없이 설정을 검사합니다.

인스턴스별로 자동 최적화를 켤 수 있습니다. Java 9 이상에서 GC 기록 3개를 저장하고 2개를 표시합니다. Java 17 이상 4스레드부터 G1을 우선하며 Java 25 이상 G1은 압축 헤더를 검사합니다. 끄면 수동 설정으로 복귀합니다.

RAM 설정은 힙 상한입니다. 초기 목표는 Vanilla 3 GiB, 물리 RAM의 절반과 여유 RAM에서 2 GiB를 뺀 값을 고려합니다. 상한이 허용하면 최소 2 GiB를 목표로 합니다. 대형 팩은 여유 RAM을 확인하세요.

게임, Java 주 버전, 로더, 모드 이름과 크기가 같고 순환되지 않은 60초 이상, GC 후 표본 5개 이상의 기록을 사용합니다. GC 후 최댓값 2배에 512 MiB를 더해 256 MiB 단위로 올립니다. Full GC 또는 P95 25 ms 초과 시 512 MiB 증가를 우선합니다. 감소는 2개 세션 필요, 한 번에 최대 512 MiB. P95는 중단 20회부터 계산합니다.

그래픽 설정 5개를 변경하기 전에 options.txt를 lumen-backups에 백업합니다. 거리를 줄이면 시야와 농장 작동 범위가 달라집니다. Iris 셰이더 설정도 확인하세요.

선택 사항인 LumenFrames-26.2.jar에는 Fabric과 Java 25가 필요합니다. 256프레임의 runTick 간격에서 2초 초과 구간을 빼고 JNI로 8개씩 보냅니다. Rust를 쓸 수 없으면 Java로 p99를 계산합니다. GPU 표시 시점은 측정하지 않습니다.

Windows x64, Microsoft OpenJDK 25.0.5.1, G1, 힙 256 MiB에서 Java Instrumentation으로 100만 항목을 세 번 측정했습니다. 단위는 바이트이며 게임 FPS를 예측할 수 없습니다.

| 메모리 구조 | 일반 헤더 | 압축 헤더 |
|---|---:|---:|
| 정수 2개 레코드 | 28 000 016 | 20 000 016 |
| 정수 3개 레코드 | 28 000 016 | 28 000 016 |
| 정수 배열 2개 | 8 000 056 | 8 000 048 |

## 빌드 및 검증

Lumen을 닫고 Node.js 22.12 이상, npm, Edge, Windows GNU x64용 Rust 안정판과 MSYS2 UCRT64를 설치하세요. UI는 Tauri 2, React, TypeScript, Tailwind CSS 4, shadcn/Radix를 사용합니다.

```powershell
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

## 참고 자료

[Prism Launcher](https://prismlauncher.org/) · [CustomPage](https://github.com/PrismLauncher/PrismLauncher/blob/40dc36e340238f6966c5f343d2ecd05712079fbc/launcher/ui/pages/modplatform/CustomPage.cpp) · [ForgeWrapper](https://github.com/PrismLauncher/ForgeWrapper) · [Modrinth](https://modrinth.com/app) · [Modrinth API](https://docs.modrinth.com/api/) · [GDLauncher](https://gdlauncher.com/) · [CurseForge Console](https://support.curseforge.com/support/solutions/articles/9000208346-about-the-curseforge-api-and-how-to-apply-for-a-key) · [shadcn/ui](https://ui.shadcn.com/)
