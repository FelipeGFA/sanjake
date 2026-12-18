# Frequently Asked Questions (Community Q&A)

Answers to the most common questions from Reddit and GitHub Issues.

---

### 1. Why is `sanjake`'s RAM usage (~10 GB) and FPS so much better than earlier builds? How does it handle UMA?
Console titles expect a 16 GB **Unified Memory Architecture (UMA)** where CPU and GPU share the same physical RAM. Earlier layers spent heavy CPU/PCIe time comparing, guarding, and mirroring memory pages every frame. `sanjake` avoids that overhead in four ways:
1. **Direct Graphics Heap Feed (`heapfeed.rs`):** Feeds the title's graphics heap (`0x10340000+0xae00000`) into a single GPU buffer over the async copy queue at title announcements — no page guards, no byte-by-byte CPU diffing, and no readbacks.
2. **D3D12 Tiled / Reserved Resources (`sparse.rs`):** Ray-tracing acceleration structures (BVH), triangle position pools, and streamed geometry use hardware tiled resources (`Tier 2+`), mapping physical VRAM tiles only where used.
3. **Pooled Placed Textures (`texheap.rs`):** Cuts textures from 64 MB `D3D12MemAlloc` heaps within your GPU's VRAM budget.
4. **Disk-Backed PSO Release (`pipeline/make.rs`):** Unasked graphics pipelines are compiled once to disk blobs and immediately freed from host RAM — saving **~11.7 GB of system RAM** compared to keeping all ~95,000 PSOs resident!

---

### 2. Is Ray Tracing on by default? What resolution does `series-s` vs `series-x` run at?
- **Ray Tracing:** **Yes!** Hardware Ray Tracing (DXR `Tier 1.1+` via `bvh.rs` / `rt.rs`) is **enabled automatically** in both `series-s` and `series-x` whenever your GPU supports hardware ray tracing.
- **Resolution:**
  - **`series-s.cmd`** outputs a `1920x1080` picture (upscaled via DLSS or FSR from internal render scale, e.g. 720p at Quality or 540p at Performance).
  - **`series-x.cmd`** outputs a `3840x2160` (4K) picture (upscaled via DLSS or FSR from internal render scale, e.g. 1440p at Quality or 1080p at Performance).
  - When you press **`Alt + Enter`** for Borderless Fullscreen, the window stretches cleanly to fill your monitor.

---

### 3. How do I go Fullscreen?
- Press **`Alt + Enter`** at any time in-game to toggle Borderless Fullscreen.
- Or, in Enhanced `sanjake.exe`, add `$env:SANJAKE_DISPLAY_MODE = 'borderless'` inside `Sanjake\bin\launch.ps1` to start in Borderless Fullscreen automatically every time.

---

### 4. I don't see `series-s.cmd`, `series-x.cmd`, or `configure.cmd`!
Two possibilities:
1. **Windows hides file extensions by default:** Look for files simply named **`configure`**, **`series-s`**, and **`series-x`** (with gear/command icons) in your `Sanjake\` folder.
2. **You downloaded only the GitHub source ZIP or standalone `sanjake.exe`:** GitHub only hosts the open-source `sanjake` code and `sanjake.exe` binary. You must extract the base Sanjake runtime folder first (which contains `configure`, `series-s`, `series-x`, `bin\dlss`, `bin\fsr`, and `bin\shader-replace`), then place the Enhanced `sanjake.exe` inside **`Sanjake\bin\`**.

---

### 5. Do I still need NVIDIA Profile Inspector? Why did Profile Inspector not stop my crashes?
- **With Enhanced `sanjake.exe`:** **No** — just run `& "C:\path\to\Sanjake\bin\sanjake.exe" nv-profile --mb 2048` (or `1024` on 8 GB GPUs) once from an **Administrator PowerShell**.
- **Why manual Profile Inspector failed for many people:** Early guides copied from older builds told users to add `victory.exe` in step 10 instead of **`sanjake.exe`**! Because the executable is named **`sanjake.exe`**, adding `victory.exe` leaves `sanjake.exe` at the default 512 MiB heap (our startup `[advisor]` warns you if `sanjake.exe` is still at 512 MiB).
- **Manual NVIDIA Profile Inspector steps (if using stock `sanjake.exe`):**
  1. Open `nvidiaProfileInspector.exe`, click **Create new profile** (sun/star icon), name it `sanjake`.
  2. Enable the **Show unknown settings** filter icon (top bar) so hidden driver hex keys appear.
  3. Find **`0x001ABC0F`** and set it to **`0x80000000`** (2 GB, for 12 GB+ GPUs) or **`0x40000000`** (1 GB, for 8–10 GB GPUs).
  4. Click **Add application to current profile** and select **`Sanjake\bin\sanjake.exe`** *(NOT `victory.exe`!)*.
  5. Click **Apply changes** (top right).

---

### 6. Why does my game crash after 5–10 minutes on an 8 GB GPU (e.g., RTX 3070 Laptop / 4060), or have random frame drops while driving?
- **Crashes after 5–10 minutes:**
  1. Verify the NVIDIA shader heap (`0x001ABC0F`) is actually applied to **`sanjake.exe`** (`& "C:\path\to\Sanjake\bin\sanjake.exe" nv-profile` should say `1024 MiB` or `2048 MiB`, not `512 MiB`).
  2. Launch with **`series-s.cmd`** and leave **`stream_budget = default`** in `Sanjake\options.ini`: on cards under 10 GiB sanjake already lowers the streaming budget to a third of the card's memory (about 2500 MB on an 8 GB card; `play.log` says `the title's pool budget lowered from ...`). Do not set it lower: a starved stream budget leaves textures missing or popping in late and can crash during scripted streaming waits.
  3. Press **`F10`** in-game and set **Texture Detail** to **`-1`** if VRAM still hits 100%.
  4. On 16 GB RAM PCs, make sure your Windows **Pagefile (Virtual Memory)** is enabled on an SSD (System Managed or 16–32 GB).
- **Stutters / frame drops in new areas:**
  - Ensure the game and `Sanjake\cache` are on an **NVMe SSD** (not an HDD).
  - After updating GPU drivers, delete `Sanjake\cache` once so pipelines rebuild cleanly for the new driver.

---

### 7. Copying saves crashed Sanjake or started a new game from scratch!
- **Started from scratch:** You must copy **both** `saves\` **and** `storage\` into `Sanjake\data\7952987A\` (so you have `Sanjake\data\7952987A\saves\` and `Sanjake\data\7952987A\storage\`), with no extra nested folder.
- **Crashed on launch after copying:** Do **NOT** copy `settings.ini` or `temp\` from Darner/VIctory — only copy the **`saves`** and **`storage`** folders! Delete `Sanjake\data\7952987A\settings.ini` if you accidentally copied another port's settings file.

---

### 8. Is FitGirl's repack the same as the raw/CyberLeek files? Does `sanjake` work with both?
Yes — once unpacked, both contain the same Xbox Series `game_scarlett_master.exe` (`b99f876b...`) and `.rpf` files. Just make sure `<game_dir>\data\ttdb\graphics\ttdb_graphics.ttpf` (`34,411,776` bytes) is present and intact (if you paused/resumed your torrent, run a **Force Recheck** in qBittorrent).

---

### 10. Why do textures stay low-detail/blurry for a while after loading?
- The title's streamer upgrades only a limited number of texture detail levels per frame; the title's own default is **5**. The setting is **F10 → Picture → Texture upgrades a frame** (`texture_upgrades_a_frame` in `settings.ini`).
- In one matched live test on v1.3.0 (RTX 3090, 3440×1440, Series X, same street view and camera), the foliage and facades at the default stayed coarse until about **35–45 s** after gameplay began; with **40** the same view was sharp by about **20 s**. So a higher value can shorten the low-detail phase, but how much depends on the scene and how many textures are pending, and moving into a new area starts the newly seen assets coarse again.
- Cautions: higher values use more card memory and GPU time. The frame-rate cost was not cleanly measured here, so treat it as "small but real", not free. On a smaller card, try **10** and watch the VRAM row in F9 rather than raising it blind; if the pager is already near its budget, a higher value can push streaming into eviction. This is the title's per-frame cap, not `stream_budget`; if VRAM is full, lower **Texture Detail** instead, and leave `stream_budget = default` (a manual value below the automatic one starves streaming and makes textures stay low-detail or pop in late). If detail is low only while pipelines are still compiling at launch, that is the one-time pipeline warm-up, not this setting. If it returns after leaving and re-entering an area, check `kept_mips_mb` (leave it `default`; a tiny value like `16` throws away the mip cache that avoids re-reading those levels).

---

### 9. Where did the source code come from, and what if I don't trust prebuilt `.exe` files?
- The original `src.zip` (`commit 1c2a608`, `GPL-3.0-or-later`) was published by CNF in Fluxer announcements.
- The [`stock-original`](https://github.com/gamingwithhomie/larp/tree/stock-original) branch is the **exact, unmodified** source archive.
- Every single line added in our Enhanced Fork (`main`) is public and auditable via GitHub commit diffs. If you never run prebuilt `.exe` binaries from the internet (good security practice!), simply install Rust + Visual Studio C++ Build Tools + Windows SDK and run `cargo build --release -p sanjake` yourself.
