# VIctory Bogdy

## 2026-12-16 · Launcher 1.7.3

- NVIDIA DLSS and Streamline 2.14.16 download automatically from GTAHub (two parts, SHA-256 pinned per file); a local official ZIP is still honoured. A failed download never blocks Play: the game falls back to FSR.
- No engine changes.

## 2026-12-16 · Launcher 1.7.2

- Install V2.4.0 directly even when the update catalogue is unavailable.
- Detect PowerShell 7, provision a portable copy if missing and repair eight runtime DLLs from the verified engine archive.
- Import a local, pinned NVIDIA Streamline archive on NVIDIA systems. No engine changes.

## 2026-12-16 · GTAHub

- [Launcher 1.7.1](https://git.gtahub.st/ByBogdy/victory-bogdy/releases/download/launcher-v1.7.1/VIctory-Bogdy-Launcher.exe) installs V2.4.0 automatically, verifies each part’s size, the combined SHA-256 and the engine manifest.

- [V2.4.0](https://git.gtahub.st/ByBogdy/victory-bogdy/releases/tag/v2.4.0) is the current Windows x64 engine. The download has four parts. [Installation](README.md) · [Instalación](README.es.md)
- [Changes and measurements](docs/releases/v2.4.0.md) · [Test records](docs/TEST_RESULTS.md)
- [Source code](https://git.gtahub.st/ByBogdy/victory-bogdy/src/tag/v2.4.0) · [Report a problem](https://git.gtahub.st/ByBogdy/victory-bogdy/issues)
