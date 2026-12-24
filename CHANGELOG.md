# Changelog

Changes of SANJAKE (and of the `iceboerg00/larp-amd` fork before it) on top of [gamingwithhomie/larp](https://github.com/gamingwithhomie/larp).
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [0.1.5] - 2026-12-24

### Added

- **Shader compiler optimizations.** Ported Vodka value placement (`ActivateRays` RDNA 2 register-pressure control) and heavy bitcode passes (`fuse_cbuffer_rows`, `fuse_same_cond_diamonds`, `sink_and_rematerialize`), Clancy LICM, memory-fence coalescing, uniform wave folding, bounded-loop simplification, wave-wide reflections and optional shadow atlas layout, plus Victory Bogdy AMD branch transformations.
- **Pipeline seeding.** Shipped drawn (2,403) and quad-mask (283) pipeline keys for Series X 1.0.2.1 (`SANJAKE_SEED_PIPELINES=0` to disable) to warm pipelines before local caches populate and eliminate PSO compilation hitches.
- **GPU & runtime architecture.** Added Clancy descriptor stripes (1,024 locks), Victory Bogdy GPU frame-span timestamping and AMD upload options, scoped copy barriers, queue coalescing, unchanged buffer unlock skipping, and title CPU detours (CAS add, fast scan, job ring and PSO cache).

### Fixed

- **Ray-tracing VRAM growth.** Added `SANJAKE_RT_TRIM_LIVE` (default on) and empty RT slab trimming under VRAM pressure to prevent ray-tracing pool accumulation over long sessions. `SANJAKE_RT_COMPACT_PREBUILT` is available opt-in (`=1`) with COM barrier cleanup and per-frame budget caps.
- **D16_S8 depth bias.** Scaled `DepthBias` by 256 when title `D16_S8` depth buffers are hosted as `D24_UNORM_S8_UINT` (`SANJAKE_D16_BIAS=0` to disable), fixing headlight shadow ripples.

### Changed

- **Memory & lock contention.** Adopted SplitMix64 texture-event sharding, lock-free paged `RangeSet` for `WC_HEAPS`/`COHERENT` regions, tuned ReadBack/Shared heap sizes and idle read-pool caps on 16 GiB hosts, and skipped NVIDIA `DXCache` probing on AMD adapters.

## [0.1.4] - 2026-12-22

### Added

- Run repeated benchmarks with an optional warmup from the launcher. The report separates interrupted runs and shows median FPS and variability.
- Replay seven VIrage routes and compare recorded videos. Route playback requires Python 3.11 or later. Visual comparisons also require FFmpeg, OpenCV and NumPy.

### Fixed

- The small F9 panel now counts extra frames reported by XeSS instead of repeating the game's frame rate.
- The submission thread can wake when the last pending heap copy completes. Long-frame diagnostics now separate waits for lighting and phase 11.

### Changed

- Updated DirectStorage caching, CPU work scheduling and high-resolution frame pacing.

- Adapted texture streaming and CPU optimizations from [Vodka 0.8.1](https://github.com/skuza-oss/vodka/tree/da4549a) and [Clancy 1.11.0](https://github.com/ka1qux/clancy-larp/tree/5f75983). Texture layouts and upload footprints are cached, private mip reads bypass a copy, and shadow refresh reuses scratch storage.
- On tight VRAM budgets, sparse tiles use dedicated 16 MiB heaps. Windows commit pressure reduces the idle mip cache. Optional settings control geometry chunks, alias packing and manual budget tracking.
- Shader translation tries the newest lane condition first and retries in the original order if the table fills. Oversized trail and scattering dispatches run in parts. Updated MSAA resolve checks, mip bias filtering and frame generation resource lifetimes.
- Added temporary startup workers for warm caches, incremental DXIL release, empty texture heap reuse, split lighting with mirror filter preservation and an independent MVFG depth pass.

## [0.1.3] - 2026-12-19

### Changed

- The Play bar shows the current graphics settings and active frame generation. Upscaling modes show internal dimensions for the selected output resolution.
- Launcher sections stay expanded and individual options use dropdowns again. Settings tabs stay at the top and Play remains available while scrolling outside Home.
- The launcher home page now offers Xbox Series X/S, resolution, upscaling method and quality, and frame generation controls.
- Streaming now keeps the native pool and scales category budgets by default. The cache evicts cold textures before reused ones, and AMD memory pressure limits cache retention. Moving ray-tracing structures update every frame to keep shadows aligned. On cards with a budget below 10 GiB, geometry uses smaller mappings and optional copies leave more space for streaming. FSR 4 uses the game exposure. Adapted from VIctory Bogdy 2.5.0 and observed 2.7.0 behavior.
- Benchmark timeouts now exclude the initial pipeline hold. The runner waits for input to be released before sending Enter once.

## [0.1.2] - 2026-12-19

### Added

- **Launcher updates.** **Support → Updates** shows the installed version, checks GitHub for a newer release on startup (the **Test builds** toggle includes pre-releases), and when one is available offers **Update to vX**: it downloads the Windows zip, verifies the published SHA-256, installs over the release folder keeping saves, settings, cache, mods and downloaded DLLs, and offers to restart the launcher. Source trees are not overwritten.

### Changed

- Add an opt-in Vodka streaming policy (`SANJAKE_NATIVE_STREAM_POOL=1`) that preserves the native pool while scaling category limits. Explicit and managed budgets take precedence.
- Scale streaming category budgets with the live pool, reuse available texture heap space after refusals and prefetch small shader families on first draw.
- Set `stream_pressure = 0` in options.ini to keep the requested texture detail at every distance under memory pressure. This can increase VRAM usage.
- Streaming pressure now preserves the nearest texture band, including on roads. Manual texture detail settings still apply.
- Experimental, disabled by default after a route 1 regression. With `SANJAKE_ADAPTIVE_HEAPS=1`, card buffer heaps adapt to available VRAM. After memory pressure, streaming waits for a second of sustained headroom before expanding again.
- Set `rt_minimize = 1` in `options.ini` to request lower memory use for static ray tracing structures. This can increase traversal cost. Streaming reserves 12% or at least 512 MiB below a 7,680 MiB local budget.
- VRAM budget cuts take effect immediately. After a cut, recovery starts after three seconds and adds up to 512 MiB per second. Small cards release spare heaps after five seconds and use smaller streaming blocks.
- Pipeline retention pauses below 4 GiB of available commit. Set `SANJAKE_KEEP_DRAWN_PIPELINES=0` to disable retention. Use `SANJAKE_RT_MINIMIZE=1` to test smaller static ray tracing structures.
- Paging waits now check fence completion periodically. Scoped copy barriers are opt-in again.
- Under pressure, idle sparse tiles are released sooner and the streaming pool stops borrowing above target.
- Ray tracing replacements clamp negative ray start distances and stop long candidate walks at 4,095 candidates. This can change hits in dense scenes.
- AMD shader translation preserves uniform wave broadcasts on Windows and handles NaN and infinity before RDNA 4. The first run rebuilds the shader cache.
- Series S now starts with up to 2,000 MiB of automatic streaming budget on 7-8 GiB Radeon adapters. Manual budgets still take precedence. Radeon can submit smaller independent batches earlier on CPUs with up to 12 threads.
- Benchmark replay no longer forces synchronous saves (`SANJAKE_ASYNC_SAVES=0`) by default; an explicit value is still respected. Reports of blocked or incomplete replays (`STOPPED`, `EXITED`, `CLOCK_STALLED`, `TIMEOUT`, `GPU_FAILURE`) omit gameplay FPS instead of averaging frames from a blocked camera.
- Benchmark logs record the entry and return of game save calls with blob sizes, calculated space, remaining quota and HRESULT, without save contents.
- **Release notes are taken from the changelog.** The release workflow builds the GitHub Release body from `CHANGELOG.md` and `CHANGELOG.pt-BR.md` and fails before building if the section for the tag is missing; CI checks the current version.

### Fixed

- Play Now recognizes game folders with accented characters or square brackets on Windows PowerShell 5.1.
- Play Now reports startup failures and keeps the launcher open if the game fails to start or exits within the first second.
- Benchmark automation sends Enter once. Supported mapped heaps now honor `SANJAKE_HEAP_DIRECT=1`.
- A benchmark replay whose route clock stops while frames keep presenting now ends promptly as `CLOCK_STALLED` instead of running until the harness timeout.
- **Low texture quality while driving.** Ported streaming fixes from the reference forks: the loaded-level watcher now visits every pending texture in rotating batches instead of only the lowest 256 addresses, so higher addresses no longer stay clamped to coarse mips; a full streaming pool with no refusals now counts as calm so pressure recovers after a peak (`SANJAKE_STREAM_FULL_POOL_CALM=0` restores the old hold); budget refusals absorbed by the elastic budget no longer count as shortage, and the card past its VRAM budget now raises pressure to avoid Windows paging; an incomplete in-place mip change no longer replaces a complete texture. Recently kept mip textures are held back from the kept-mip trims on AMD cards with a 12 GiB or larger budget (`SANJAKE_TEX_KEEP_RECENT`, floor `SANJAKE_TEX_KEEP_FLOOR_MB`).
- **Blurry textures under upscaling.** `SANJAKE_MIP_BIAS` / `mip_bias` (Settings → Image, `auto`, `auto-soft` or a number) now actually reaches title-created samplers and follows the active DLSS/FSR render scale; it was previously wired out and always resolved to zero.
- **Models stuck at low LOD.** `object_detail_distance` is now exposed on the F10 Picture page and held every frame through the title's LOD start-up resets, so the chosen object detail distance is no longer replaced by the title's 1.0/0.0 writes. Ported from larp/clancy-larp/kelvaroq.
- The launcher now prevents camera speed from lowering incoming texture detail on supported builds. Set `no_speed_drop = 0` in `options.ini` to restore the original behavior. VRAM pressure can still reduce detail.
- **Launcher profiles leaving PS5 Pro settings behind.** Choosing Desempenho, Equilíbrio, Qualidade, Leve, Balanceado, Alto or Para este PC now restores the game graphics keys set by the PS5 Pro profile (global illumination, reflections, water, BVH, ray-traced shadows, tessellation and the rest) to the title's defaults before applying the profile, instead of keeping the heavier PS5 Pro values.

### Notes

- Validation on the RX 6650 XT showed no repeatable gain from heap write grouping in Performance or Quality; that grouping was reverted.

## [0.1.1] - 2026-12-18

### Added
- **Benchmark recording, replay and report.** Under **Support → Benchmark**, **Start benchmark** opens the game with the current preset, records a camera route and measures frames and memory; the result is saved when the game exits or the chosen duration ends. **Replay benchmark** reproduces a saved route in the engine. The report shows average, 1% low and 0.1% low FPS, frame times, RAM/VRAM usage and GPU utilization, and appears in the launcher as soon as the game closes.
- **Modified FSR 4.1 (INT8).** Under **Settings → Image**, the FSR version row now has a dropdown with every modified build published in the OptiScaler Extras repository (RX 6000 / RX 7000, Exact / Lossy, Lite / Full), with the newest matching build marked as recommended. Downloading checks the SHA-256 published by GitHub, installs the DLL into `bin\fsr-modified`, selects it automatically and shows it as downloaded and in use. Modified and standard FSR are mutually exclusive: selecting **Disabled (standard FSR)** or any standard version disables the modified build, and the download button shows **Downloaded** when that modified version is already in use.
- **Intel XeSS frame generation download.** The Support component check offers **Get it** when the XeSS frame generation DLLs are missing: it downloads Intel's SDK 3.0.2 (~77 MB), checks the SHA-256 and Intel Authenticode signature, and installs `libxess_fg.dll` and `libxell.dll` into `bin\xess`. `tools\fetch-deps.ps1` and the release package also include the XeSS folder.
- **16x anisotropic filtering toggle.** **Settings → Image → Anisotropic filtering 16x** switches the option as a simple on/off control (off by default keeps the game's own 2x–8x filtering; on forces 16x with a small GPU cost).

### Fixed
- **Launcher configuration files with accented text.** Matching keys in `options.ini`, `launcher-ui.ini`, `settings.ini` and `bindings.ini` no longer slices a UTF-8 character in the middle, which could crash the launcher when comments or headers contained accented characters.

### Notes
- The modified FSR DLL is an unsigned third-party build from OptiScaler Extras; do not use it in online games with anti-cheat.
- Intel XeSS frame generation is downloaded on demand from Intel's official release and is not bundled by default.

## [2026.12.06-amd-4.3-test1] - 2026-12-06 (pre-release)

Test build for AMD Radeon RX 6000 (RDNA 2), on top of 2026.12.05-amd-4.2. Shader recompile: yes.

### Fixed
- RX 6000: the AMD crash fix (`heap_first_lane`) only in pixel shaders; in compute shaders the first
  thread's texture index went to every thread (crashes with damage effects and in cutscenes, #13;
  probably the green water and lights) (5d7f95f).
- RX 6000: compute 3e28ebd6128bd351 (first-cutscene crash) has its heap indices marked non-uniform,
  on by default on RX 6000; `SANJAKE_HEAP_NONUNIFORM` / `heap_nonuniform` to change the list (39da78c).
- A second descriptor heap keeps its table until the GPU has run the list (22dd01b, from
  gamingwithhomie/larp a3eef66).
- Unfilled indirect draw and mesh records run empty; direct mesh dispatches are capped (e670613,
  from gamingwithhomie/larp 037e2b7).
- Boat mission: no hang after the binoculars scene (a128ae1, from gamingwithhomie/larp PR #103).
- Pipeline wait no longer drops one-time colour-table and skin draws (fea84bb, from
  gamingwithhomie/larp c048b3a, #335).
- The device-removed data is logged before a crash stops the game (464871e).

### Added
- First-person view: F7 or the F10 menu (1337ebc, from gamingwithhomie/larp PR #86).
- F10 menu: mouse and keyboard (Darner) on and off (464871e).
- Frame generation without the HUD in the generated frames (d2a20de, from gamingwithhomie/larp
  PR #84); off by default in the package (`fg_hudless`) after a crash report (#56).
- `SANJAKE_DSP_GAIN` and `SANJAKE_DSP_CONVOLVE=0` against crackling sound (e49298a).
- Package: launcher options Pipeline wait, CPU cores, Shader compile threads; `options.ini` keys
  `pipeline_wait`, `cpu_cores`, `compile_threads`, `heap_nonuniform`, `fg_hudless`, `leave_out`.

## [2026.12.05-amd-4.2] – 2026-12-05

Back to the base that worked: **2026.12.05-amd-3 with the RX 6000 fix of test build 3**. amd-4 and
amd-4.1 (upstream v1.1.0 merged) left characters drawn as their hair alone for some players and are
withdrawn; their changes come back one at a time once that is found. Built on gamingwithhomie/larp
v1.0.10.

### Fixed
- **AMD Radeon RX 6000 (RDNA 2) crash** ("device removed", exit -2005270523) a few seconds after
  entering the world: descriptor heap indices are read as one value for the wave before their handle
  is made (`heap_first_lane`, `SANJAKE_HEAP_FIRST_LANE`). On by default on RX 6000 (AMD cards without
  byte offset views); `on` in `options.ini` (or the launcher) also on other AMD cards, which helped an
  RX 9000 that crashed at the gun shop. Found and measured on an RX 6750 XT by a tester.

### Added
- **Launcher** (`launcher.cmd`): a window to pick the console, frame rate, the AMD crash fix, mouse and
  keyboard, shader wave width, FSR frame generation version and GPU crash data, then start the game;
  it can also zip the logs for a bug report. Everything is kept in `options.ini`.
- `logs\system.log` at each start: graphics card and driver, CPU, RAM, Windows (no user names).
- `mesh_counts = exact` (`SANJAKE_MESH_COUNTS`), a test switch ported from Darner; off, it did not fix
  the RX 6000 crash.

## [2026.12.05-amd-3] – 2026-12-05

Same `sanjake.exe` as 2026.12.05-amd-2; the package changes.

### Added
- **`gpu_debug = on`** in `options.ini` (`SANJAKE_D3D12_DRED=1`): for each list of commands the runtime
  keeps how far the card came and the shader programs it ran, so a crash ("device removed",
  "device hung") names them in `logs\play.log` instead of "no breadcrumbs". Costs some speed;
  turn it on only to send a log of a crash. Off by default.

## [2026.12.05-amd-2] – 2026-12-05

Based on gamingwithhomie/larp up to **v1.0.10**.

### Added
- **Darner mouse and keyboard** as an option (`darner_mouse = on` in `options.ini`, or `SANJAKE_MNK=1`):
  the mouse turns the camera 1:1 instead of emulating the right stick; mouse buttons follow the seat
  (on foot, driving, flying). Click into the window to capture the mouse, **F6** lets it go and takes it
  back, **[** and **]** change the sensitivity. Off by default; when on, the built-in mouse and keyboard
  is not used. Port by IndianStalker of Darner's code (GPL-3.0).
- **`bindings.ini`** beside `series-x.cmd` is read for the Darner keys without a switch
  (`SANJAKE_MNK_BINDINGS` still wins). The package ships one with Darner's defaults.
- **Borderless fullscreen** in the F10 menu (on/off, takes effect at once, `SANJAKE_BORDERLESS`).
  Alt+Enter still switches.
- **FSR frame generation version** can be pinned: `fsr_fg_version = 3.1 | 4.0` in `options.ini`
  (`SANJAKE_FSR_FG_VERSION`). A pin the runtime refuses falls back to its own pick.
- **`SANJAKE_FSR_VERSION=3`** pins the FSR upscaler to 3.1.6 (from gamingwithhomie's `amd-test`).
- `options.ini`: `wave_lanes`, `darner_mouse`, `fsr_fg_version`.
- The pipeline progress panel says that you can continue once the pipelines are compiled.

### Changed
- **English is the default language.** The OS language only when asked for (`SANJAKE_LANGUAGE=auto`);
  any language can still be picked in F10.
- Merged gamingwithhomie/larp v1.0.7 to v1.0.10: water surface mosaic fix, letterbox/pillarbox on
  16:10, 21:9 and 32:9 monitors, faster pipeline prewarm, indexed DirectStorage checks, phone call
  audio, custom resolution fix, 7 UI languages, smoother built-in mouse look, stable shader cache keys
  across line endings.

### Fixed (AMD Radeon)
- **Faces and water:** compute programs that a card with 64-lane waves refused to translate (they were
  dropped, 14 dispatches per frame) are now tried without their early-outs and skips, and, if still
  refused, translated with the forms for 32-lane waves that are tested on NVIDIA. Every program that
  translated before stays as it was.
- Four replacement shaders made for 32-lane waves declare `WaveSize(32)`, so an AMD card runs them as
  NVIDIA does.
- **BVH builder atomic UAV fences** on AMD (`SANJAKE_BVH_FENCES=0|1` overrides; from gamingwithhomie's
  `amd-test`, a port of VIctory-Belobug-AMD / Darner).

### Notes
- Use the **complete ZIP**: `bin\sanjake.exe` belongs to the `bin\shader-replace` of the same package.
- The first start translates every shader once (20 to 30 minutes).
- Known: with frame generation on as a Series X, the HUD wobbles (it goes through the interpolation);
  as a Series S it does not.
- Tested on an AMD Radeon RX 7800 XT (RDNA 3) with ray tracing on.

## [2026.12.05-amd-fix] – 2026-12-05

Based on gamingwithhomie/larp `1c2a608` with its changes up to `d5656ef3`.

### Fixed (AMD Radeon)
- **Black picture:** the descriptor heap is 1,000,000 views on every card, as on NVIDIA. On AMD it was
  2,097,152, while the replacement shaders have the slots of a 1,000,000-view heap built in (the null
  slots 606,782 and 999,999 and the heap view at 606,783): lighting and ray-traced shadows read other
  views and the picture came out black. `SANJAKE_VIEW_HEAP=uncapped` keeps the larger heap.

### Added
- `SANJAKE_HOST_MAX_WAVE` (32 or 64): the wave width the shader translator assumes; the card's widest by
  default.

### Notes
- The first start translates every shader once.
- Tested on an AMD Radeon RX 7800 XT (RDNA 3) with ray tracing on.
