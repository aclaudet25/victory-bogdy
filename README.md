<p align="center"><img src="docs/logo.png" alt="VIctory Bogdy" width="136" height="136"></p>

> **The project has moved.** The official home of VIctory Bogdy is now **https://git.victorybogdy.com/victory-bogdy/victory-bogdy** (source code, issues, pull requests and releases). This repository stays as the historical copy and **remains online because Launcher 1.8.0 still downloads from here**. Please report new issues on the new site. Thank you for being here.

# VIctory Bogdy · V2.5.0

## [Download Launcher 1.8.0 for Windows x64](https://git.gtahub.st/ByBogdy/victory-bogdy/releases/download/launcher-v1.8.0/VIctory-Bogdy-Launcher.exe)

The launcher downloads, joins and verifies V2.5.0 automatically (engine catalogue, one-click updates and return to the previous version). You only need `VIctory-Bogdy-Launcher.exe`.

[Español](README.es.md) · [Discord](https://discord.gg/Q2qbVBvW9c) · [Ko-fi](https://ko-fi.com/bybogdy) · [Support](https://git.gtahub.st/ByBogdy/victory-bogdy/issues) · [Release notes](docs/releases/v2.5.0.en.md)

### Getting started

1. Save the launcher in a folder you own and open it.
2. Under **Versions**, choose **V2.5.0** and click **Install**. The launcher checks the SHA-256 before extracting the files.
3. Select the folder containing `game_scarlett_master.exe` from your own authorized game installation.
4. Click **Play** and wait for the initial preparation to finish. The first time with V2.5.0 it takes a few minutes (on a new PC, possibly over an hour).

### Requirements and compatibility

Windows x64 and a CPU with AVX2, BMI2 and FMA. Tested on AMD Radeon (V2.5 is not tested on 8 GB cards, NVIDIA or Intel). No game files are included. Back up your saves before updating.

[Quick start](docs/QUICK_START.en.md) · [Manual installation](docs/INSTALLATION.md) · [Troubleshooting](docs/TROUBLESHOOTING.md)

### Community

Join [Discord](https://discord.gg/Q2qbVBvW9c) to share results or [support development on Ko-fi](https://ko-fi.com/bybogdy). To [report an issue](https://git.gtahub.st/ByBogdy/victory-bogdy/issues/new), include the version, GPU, driver and error message. Keep personal details, saves and game files private.

---

[Launcher](launcher/) · [V2.5.0](https://git.gtahub.st/ByBogdy/victory-bogdy/src/tag/v2.5.0) · [GPL-3.0](LICENSE) · [Credits](docs/PROVENANCE.md)

The launcher downloads portable PowerShell 7 from GTAHub if needed. V2.5.0 saves VRAM automatically on AMD cards with 8 GiB or less (not yet tested on a real 8 GB card). Measurements are indicative, not proof: [release notes](docs/releases/v2.5.0.en.md). V2.5.0 includes Intel XeSS, XeSS-FG, XeLL, AMD FSR, SDL3 and Direct3D 12. Before preparation or play it checks all eight DLLs by SHA-256. Missing or damaged files are restored from the verified ZIP, which is downloaded again if necessary. Windows may request permission to install Visual C++ x64.

NVIDIA remains experimental. DLSS is optional. When NVIDIA is selected, the launcher downloads NVIDIA's official files (DLSS and Streamline 2.14.16, about 58 MB) from GTAHub and checks each one by SHA-256; it does so again on Play if they are missing. If you already have the official `streamline-2.14.16.zip` in Downloads, it uses that instead. Without a connection the game uses FSR.
