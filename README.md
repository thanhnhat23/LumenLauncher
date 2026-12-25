<p align="center"><img src="icons/lumen.svg" width="84" height="84" alt="Lumen"></p>
<h1 align="center">Lumen Launcher + Client</h1>
<p align="center">Lumen helps you launch Minecraft Java Edition on Windows and keep each set of worlds, mods and settings separate.</p>
<p align="center"><strong>Our goal is to help you find settings that make the game feel smoother on your PC without sacrificing the view.</strong></p>
<p align="center"><a href="README.md">English</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.vi.md">Tiếng Việt</a></p>
<p align="center"><a href="#start">Getting started</a> &nbsp; · &nbsp; <a href="#compare">How Lumen compares</a> &nbsp; · &nbsp; <a href="#engineering">For developers</a></p>

![Lumen Launcher](website/launcher-start.png)

## Why does Minecraft still stutter at 120 FPS?

You turn to face a village. The picture freezes for a moment, then jumps ahead. The counter still shows 120 FPS. How can both be true?

FPS counts how many pictures the game shows in a second. At a steady 120 FPS, a new picture arrives about every 8 milliseconds. If one takes 80 milliseconds, you feel the pause even if the others arrive quickly.

## Your PC has memory to spare. Should you give Minecraft more?

It depends on what caused the pause. If Java keeps stopping to free up memory, more room may help. If the graphics card is busy drawing shadows, extra memory may make little difference. Here’s how we plan to help you check before you change anything permanently.

1. **Choose what matters to you.** You might want fewer pauses, or you might need memory for a voice call while you play.
2. **Try 4 GB and 6 GB if your memory limit allows it.** Lumen makes a copy of your world and repeats the same view with both settings. Your save stays untouched. You can stop at any time.
3. **Decide after seeing the result.** If 6 GB consistently reduces pauses, you can save it for this setup. If the difference is unclear, keep 4 GB. You can always undo a change.

### An early test shows why this matters

We saw this trade-off in an earlier test. Both runs had the same memory limit. The second used **almost half a gigabyte less RAM**, yet the game took unusually long to respond three times instead of once. Would you give up smoothness for that saving? We’d repeat the test before recommending a change.

<details>
<summary><strong>How we measured the two runs</strong></summary>

| Run | Client loops/s | Game RAM use | Loops over 50 ms |
| --- | ---: | ---: | ---: |
| First | 249.54 | 1949 MiB | 1 |
| Second | 276.70 | 1474 MiB | 3 |

Each run had a 4 GiB limit. We counted how often the game finished a processing cycle in a second and how often it took longer than 50 milliseconds. The screen can show a different number of frames.

</details>

## What can I do today?

- **Play with or without mods.** Keep a clean copy for one world and a modded setup for another. Switch between them without moving files by hand.
- **Find and manage mods.** Browse packs, check for duplicate files and read the game log when something fails to start.
- **Let Lumen choose Java and adjust memory.** You can turn on automatic memory tuning for each setup. It uses information from earlier sessions. The side-by-side test and optional game client are still planned.

| Instance setup | Log viewer |
| :---: | :---: |
| ![Instance setup](website/launcher-wizard.png) | ![Log viewer](website/launcher-log.png) |

## Why use Rust if Minecraft runs on Java?

A launcher is the app you open before playing. The client is the game running on your computer. Lumen uses Rust to prepare files and start the game. Once Minecraft opens, the launcher can close to free up memory. Minecraft and its mods still run on Java.

The short version is that a better way to store data can save memory even if you keep using Java. The example below stores the same information in about 8 MB instead of 28 MB.

The longer-term plan is to find the slow step first. If preparing the landscape takes too long, try Rust for that job. If the graphics card has spare capacity, let it work out which objects are visible. Keep the original method whenever the new one is slower or changes the picture.

<a id="compare"></a>

## How Lumen compares

| | What each app helps you do | What Lumen aims to add |
| --- | --- | --- |
| [Horizon](https://github.com/horizon-rust/horizon/blob/main/docs/native-client.md) | Try a version of Minecraft built in Rust and compare graphics settings. | Keep playing the Java version with your mods. Try Rust for individual tasks, with a way back if a mod stops displaying correctly. |
| [Prism Launcher](https://prismlauncher.org/) | Manage several Minecraft installations with different mods and settings. | Check whether changing the memory limit actually helps each setup, then undo it if needed. |
| [Modrinth App](https://modrinth.com/app) | Find, build and share modpacks. | Check for slowdowns the same way across packs from different sources. |
| [Lunar Client](https://www.lunarclient.com/features) | Play with built-in mods and automatic updates. | Start with the original game and test each change separately to see which ones help. |

<a id="start"></a>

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

---

<a id="engineering"></a>

## For developers

<details>
<summary><strong>The numbers behind the Java and Rust comparison</strong></summary>

## What does a Java-to-Rust rewrite actually buy?

Suppose a backend rewrite cuts resource use by 90%. If a team changes the language, data layout and algorithm together, which change paid off? A server can save money by fitting more processes on one host. A player feels a single slow frame. Those workloads need different success criteria.

For one million pairs of integers, the Java experiment below goes from 28,000,016 bytes to 8,000,056 just by switching from records to two primitive arrays. A packed Rust vector with 8-byte elements and a 24-byte descriptor would occupy 8,000,024 bytes at exact capacity. That theoretical 32-byte gap excludes allocator overhead. It tells us to test a better Java layout before moving work across a native boundary.

## Why Rust? Where does Java spend memory?

**Rust runs the launcher.** Resolving libraries, reading manifests, hashing files and starting processes involve many resources with different lifetimes. Rust lets Lumen release file handles and buffers when their owners go out of scope. Tauri connects this code to a WebView2 interface. The launcher can exit after spawning Java, freeing its own UI resources while the game continues.

**Minecraft stays on the JVM.** This preserves the Java mod ecosystem. An array of references to small objects costs space for references, headers and alignment. Rapid allocation can trigger more garbage collections. A pause on the render path can delay a frame even when average FPS looks fine. Compare pause times with frame times before blaming GC. GPU load and chunk generation can cause similar symptoms.

</details>

<a id="spec"></a>

<details>
<summary><strong>How the planned comparison works</strong></summary>

## V1 specification • Compare one JVM change

Start with your usual settings. Change only the memory limit or the space Java uses to describe each object. Playing normally never starts a test.

1. **Isolate the scene.** V1 targets Windows x64, Vanilla 26.2 and Java 25 without mods, agents, shaders or LumenFrames. Restore a copy of the same static scene for each run. Lock the camera, weather, graphics, GC and all other settings. Exclude test logs from adaptive tuning.

2. Start a fresh game each time. Wait 60 seconds after the world loads, then take three 10-second recordings with F3 + L. Compare both settings three times, alternating which runs first. Repeat a comparison if the window loses focus, a recording repeats or over 10% of memory readings are missing.

3. **Decide.** Require a median improvement of at least 10% in client loop p99 or memory use for the selected goal, with two wins in three pairs. Allow at most 3% lower throughput and 5% higher p99 or memory use. The rate of loops over 50 ms must not rise. These are proposed acceptance thresholds.

4. Only save the new settings if you choose to and the setup has not changed. Undo restores automatic tuning too. If the measurements disagree, Lumen explains why it kept your settings.

### Acceptance examples for the proposed comparison

P99 falls by 12%, 11% and 9% with other metrics unchanged → offer the new settings. Memory falls 15% but throughput falls 6% → keep the original settings. Cancel a test → preserve the world, settings and GC history.

</details>

<a id="runtime"></a>

<details>
<summary><strong>How the planned client shares work</strong></summary>

## Target runtime • Where Java, Rust and the GPU meet

**Java owns game state.** A thin Fabric or NeoForge adapter captures static baked models, block states and atlas references after resource loading. A reload invalidates old meshes. Custom renderers, animated blocks and incompatible shader paths stay with Java. If the two paths cannot compose correctly, use the original renderer for the entire scene.

**Rust builds meshes in batches.** Send only changed chunk sections through off-heap buffers such as MemorySegment. Tag each job with a generation, discard stale results and reuse buffers only after consumers finish. Compare baseline Java, optimized Java and Rust on identical input, including transfer cost and native memory.

**The GPU filters visible geometry.** With spare GPU capacity, Vulkan compute can cull candidates and feed indirect draws without a CPU readback. Keep the CPU path if synchronization outweighs the saving, p99 rises or geometry disappears. Validate the complete shader pack separately from Vanilla before enabling this path.

</details>

<details>
<summary><strong>What happens when you press Play?</strong></summary>

## What breaks when you switch packs?

You want to try a new pack tonight and return to an existing world tomorrow. A shared mods folder can leave incompatible JARs behind. One global heap limit also assumes both worlds need the same amount of memory.

| Problem | What Lumen does | How to check |
| --- | --- | --- |
| A loader update risks an existing save | Create a separate instance from a template. Copy settings and mods while leaving saves behind. | Compare both saves folders before playing. |
| The selected JVM rejects a flag | Probe Java with the saved configuration before starting the game. | Run **Check JVM** and inspect the result. |
| An old session suggests a misleading heap size | Filter sessions by game version, Java major and profile fingerprint. | [history_filter](src/jvm.rs) |

### Follow a launch through the code

1. [`ui/api.ts`](ui/api.ts) — Select an instance and send its ID, action and locale over Tauri IPC.
2. [`src/main.rs`](src/main.rs) — Dispatch the request and resolve the selected instance.
3. [`src/engine.rs`](src/engine.rs) — Resolve game libraries and assets, prepare JVM arguments and spawn Java.
4. [`src/jvm.rs`](src/jvm.rs) — Parse local GC logs to inform the next launch when adaptive tuning is enabled.

</details>

<a id="performance"></a>

<details>
<summary><strong>Memory settings and measurements</strong></summary>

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

</details>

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
