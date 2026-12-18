# Setup, Quick Start & Save Migration Guide

> **Important:** This repository contains **only** the open-source `sanjake.exe` compatibility layer (`GPL-3.0-or-later`). It contains **no** game files, assets, or proprietary SDK DLLs.

---

## 1. Prerequisites & Folder Layout

To run the game, you need **two things**:
1. **Your unpacked game folder** containing `game_scarlett_master.exe`, the `.rpf` archives (`appdata0.rpf`, `common.rpf`, `levels.rpf`, etc.), and `data\ttdb\graphics\ttdb_graphics.ttpf` (`34,411,776` bytes).
2. **The full Sanjake runtime folder** (which includes `configure.cmd`, `series-s.cmd`, `series-x.cmd`, `options.ini`, `bin\dlss\`, `bin\fsr\`, `bin\shader-replace\`, and `bin\SDL3.dll`).

> [!WARNING]
> **Do not run `sanjake.exe` in an empty folder!**
> Downloading *only* `sanjake.exe` from GitHub Releases without the base Sanjake folder structure will fail immediately with:
> `Error: no replacement shaders: none of these folders exists: ...\shader-replace`
> Always extract the base Sanjake package first, then copy the enhanced `sanjake.exe` into `Sanjake\bin\sanjake.exe` (overwriting the existing file).

Expected `Sanjake\` folder layout:
```text
Sanjake\
├── configure.cmd
├── series-s.cmd
├── series-x.cmd
├── options.ini
├── controls.ini          (optional — see docs/controls.example.ini)
├── game-dir.txt          (created by configure.cmd)
├── mods\                 (optional — drop .dll / .asi trainers here)
├── mfg\                  (optional — drop MFGUnlocker winmm.dll here)
└── bin\
    ├── sanjake.exe          <-- replace this with the Enhanced release binary
    ├── launch.ps1
    ├── SDL3.dll
    ├── dlss\
    ├── fsr\
    └── shader-replace\
```

---

## 2. Step-by-Step First Launch

### Step 1 — Point Sanjake to your game folder
Double-click **`configure.cmd`** inside your `Sanjake\` folder and select your unpacked game directory (the folder containing `game_scarlett_master.exe`). This writes `game-dir.txt`.

### Step 2 — Apply the NVIDIA Shader Heap Fix (NVIDIA GPUs only)
By default, NVIDIA's D3D12 driver limits the shader heap to **512 MiB**, which causes **`exit -2005270523` (`0x887A0005` Device Removed)** right after the loading screen.

With the Enhanced `sanjake.exe`, you **do not** need NVIDIA Profile Inspector. Open **Windows PowerShell as Administrator** and run **one** line (replace the path with your actual `Sanjake\bin\sanjake.exe` path):

- **For 12 GB+ VRAM cards** (RTX 3060 12GB, 3080 12GB, 3090, 4070+, 5070+, 5080, 5090):
  ```powershell
  & "C:\path\to\Sanjake\bin\sanjake.exe" nv-profile --mb 2048
  ```
- **For 8–10 GB VRAM cards** (RTX 3060 Ti, 3070, 3070 Ti, 3080 10GB, 4060, 4060 Ti 8GB):
  ```powershell
  & "C:\path\to\Sanjake\bin\sanjake.exe" nv-profile --mb 1024
  ```

*(You can check the current setting anytime without admin rights using `& "C:\path\to\Sanjake\bin\sanjake.exe" nv-profile`.)*

### Step 3 — Laptop / Dual-GPU Users: Force Dedicated GPU
If your PC has both an Intel/AMD integrated GPU and a dedicated NVIDIA/AMD GPU, Windows may route `sanjake.exe` to the integrated GPU, causing **`exit -1073740791` (`WaterTarget`)** on startup:
1. Open **Windows Settings > System > Display > Graphics**.
2. Click **Add desktop app** and select `Sanjake\bin\sanjake.exe`.
3. Set GPU preference to **High Performance** (your dedicated RTX / Radeon GPU).

### Step 4 — Choose `series-s.cmd` or `series-x.cmd` by VRAM

| GPU VRAM | Recommended Launcher | Recommended `options.ini` | Recommended `F10` Menu Settings |
|---|---|---|---|
| **16–32 GB** (RTX 4080/4090/5070 Ti/5080/5090, RX 7900/9070 XT) | `series-x.cmd` | `stream_budget = default` | DLSS/FSR Quality, Frame Gen 2x–4x, Reflex On |
| **12 GB** (RTX 3060 12GB, 4070, 5070, RX 6700 XT / 9060 XT) | `series-s.cmd` *(or `series-x.cmd` w/ budget)* | `stream_budget = 3000` (if Series X) | DLSS/FSR Quality or Balanced, Frame Gen 2x |
| **8–10 GB** (RTX 3070, 3070 Ti, 3080 10GB, 4060 Ti 8GB) | **`series-s.cmd`** | `stream_budget = default` (auto ≈2500 on 8 GB) | DLSS Quality or Balanced, Frame Gen 2x, Texture Detail Default/-1 |
| **6 GB** (RTX 2060, 3060 Laptop, 4050 Laptop — *tight!*) | **`series-s.cmd`** | `stream_budget = default` (auto ≈1700–2000 on 6 GB; do **not** set it lower) | DLSS Performance, Texture Detail -2, close browsers/overlays |

> [!WARNING]
> **Don't slash `stream_budget` on small cards.** Left at `default`, the title keeps its own streaming budget (just under 4000 MB with `series-s.cmd`, just under 6000 MB with `series-x.cmd`). On cards with less than 10 GiB of dedicated VRAM, sanjake lowers it automatically to a third of the card's memory (or of the process's current card budget, whichever is smaller), and `play.log` says so: `streamed memory: the title's pool budget lowered from N MB to M MB`. A manual value far below that starves streaming. Textures and models stay low-detail, missing, or pop in late. To save VRAM on a 6 GB card, lower **Texture Detail** in `F10`, leave `kept_mips_mb = default` (a tiny value like `16` disables the kept-mip cache), and close other GPU-heavy apps instead.

#### RX 6600 (8 GB) on Linux with Proton and Mesa RADV

If the card fills during play, try putting command buffers in system RAM. For a Steam launch, set `RADV_PERFTEST=nosam %command%` in **Launch Options**. For a shell launch, prefix your usual Series S command with `RADV_PERFTEST=nosam`. If you already set `RADV_PERFTEST`, add `nosam` to its comma-separated list. An explicit `sam` takes priority on Mesa 26.2.7.

Tests used a custom Sanjake build on an RX 6600 and Mesa 26.2.7. In two pairs of fresh launches, the setting freed 696 and 724 MiB of game VRAM. The GPU read the buffers over PCIe. Median frames took 2.1 and 1.8 ms longer.

If this leaves room on the card, try `stream_budget = 3200` in `Sanjake/options.ini`. This is a limit on streamed textures and geometry. In one Series S save at 1080p with FSR 4 Performance and texture detail two levels down, the game used about 2,742 MiB of that allowance. On two 15-minute walks with the same inputs, raising the limit from 2,500 to 3,200 MiB reduced the number of frames taking at least 100 ms from 14 to 5. Whole-card use peaked at 6,781 of 8,176 MiB with the higher limit. To revert, restore your previous budget and remove the `nosam` option.

> [!NOTE]
> **Do I always launch via `series-s.cmd` or `series-x.cmd`?**
> Yes! Do **not** double-click `sanjake.exe` directly — `series-s.cmd` and `series-x.cmd` set `SANJAKE_CACHE_DIR`, `SANJAKE_DATA_DIR`, `SANJAKE_DLSS_PATH`, and `SANJAKE_FSR_PATH`. You can right-click `series-s.cmd` or `series-x.cmd` and click **Send to > Desktop (create shortcut)** for one-click launching.

### Step 5 — Wait for Shader Precompilation at Startup!
On first launch (or after clearing `Sanjake\cache`), **all keyboard, mouse, and controller input is intentionally held** until the pipeline compilation counter at the top of the window reaches 100%. Once `play.log` prints:
```text
pipelines: every queued one is made, the title gets its input
```
your controller, keyboard, and mouse will immediately work!

---

## 3. Updating GPU Drivers or `sanjake.exe` (Clearing Shader Cache)

Whenever you:
- Update your **NVIDIA or AMD GPU driver**, OR
- Update `sanjake.exe` to a version with shader translator fixes (such as the **AMD `amdxc64` crash fix**),

**delete the `Sanjake\cache` folder** before launching! Old cached DXIL/pipeline blobs will otherwise continue to be loaded and can cause stutters or repeat crashes. *(Deleting `Sanjake\cache` never touches your saves — saves live in `Sanjake\data`.)*

---

## 4. Migrating Game Saves (Darner / VIctory / FoxHound ↔ Sanjake)

Saves are **100% compatible** across Darner, VIctory, FoxHound, and Sanjake because they all use the same Xbox save container format — **as long as you copy BOTH `saves` and `storage` into the exact folder level**:

1. **Close the game completely.**
2. Open your source save directory:
   - **Darner:** `%LOCALAPPDATA%\darner\data\7952987A\`
   - **VIctory / FoxHound:** `%LOCALAPPDATA%\victory\data\7952987A\`
3. Copy **both** the **`saves`** folder and the **`storage`** folder.
4. Paste them directly into **`Sanjake\data\7952987A\`** so the final paths are:
   - `Sanjake\data\7952987A\saves\`
   - `Sanjake\data\7952987A\storage\`

> [!IMPORTANT]
> If you only copy `saves` without `storage`, or accidentally create an extra nested folder (`Sanjake\data\7952987A\7952987A\saves`), the game will treat the profile as empty, start from scratch, and overwrite it! Always keep a backup copy first.

---

## 5. Using `sanjake` Inside AmericasLauncher (Optional)

Sanjake does not require an external launcher, but if you want to build and launch this fork from **AmericasLauncher** (credit to `u/xI_AM_AFRICAx`):

1. Close **AmericasLauncher**.
2. Open `<AmericasLauncher>\Data\runners.json` in Notepad.
3. Add a comma `,` after the last `}` entry before the closing `]`, and add:
   ```json
   {
     "id": "sanjake",
     "name": "Sanjake (Enhanced)",
     "gitUrl": "https://github.com/gamingwithhomie/larp.git",
     "dependencies": [
       { "name": "Git", "wingetId": "Git.Git", "check": "command:git" },
       { "name": "Visual Studio Build Tools (C++)", "wingetId": "Microsoft.VisualStudio.2022.BuildTools", "check": "vsbuildtools" },
       { "name": "Rust (rustup)", "wingetId": "Rustlang.Rustup", "check": "command:rustup" }
     ],
     "buildCommands": [
       "cargo build --release -p sanjake"
     ],
     "exe": "target\\release\\sanjake.exe",
     "launchArgs": "run \"{gameExe}\" --execute",
     "notes": "Community Enhanced Sanjake fork.",
     "recommended": {}
   }
   ```
4. Note that when launching outside `Sanjake\bin\`, you must also point `SANJAKE_SHADER_REPLACE`, `SANJAKE_DLSS_PATH`, and `SANJAKE_FSR_PATH` to the folders from the Sanjake runtime package.
