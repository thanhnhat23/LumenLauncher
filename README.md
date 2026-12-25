<p align="center"><img src="icons/lumen.svg" width="84" height="84" alt="Lumen"></p>
<h1 align="center">Lumen Launcher + Client</h1>
<p align="center"><strong>Product design</strong> · Lumen combines a Minecraft Java Edition launcher with an optional client runtime. Its goal is to find which changes reduce stutter or memory use on your PC while keeping the same world, mods and image quality.</p>
<p align="center"><strong>Windows x64</strong> &nbsp; · &nbsp; Rust &nbsp; · &nbsp; Tauri 2 &nbsp; · &nbsp; React &nbsp; · &nbsp; Java &nbsp; · &nbsp; Vulkan</p>
<p align="center"><a href="README.md">English</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.vi.md">Tiếng Việt</a></p>
<p align="center"><a href="#compare">How Lumen compares</a> &nbsp; · &nbsp; <a href="#spec">V1</a> &nbsp; · &nbsp; <a href="#runtime">Runtime</a> &nbsp; · &nbsp; <a href="#performance">JVM</a> &nbsp; · &nbsp; <a href="#tests">Regression cases</a> &nbsp; · &nbsp; <a href="#build">Build and verify</a></p>

## Would you keep a faster configuration that stutters more?

One exploratory pair from the Lumen performance study used the same 4096 MiB heap ceiling. The client completed more loops per second and used 475 MiB less resident memory. Yet three loops crossed 50 ms where only one had before.

| A/B | Client loops/s | Resident memory | Loops over 50 ms |
| --- | ---: | ---: | ---: |
| A3 | 249.54 | 1949 MiB | 1 |
| B4 | 276.70 | 1474 MiB | 3 |

> Keep A and measure again. These are client timings, not displayed FPS. A single pair cannot establish a benefit from Rust. Another run in the series dropped to about 10 loops/s for an unknown reason.

## What does a Java-to-Rust rewrite actually buy?

Suppose a backend rewrite cuts resource use by 90%. If a team changes the language, data layout and algorithm together, which change paid off? A server can save money by fitting more processes on one host. A player feels a single slow frame. Those workloads need different success criteria.

For one million pairs of integers, the Java experiment below goes from 28,000,016 bytes to 8,000,056 just by switching from records to two primitive arrays. A packed Rust vector with 8-byte elements and a 24-byte descriptor would occupy 8,000,024 bytes at exact capacity. That theoretical 32-byte gap excludes allocator overhead. It tells us to test a better Java layout before moving work across a native boundary.

## Why Rust? Where does Java spend memory?

**Rust runs the launcher.** Resolving libraries, reading manifests, hashing files and starting processes involve many resources with different lifetimes. Rust lets Lumen release file handles and buffers when their owners go out of scope. Tauri connects this code to a WebView2 interface. The launcher can exit after spawning Java, freeing its own UI resources while the game continues.

**Minecraft stays on the JVM.** This preserves the Java mod ecosystem. An array of references to small objects costs space for references, headers and alignment. Rapid allocation can trigger more garbage collections. A pause on the render path can delay a frame even when average FPS looks fine. Compare pause times with frame times before blaming GC. GPU load and chunk generation can cause similar symptoms.

<a id="compare"></a>

## How Lumen compares

| Launcher / Client | Documented strength | Lumen’s design advantage |
| --- | --- | --- |
| [Horizon](https://github.com/horizon-rust/horizon/blob/main/docs/native-client.md) | A playable Rust client with a tool that compares graphics APIs and render distances. | Keep Minecraft on the JVM. Test one change at fixed visual quality. Move only proven bottlenecks to Rust so a Java modpack can keep its own renderer when needed. |
| [Prism Launcher](https://prismlauncher.org/) | Separate instances with independent mods, settings and accounts to choose from. | Tie heap advice to matching sessions. Show the cost in long frames before saving a setting and restore the previous configuration in one step. |
| [Modrinth App](https://modrinth.com/app) | Build, share and play packs from the Modrinth catalog. | Use the same diagnostics for local instances and packs from multiple sources. A change in the mod fingerprint invalidates old tuning evidence. |
| [Lunar Client](https://www.lunarclient.com/features) | Bundled mods, automatic updates and integrated performance features. | Start from untouched Vanilla to isolate JVM effects. Evaluate optional client features separately so players can see what each component adds. |

<a id="spec"></a>

## V1 specification • Compare one JVM change

In Performance → Compare configurations, pick smoother play or lower memory use. A is the current setup. B changes either the heap limit or compact object headers. Ordinary Play never starts a benchmark.

1. **Isolate the scene.** V1 targets Windows x64, Vanilla 26.2 and Java 25 without mods, agents, shaders or LumenFrames. Restore a copy of the same static scene for each run. Lock the camera, weather, graphics, GC and all other settings. Exclude test logs from adaptive tuning.

2. **Repeat.** Start a fresh JVM, warm up for 60 seconds after the scene is ready, then collect three 10-second F3 + L profiles. One pair is a preview. Confirm with AB, BA, AB or the reverse. Reject pairs with focus loss, duplicate profiles or more than 10% missing RAM samples.

3. **Decide.** Require a median improvement of at least 10% in client loop p99 or resident memory for the selected goal, with two wins in three pairs. Allow at most 3% lower throughput and 5% higher p99 or resident memory. The rate of loops over 50 ms must not rise. These are proposed acceptance thresholds.

4. **Save or undo.** Only apply B with consent if the instance still matches. Undo restores the previous settings including automatic mode. If results conflict or data is missing, keep A and explain why.

### Acceptance examples for the proposed comparison

P99 falls by 12%, 11% and 9% with other metrics unchanged → offer B. Memory falls 15% but throughput falls 6% → keep A. Cancel a test → preserve the world, settings and GC history.

<a id="runtime"></a>

## Target runtime • Where Java, Rust and the GPU meet

**Java owns game state.** A thin Fabric or NeoForge adapter captures static baked models, block states and atlas references after resource loading. A reload invalidates old meshes. Custom renderers, animated blocks and incompatible shader paths stay with Java. If the two paths cannot compose correctly, use the original renderer for the entire scene.

**Rust builds meshes in batches.** Send only changed chunk sections through off-heap buffers such as MemorySegment. Tag each job with a generation, discard stale results and reuse buffers only after consumers finish. Compare baseline Java, optimized Java and Rust on identical input, including transfer cost and native memory.

**The GPU filters visible geometry.** With spare GPU capacity, Vulkan compute can cull candidates and feed indirect draws without a CPU readback. Keep the CPU path if synchronization outweighs the saving, p99 rises or geometry disappears. Validate the complete shader pack separately from Vanilla before enabling this path.

---

# Implementation guide • Launcher 0.8.1

> The comparison and native runtime above are design targets. The screenshots, source map and tests below cover the launcher available today. No head-to-head speedup is claimed.

![Lumen Launcher](website/launcher-start.png)

## What breaks when you switch packs?

You want to try a new pack tonight and return to an existing world tomorrow. A shared mods folder can leave incompatible JARs behind. One global heap limit also assumes both worlds need the same amount of memory.

| Problem | What Lumen does | How to check |
| --- | --- | --- |
| A loader update risks an existing save | Create a separate instance from a template. Copy settings and mods while leaving saves behind. | Compare both saves folders before playing. |
| The selected JVM rejects a flag | Probe Java with the saved configuration before starting the game. | Run **Check JVM** and inspect the result. |
| An old session suggests a misleading heap size | Filter sessions by game version, Java major and profile fingerprint. | [history_filter](src/jvm.rs) |

| Instance setup | Log viewer |
| :---: | :---: |
| ![Instance setup](website/launcher-wizard.png) | ![Log viewer](website/launcher-log.png) |

### Follow a launch through the code

1. [`ui/api.ts`](ui/api.ts) — Select an instance and send its ID, action and locale over Tauri IPC.
2. [`src/main.rs`](src/main.rs) — Dispatch the request and resolve the selected instance.
3. [`src/engine.rs`](src/engine.rs) — Resolve game libraries and assets, prepare JVM arguments and spawn Java.
4. [`src/jvm.rs`](src/jvm.rs) — Parse local GC logs to inform the next launch when adaptive tuning is enabled.

## Get started

> **[Build from source](#build)** → `dist/Lumen.exe`

Extract the ZIP to its own folder. Keep WebView2Loader.dll beside Lumen.exe and launch it. Windows needs Edge WebView2 Runtime and curl.exe. Minecraft and Java are not bundled. Back up worlds first and avoid editing a library from two launchers at once.

English is the default. Choose English, Japanese, Korean or Vietnamese in the top bar. Switching reloads the interface, so save edits first. The website remembers its own choice. Missing translations fall back to English.

New libraries use %APPDATA%/LumenLauncher. If absent, an existing PrismLauncher library may be reused in place. Set LUMEN_ROOT to override it. LUMEN_PRISM_ROOT is also supported. Lumen understands mmc-pack.json and uses Prism metadata for versions, loaders and Java.

Ctrl+N creates an instance, Ctrl+L opens logs and Esc closes a dialog. Turn off Close Lumen on launch to follow logs or stop a process launched in this session. By default Lumen exits once Java starts, before the game reaches its menu.

<details>
<summary><strong>Accounts and skins</strong></summary>

Use the account button to select an offline profile for local play or compatible servers. Keep the old UUID for player data. Lumen reads offline names and UUIDs from accounts.json and saves selected profiles to %LOCALAPPDATA%/LumenLauncher/profiles.json. Without a profile, demo runs in a separate folder.

Microsoft sign-in requires your public application ID, personal account support, device flow and Minecraft Services access. Confirm the app on Microsoft. Never enter passwords or secrets in Lumen. Sessions end on exit or token expiry. Signing out does not stop the game. Never share command lines containing --accessToken.

Use a local 64×64 or 64×32 PNG up to 1 MiB or a direct HTTPS image without redirects. Lumen stores `config/offlineskins/<name>.png` with a .bak backup. OfflineSkins for Fabric 26.2 needs Loader 0.19.3+ and Fabric API 0.152.0+26.2. Run /offlineskins list in game. Skins are local.

</details>

<details>
<summary><strong>Library and content</strong></summary>

Create a release, snapshot, experimental, beta or alpha instance. Pick a compatible loader. Lumen refreshes meta.prismlauncher.org at startup, hourly and on reconnect. Cached lists stay available. Installed versions do not auto-upgrade. Settings are in lumen.json.

Install ATLauncher, FTB or Technic packs as new instances. Check versions, size and files first. Cancel in the dialog. Templates copy mods and settings without saves or screenshots. Discover loads Modrinth or CurseForge details, gallery, license, versions and dependencies. Set LUMEN_CURSEFORGE_API_KEY privately and restart for direct API access.

Import trusted Prism ZIP or MRPACK files. MRPACK imports require Modrinth CDN sources and skip optional files. Review dependencies manually. Back up worlds before changing loaders or versions. Restoring a version only restores its configuration. Archived instances can be restored. ZIP exports under Lumen/exports may contain private data.

Close Minecraft before editing. Search mods by name, ID or file, verify SHA-256 and check duplicates. Update checks send SHA-512, loader and game version to Modrinth. Review replacements before installing. Old files and hidden ZIP packs use .disabled. Select restored packs in game.

Logs, notes, pins, groups and bookmarks stay under %LOCALAPPDATA%/LumenLauncher. Review logs and remove personal data before confirming a share to mclo.gs. Anyone with the link can read them.

Library checks covered Minecraft 26.2 with Vanilla, Fabric 0.20.1, Quilt 0.31.0-beta.9, Forge 65.1.10 and NeoForge 26.2.0.95. This does not guarantee gameplay. Older applets, LiteLoader or Forge may need Prism. Direct FTB app imports, custom launch hooks, proxies, in-place pack upgrades, restricted downloads and CurseForge ZIP installation are unsupported.

</details>

<a id="performance"></a>

## Java and performance

Leave Java blank for automatic selection. Missing Windows x64 runtimes can be downloaded from Mojang using Prism metadata. Select G1 or ZGC manually if needed. Check JVM tests your saved configuration without opening Minecraft.

Adaptive tuning is optional per instance. Java 9+ logs GC locally, keeps up to three sessions and shows two. Automatic GC prefers G1 on Java 17+ with four or more threads. Java 25+ with G1 probes compact headers. Disable tuning to restore manual settings.

The RAM setting caps heap, not total process memory. Initial targets consider 3 GiB for Vanilla, half physical RAM and free RAM minus 2 GiB. The launcher targets at least 2 GiB when the cap permits. Check available RAM for large packs.

Eligible logs match game, Java major, loader and mod names and sizes, with no rotation, at least 60 seconds and five post-GC samples. Target twice the peak after GC plus 512 MiB, rounded up to 256 MiB. Full GC or P95 above 25 ms favors a 512 MiB increase. History-based decreases require two sessions and are limited to 512 MiB per step. P95 requires 20 pauses.

### Worked example from the heap tests · [`adaptive_budget`](src/jvm.rs)

All inputs below are in MiB. A modded instance previously used a 4096 limit. Its highest live heap after collection was 2300 and a full GC occurred. The user limit is 8192 on a machine with 20000 total and 8000 available.

```text
cap      = floor256(min(8192, 20000 / 2, 8000 − 2048)) = 5888 MiB
target   = ceil256(2 × 2300 + 512)                     = 5120 MiB
next     = min(5888, max(5120, 4096 + 512))           = 5120 MiB
```

The next launch gets **5120 MiB**. With only 4500 MiB available, the same test yields **2304 MiB**. A capped heap can still be too small for a pack. Free memory or reduce the workload before retrying.

### What the benchmark measures

Java Instrumentation measured one million entries in three runs on Windows x64 with Microsoft OpenJDK 25.0.5.1, G1 and a 256 MiB heap. Values are bytes in a synthetic test and cannot predict game FPS.

| Memory layout | Standard headers | Compact headers |
|---|---:|---:|
| Two integers per record | 28 000 016 | 20 000 016 |
| Three integers per record | 28 000 016 | 28 000 016 |
| Two integer arrays | 8 000 056 | 8 000 048 |

Compact headers saved **28.6%** for two integers per object and **0%** for three. Alignment consumed the saved bytes in the second case. Two primitive arrays already use about 8 MB with either setting. Changing data layout can matter more than a JVM flag. Lumen does not rewrite Minecraft objects.

[`HeapLayout.java`](HeapLayout.java) · [`bench-layout.ps1`](bench-layout.ps1)

Lumen backs up options.txt in lumen-backups before changing five graphics settings. Lower distances can affect visibility and farm activity. Check the Iris shader switch separately.

Optional LumenFrames-26.2.jar requires Fabric and Java 25. It measures runTick intervals over 256 frames, excludes gaps above 2 s and batches 8 samples per JNI call. Java computes p99 if Rust is unavailable. This measures frame pacing, not GPU presentation.

Compare the same world, route, resolution and view distance after warm-up. Record median and p99 frame times, GC pauses and peak process memory separately for Vanilla and the shader pack. No in-game FPS gain has been established here.

<a id="tests"></a>

## Regression cases

| Test | Input | Expected result |
| --- | --- | --- |
| [`adaptive_budget`](src/jvm.rs) | One light session, then two | 4096 → 4096 → 3584 MiB |
| [`history_filter`](src/jvm.rs) | Java 25 history, Java 21 launch | Ignore the old session |
| [`skin_rejects_bad_image`](src/content.rs) | Invalid skin PNG | Reject the file |
| [`qa.mjs`](qa.mjs) | 120 mock mods | Fewer than 25 rows initially rendered |

<a id="build"></a>

## Build and verify

Close Lumen first. Install Node.js 22.12+, npm, Edge, stable Rust for Windows GNU x64 and MSYS2 UCRT64. The UI uses Tauri 2, React, TypeScript, Tailwind CSS 4 and shadcn/Radix.

```powershell
$env:Path = "C:/msys64/ucrt64/bin;" + $env:Path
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

[Website](website/) · [GitHub Releases](https://github.com/thanhnhat23/LumenLauncher/releases) · [Issues](https://github.com/thanhnhat23/LumenLauncher/issues)

Lumen is an independent, nonprofit launcher for Minecraft Java Edition. It is not affiliated with Mojang or Microsoft.
