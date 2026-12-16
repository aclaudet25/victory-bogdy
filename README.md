# VIctory Bogdy

<p align="center"><img src="site/logo.svg" alt="BY BOGDY logo" width="180" height="180"></p>

[![Source checks](https://github.com/ByBogdy/victory-bogdy/actions/workflows/validate.yml/badge.svg)](https://github.com/ByBogdy/victory-bogdy/actions/workflows/validate.yml) · [Español](README.es.md) · [Website](https://bybogdy.github.io/victory-bogdy/) · [Quick start](docs/QUICK_START.en.md) · [Discord](https://discord.gg/Q2qbVBvW9c) · [Support on Ko-fi](https://ko-fi.com/bybogdy)

VIctory Bogdy adapts the open-source VIctory console runtime for Windows x64. **V2.4** focuses on **AMD Radeon** and also offers a path for **NVIDIA GeForce**. Gameplay has been tested on AMD Radeon; the NVIDIA path is experimental and has not been tested on NVIDIA hardware. Use your own authorized game installation.

Independent community project under GPL-3.0-or-later. Not affiliated with or endorsed by any game publisher; all trademarks belong to their owners.

## Choose a download

| Download | When to use it |
| --- | --- |
| [**Launcher 1.7.0**](https://github.com/ByBogdy/victory-bogdy/releases/download/launcher-v1.7.0/VIctory-Bogdy-Launcher.exe) | The easiest way. Detects the GPU, installs V2.4, fetches the runtime files your card needs (once per PC), prepares the shaders and offers AMD/NVIDIA selection. |
| [**V2.4** · ZIP](https://github.com/ByBogdy/victory-bogdy/releases/download/v2.4.0/victory-bogdy-v2.4.0-windows-x64-x86-64-v3.zip) | AMD Radeon (gameplay tested) and NVIDIA GeForce (experimental, untested on NVIDIA hardware). Plays without the launcher: extract and double-click `PLAY.cmd`. Needs a CPU with AVX2/BMI2/FMA (any Ryzen, or Intel since Haswell). SHA-256 `b02963f4b084e674087864ac97f774028cc7dbe97bbffaa8ea0151ea9048b840`. |

Found a problem? [Report a bug](https://github.com/ByBogdy/victory-bogdy/issues/new?template=bug_report.yml) or [send a performance report](https://github.com/ByBogdy/victory-bogdy/issues/new?template=performance-report.yml).

V2.4 and V2.3 are the two versions under Releases in the launcher. Every older version is under Betas, marked as a pre-release on the [releases page](https://github.com/ByBogdy/victory-bogdy/releases).

## Before you start

- Windows 10 or 11 (x64), [PowerShell 7](https://aka.ms/powershell-release?tag=stable), the [x64 Visual C++ Redistributable](https://aka.ms/vs/17/release/vc_redist.x64.exe) and a DirectX 12 Ultimate graphics card with mesh shaders. The AMD path targets **Radeon RX 6000 (RDNA 2) or newer**. The NVIDIA path requires compatible hardware and remains experimental. The graphical launcher uses WebView2.
- Keep the complete game in its own folder. You are asked for that folder once.
- **After updating, the first shader preparation takes about an hour or more.** It happens once; let it finish.
- Back up your saved games before you change version (the launcher's **Storage** page does it).

### First run with the launcher

1. Open `VIctory-Bogdy-Launcher.exe`. Under **Settings**, select the folder containing `game_scarlett_master.exe`.
2. Under **Versions**, install **V2.4**. The launcher checks the download and then fetches the runtime files your graphics card needs.
3. Open **My PC** to review the suggested settings and select **Apply** if you want them.
4. Open **Play**, choose **AMD** or **NVIDIA** and let the first preparation finish. **Bogdy Menu 1.0.0 (F2)** is optional: the launcher installs and turns it on, and you can turn it off on the **Mods** page. If you have an older one, press **Install / update** on that page.
5. In game, **F10** opens the engine menu and **F9** the performance panel. Only the options of your graphics card are shown. If you start from the launcher, choose ray tracing there.

### Manual setup with the ZIP

Extract the complete ZIP to a new folder and double-click `PLAY.cmd` (or `JUGAR.cmd` for Spanish messages). It asks for the game folder once. `PREPARAR.cmd` prepares the shaders without opening the game. Details in the [quick start](docs/QUICK_START.en.md).

To verify the V2.4 archive, run this in your download folder and compare the result with `b02963f4b084e674087864ac97f774028cc7dbe97bbffaa8ea0151ea9048b840`.

```powershell
Get-FileHash .\victory-bogdy-v2.4.0-windows-x64-x86-64-v3.zip -Algorithm SHA256
```

## What is new in V2.4

- **Far fewer hitches**: on the same PC and settings, 15.9 hitches per minute against 43.7 in V2.3, and 0.79 hitches over 100 ms per minute against 2.22. On AMD the game now gives the draw-list translators priority while the title waits for them, and yields the disk-read thread.
- **Far trees are much sharper.**
- **Ultrawide (21:9, 32:9)**: Auto, On or Off in the launcher and in the F10 menu.
- **HDR "Always on"** option (with a note if Windows has HDR off).
- **Better on AMD RDNA**, and experimental support for Intel Arc. Audio improvements and several fixes from community reports.
- **Bogdy Menu 1.0 included** (F2).
- **Launcher 1.7.0**: 44 F10 options on the Play page, ultrawide and HDR choices, a Low / Medium / High recommendation in "Analyze my PC", a report ZIP that hides personal data, a safe start after a crash, a tidier Play page, and an experimental Linux layer. On AMD it starts with the recommended picture (1440p, AMD FSR ultra quality) and FSR 2X frame generation.

[V2.4 notes](docs/releases/v2.4.0.md) · [Changelog](CHANGELOG.md)

## Performance on the test PC

Components and Windows settings: **[test PC](docs/TEST_PC.md)**. Same PC (RX 9060 XT + Ryzen 5 3600X), same settings (2560x1440, AMD FSR ultra quality, FSR 2X frame generation), same dense city route, both launched from the launcher; **one tester, one short run per version (4.5 and 5.1 minutes)**, so treat it as a guide, not a guarantee.

| | V2.3 | V2.4 |
| --- | --- | --- |
| Average FPS | 27.2 | 28.5 |
| Hitches per minute | 43.7 | 15.9 |
| Hitches over 100 ms per minute | 2.22 | 0.79 |
| Seconds lost to hitches per minute | 3.68 | 1.54 |
| FPS, 6,000-7,999 draw calls | 22.1 | 23.4 |
| FPS, 8,000+ draw calls | 19.6 | 21.4 |

V2.4 mostly improves smoothness; FPS rise only a little (about 6-9% in the heaviest scenes).

## Troubleshooting and reporting an issue

**[All common errors and fixes](docs/TROUBLESHOOTING.md)** · [Security](SECURITY.md)

| Symptom | What to check |
| --- | --- |
| The executable prints help and closes | Start the game from the launcher or with `PLAY.cmd` from the complete ZIP. |
| "Missing files" when starting | `scripts\CHECK_DEPS_AMD.ps1` downloads a missing FSR, Direct3D 12 or SDL3 file from its maker and checks a pinned SHA-256. For `xess\`, or if it cannot (offline, `VICTORY_NO_AUTO_DEPS=1`), extract the complete ZIP again. |
| Stutters when new effects appear | New pipelines may still be compiling. See [Troubleshooting](docs/TROUBLESHOOTING.md#picture-and-performance). |
| Ray tracing cannot be changed in F10 | The launcher's ray tracing switch wins. Change it in the launcher. |
| The executable does not match the manifest | Extract the same release ZIP into an empty folder. Keep its executable and `build-info.json` together. |

When reporting a problem, include the version, area or cutscene, picture mode, FSR quality and whether frame generation or ray tracing was enabled. Add your CPU, GPU, driver version and the exact error message, if present. Under **Performance**, you can review and copy a report before submitting it. Keep personal paths and game files private. [Open an issue](https://github.com/ByBogdy/victory-bogdy/issues) · [Quick start guide](docs/QUICK_START.en.md)

## Discord Rich Presence

With Discord desktop open, a running game can show **BY BOGDY 6 PC EDITION** with the project logo. No account, bot token or setup is needed, and your Discord privacy settings apply. Turn it off in the F10 menu (Picture page) or with `VICTORY_DISCORD_PRESENCE=0`. [Details](docs/DISCORD_RICH_PRESENCE.md).

## Build from source

The source of V2.4 is at the [`v2.4.0`](https://github.com/ByBogdy/victory-bogdy/tree/v2.4.0) tag; `main` holds this README, the website and an older runtime snapshot.

```powershell
git clone --branch v2.4.0 https://github.com/ByBogdy/victory-bogdy.git
Set-Location -LiteralPath ./victory-bogdy
pwsh -NoProfile -File ./scripts/BUILD_AMD.ps1
```

Requires the pinned Rust 1.98.1 toolchain, Microsoft C++ Build Tools and the Windows SDK.

## Documentation

[Changelog](CHANGELOG.md) · [Test PC](docs/TEST_PC.md) · [Provenance](docs/PROVENANCE.md) · [Third-party notices](docs/THIRD_PARTY_NOTICES.md) · [Legal notice](docs/LEGAL_AND_ASSETS.md)

## Credits, licence and privacy

GPL-3.0-or-later. The original runtime and every reused contribution keep their upstream authorship and licences: [provenance](docs/PROVENANCE.md) · [third-party notices](docs/THIRD_PARTY_NOTICES.md). Releases contain no game assets, caches, saves, private logs, machine identifiers or credentials. The runtime does not grant or assert a game licence.

Community: **https://discord.gg/Q2qbVBvW9c**
