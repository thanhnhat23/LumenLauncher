# Lumen Launcher 0.8.1 · Windows x64

[English](README.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Tiếng Việt](README.vi.md)

[Website](website/) · [GitHub Releases](https://github.com/thanhnhat23/LumenLauncher/releases) · [Issues](https://github.com/thanhnhat23/LumenLauncher/issues)

Lumen is an independent, nonprofit launcher for Minecraft Java Edition. It is not affiliated with Mojang or Microsoft.

## Get started

Extract the ZIP to its own folder. Keep WebView2Loader.dll beside Lumen.exe and launch it. Windows needs Edge WebView2 Runtime and curl.exe. Minecraft and Java are not bundled. Back up worlds first and avoid editing a library from two launchers at once.

English is the default. Choose English, Japanese, Korean or Vietnamese in the top bar. Switching reloads the interface, so save edits first. The website remembers its own choice. Missing translations fall back to English.

New libraries use %APPDATA%/LumenLauncher. If absent, an existing PrismLauncher library may be reused in place. Set LUMEN_ROOT to override it. LUMEN_PRISM_ROOT is also supported. Lumen understands mmc-pack.json and uses Prism metadata for versions, loaders and Java.

Ctrl+N creates an instance, Ctrl+L opens logs and Esc closes a dialog. Turn off Close Lumen on launch to follow logs or stop a process launched in this session. By default Lumen exits once Java starts, before the game reaches its menu.

## Accounts and skins

Use the account button to select an offline profile for local play or compatible servers. Keep the old UUID for player data. Lumen reads offline names and UUIDs from accounts.json and saves selected profiles to %LOCALAPPDATA%/LumenLauncher/profiles.json. Without a profile, demo runs in a separate folder.

Microsoft sign-in requires your public application ID, personal account support, device flow and Minecraft Services access. Confirm the app on Microsoft. Never enter passwords or secrets in Lumen. Sessions end on exit or token expiry. Signing out does not stop the game. Never share command lines containing --accessToken.

Use a local 64×64 or 64×32 PNG up to 1 MiB or a direct HTTPS image without redirects. Lumen stores `config/offlineskins/<name>.png` with a .bak backup. OfflineSkins for Fabric 26.2 needs Loader 0.19.3+ and Fabric API 0.152.0+26.2. Run /offlineskins list in game. Skins are local.

## Library and content

Create a release, snapshot, experimental, beta or alpha instance. Pick a compatible loader. Lumen refreshes meta.prismlauncher.org at startup, hourly and on reconnect. Cached lists stay available. Installed versions do not auto-upgrade. Settings are in lumen.json.

Install ATLauncher, FTB or Technic packs as new instances. Check versions, size and files first. Cancel in the dialog. Templates copy mods and settings without saves or screenshots. Discover loads Modrinth or CurseForge details, gallery, license, versions and dependencies. Set LUMEN_CURSEFORGE_API_KEY privately and restart for direct API access.

Import trusted Prism ZIP or MRPACK files. MRPACK imports require Modrinth CDN sources and skip optional files. Review dependencies manually. Back up worlds before changing loaders or versions. Restoring a version only restores its configuration. Archived instances can be restored. ZIP exports under Lumen/exports may contain private data.

Close Minecraft before editing. Search mods by name, ID or file, verify SHA-256 and check duplicates. Update checks send SHA-512, loader and game version to Modrinth. Review replacements before installing. Old files and hidden ZIP packs use .disabled. Select restored packs in game.

Logs, notes, pins, groups and bookmarks stay under %LOCALAPPDATA%/LumenLauncher. Review logs and remove personal data before confirming a share to mclo.gs. Anyone with the link can read them.

Library checks covered Minecraft 26.2 with Vanilla, Fabric 0.20.1, Quilt 0.31.0-beta.9, Forge 65.1.10 and NeoForge 26.2.0.95. This does not guarantee gameplay. Older applets, LiteLoader or Forge may need Prism. Direct FTB app imports, custom launch hooks, proxies, in-place pack upgrades, restricted downloads and CurseForge ZIP installation are unsupported.

## Java and performance

Leave Java blank for automatic selection. Missing Windows x64 runtimes can be downloaded from Mojang using Prism metadata. Select G1 or ZGC manually if needed. Check JVM tests your saved configuration without opening Minecraft.

Adaptive tuning is optional per instance. Java 9+ logs GC locally, keeps up to three sessions and shows two. Automatic GC prefers G1 on Java 17+ with four or more threads. Java 25+ with G1 probes compact headers. Disable tuning to restore manual settings.

The RAM setting caps heap, not total process memory. Initial targets consider 3 GiB for Vanilla, half physical RAM and free RAM minus 2 GiB. The launcher targets at least 2 GiB when the cap permits. Check available RAM for large packs.

Eligible logs match game, Java major, loader and mod names and sizes, with no rotation, at least 60 seconds and five post-GC samples. Target twice the peak after GC plus 512 MiB, rounded up to 256 MiB. Full GC or P95 above 25 ms favors a 512 MiB increase. History-based decreases require two sessions and are limited to 512 MiB per step. P95 requires 20 pauses.

Lumen backs up options.txt in lumen-backups before changing five graphics settings. Lower distances can affect visibility and farm activity. Check the Iris shader switch separately.

Optional LumenFrames-26.2.jar requires Fabric and Java 25. It measures runTick intervals over 256 frames, excludes gaps above 2 s and batches 8 samples per JNI call. Java computes p99 if Rust is unavailable. This measures frame pacing, not GPU presentation.

Java Instrumentation measured one million entries in three runs on Windows x64 with Microsoft OpenJDK 25.0.5.1, G1 and a 256 MiB heap. Values are bytes in a synthetic test and cannot predict game FPS.

| Memory layout | Standard headers | Compact headers |
|---|---:|---:|
| Two integers per record | 28 000 016 | 20 000 016 |
| Three integers per record | 28 000 016 | 28 000 016 |
| Two integer arrays | 8 000 056 | 8 000 048 |

## Build and verify

Close Lumen first. Install Node.js 22.12+, npm, Edge, stable Rust for Windows GNU x64 and MSYS2 UCRT64. The UI uses Tauri 2, React, TypeScript, Tailwind CSS 4 and shadcn/Radix.

```powershell
npm.cmd ci
npm.cmd run build
npm.cmd test
cargo test --release --locked -j 4
./build.ps1
```

Adjust the example paths. Online tests require network access. For -WithMeter see client/build.ps1. Set LUMEN_LANG to en, ja, ko or vi for build messages.

```powershell
$env:Path = "C:/msys64/ucrt64/bin;" + $env:Path
$env:LUMEN_TEST_JAVA = "C:/jdk-25/bin/java.exe"
cargo test --release --locked -j 4 -- --include-ignored
./build.ps1 -WithMeter
./bench-layout.ps1 -JdkHome "C:/jdk-25"
./dist/Lumen.exe --check
./dist/Lumen.exe --play 26.1.1
```

--check writes check.txt. --play takes an instance ID.

Update English first, then Japanese, Korean and Vietnamese in the same change. Keep locales/ui, locales/rust, website/i18n.js, build messages and all four README files in sync.

## References

[Prism Launcher](https://prismlauncher.org/) · [CustomPage](https://github.com/PrismLauncher/PrismLauncher/blob/40dc36e340238f6966c5f343d2ecd05712079fbc/launcher/ui/pages/modplatform/CustomPage.cpp) · [ForgeWrapper](https://github.com/PrismLauncher/ForgeWrapper) · [Modrinth](https://modrinth.com/app) · [Modrinth API](https://docs.modrinth.com/api/) · [GDLauncher](https://gdlauncher.com/) · [CurseForge Console](https://support.curseforge.com/support/solutions/articles/9000208346-about-the-curseforge-api-and-how-to-apply-for-a-key) · [shadcn/ui](https://ui.shadcn.com/)
