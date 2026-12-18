<p align="center">
  <img src="launcher/ui/costa.svg" width="520" alt="">
</p>

<h1 align="center">SANJAKE</h1>

<p align="center">
  <strong>Run Xbox Series titles on Windows, with a focus on AMD Radeon.</strong>
</p>

<p align="center">
  <strong>English</strong> &nbsp;·&nbsp; <a href="README.pt-BR.md" lang="pt-BR">Português (Brasil)</a>
</p>

<p align="center">
  <a href="https://github.com/FelipeGFA/sanjake/releases"><strong>Downloads</strong></a> &nbsp; / &nbsp;
  <a href="#quick-start">Quick start</a> &nbsp; / &nbsp;
  <a href="#troubleshooting">Troubleshooting</a> &nbsp; / &nbsp;
  <a href="#credits">Credits</a>
</p>

---

SANJAKE is a compatibility layer for Windows 10 and 11 (64-bit). It focuses on Radeon RX 6000, 7000 and 9000 graphics cards and also supports NVIDIA and Intel GPUs. Your GPU must support mesh shaders.

**Bring your own copy of the game.** This repository contains no game files, code or assets. SANJAKE is independent of the game's developer and publisher.

## Quick start

The launcher follows your Windows language — English on non-Portuguese systems and Brazilian Portuguese on Portuguese systems — and you can switch it at any time with the language selector in the title bar. The steps below use the English button names with the Portuguese label in parentheses.

1. **Extract the Windows ZIP** into an empty folder. If you're updating, keep the old folder and copy its `data\` folder into the new one to preserve your saves and settings.
2. **Open `SANJAKE.exe`** in the folder you just extracted. If prompted, select **Choose folder** (Escolher pasta) and pick the folder containing `game_scarlett_master.exe`.
3. **Choose your settings.** To get a recommendation, select **Tune for this PC** (Ajustar para este PC). Review the changes and select **Apply recommendation** (Aplicar sugestão), or cancel to keep your settings.
4. **Select Play now** (Jogar agora). On the first launch, the game compiles shaders for your graphics card. Follow the progress on screen.

In game, press <kbd>F9</kbd> to cycle through performance displays or <kbd>F10</kbd> to open graphics settings.

## Find your way around

| I want to… | Open |
| --- | --- |
| Start the game or check my current settings | **Home** (Início) |
| Choose between smoother gameplay and higher image quality | **Profiles** (Perfis) |
| Change resolution, window mode or the frame rate limit | **Settings → Basics** (Ajustes → Básico) |
| Set up a controller, keyboard or mouse | **Controls** (Controles) |
| Check the installation, run a benchmark or export logs | **Support** (Suporte) |

On a laptop with two GPUs, open **Windows Settings → System → Display → Graphics** and set `bin\sanjake.exe` to **High performance**.

## Troubleshooting

| What you see | What to try |
| --- | --- |
| The launcher asks for a folder again | Check that the selected folder contains `game_scarlett_master.exe` directly. |
| Brief pauses while driving | Under **Settings → Performance** (Ajustes → Desempenho), set **Pipeline wait** (Espera por pipeline) to **8 ms**. Some objects may appear one frame late. |
| Flickering or black frames with FSR frame generation | Set **Settings → Performance → Frame pacing** (Ajustes → Desempenho → Ritmo dos quadros) to **Off** (Desligado) and disable AMD Anti-Lag for `sanjake.exe`. |
| GPU error `-2005270523` | Enable **Settings → Performance → GPU diagnostics** (Ajustes → Desempenho → Diagnóstico da GPU) and export the logs if it happens again. |
| `memory allocation of ... bytes failed` | Set the Windows paging file to **System managed size**. |

**Reporting a problem?** Select **Support → Export ZIP** (Suporte → Exportar ZIP). Review the archive before attaching it to a [bug report](https://github.com/FelipeGFA/sanjake/issues). Include what happened, how to reproduce it, your GPU, driver version, CPU, RAM and selected console.

> Never run commands or scripts posted in issue comments. Malicious scripts can look like fixes.

<details>
<summary><strong>Build from source and configuration files</strong></summary>

Install Rust, Visual Studio C++ build tools and the Windows SDK. Make sure the DirectX shader compiler (`dxc.exe`) is available. Run these commands from the repository root.

```powershell
cargo build --release -p sanjake
launcher\build.cmd build
launcher\build.cmd test
```

Copy `target\release\sanjake.exe` to `bin\sanjake.exe`. The launcher build places `SANJAKE.exe` and `WebView2Loader.dll` in the repository root.

| Settings | File |
| --- | --- |
| Runtime | `options.ini` |
| Console | `launcher.ini` |
| Key bindings | `bindings.ini` |
| Launcher | `launcher-ui.ini` |
| Graphics | `%LOCALAPPDATA%\sanjake\data\7952987A\settings.ini` |

[Environment variables](docs/environment-variables.md)

</details>

## Credits

Special thanks to the maintainers and contributors of the following projects for the implementations that helped shape SANJAKE.

<p align="center">
  <a href="https://github.com/ka1qux/clancy-larp"><strong>clancy-larp</strong></a> &nbsp; · &nbsp;
  <a href="https://github.com/skuza-oss/vodka"><strong>vodka</strong></a> &nbsp; · &nbsp;
  <a href="https://git.gtahub.st/ByBogdy/victory-bogdy"><strong>victory-bogdy</strong></a><br>
  <a href="https://github.com/VGLALALA/vodka-rdna"><strong>vodka-rdna</strong></a> &nbsp; · &nbsp;
  <a href="https://github.com/iceboerg00/larp-amd"><strong>larp-amd</strong></a> &nbsp; · &nbsp;
  <a href="https://github.com/fablinoo/kelvaroq"><strong>Kelvaroq</strong></a>
</p>

SANJAKE builds on the work of [larpcity/larp](https://github.com/larpcity/larp) and [gamingwithhomie/larp](https://github.com/gamingwithhomie/larp). We also thank Marvisak and the contributors to [VIctory](https://github.com/Marvisak/VIctory), the [Darner](https://github.com/tyr0nsur/Darner) team for DualSense support, button icons and mouse camera controls, and MrEikka/jaxe for RX 6000 fixes.

---

<p align="center"><a href="LICENSE">GPL-3.0-or-later</a></p>
