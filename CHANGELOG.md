# VIctory Bogdy

<!-- PENDIENTE: draft, not published. Set the release date and confirm each line after the final test (test3: trees while driving, F9/F10, real launcher). -->

## V2.5.0 · Launcher 1.8.0 · date PENDIENTE

- AMD defaults to `BOGDY_PIPELINE_FAMILY=1` and `BOGDY_PIPELINE_HOLD=drawn` (set by `ENV_AMD.ps1` only on AMD; your own value wins; `BOGDY_PIPELINE_FAMILY=0` turns both off).
- VRAM saving for AMD cards with 8 GiB or less (automatic, `VICTORY_VRAM_SAVING=0` turns it off). Not tested on a real 8 GB card.
- Fuller crash report: a card/driver/VRAM line in `crashes.log` and a small `crash.dmp` (`BOGDY_CRASH_MINIDUMP=0` disables the dump).
- Experimental switches, all off by default: `BOGDY_KEEP_COMPUTE`, `BOGDY_THREAD_CAP`, `BOGDY_ZERO_UNSET_VIEWS`, `BOGDY_CUT_INPUT_VIEWS`, `BOGDY_AMD_LEAVE_OUT` and five NVIDIA-only `BOGDY_NV_*` (never tested on an NVIDIA card).
- New BOGDY VI logo and palette in F9, F10 and the engine icon. Default frame generator in the initial settings is FSR. `START_PACKAGE.cmd` no longer forces `REVERB_BYPASS=1`.
- Launcher 1.8.0: engine catalogue with one-click update and return to the previous version, selectable install folder, Bogdy Menu from its own repository with SHA-256, guided problem reports to GTAHub (free account, nothing sent automatically) and a new design.
- Measured on one PC on 2026-12-16 (RX 9060 XT 16 GB, one run per variant, scenes not identical; indicative, not proof): V2.4 23.9 FPS and 19.5 hitches per minute; V2.5 base 41.1 and 2.9; V2.5 configuration B 33.8 and 3.4 with the longest hitch 94 ms. See [release notes](docs/releases/v2.5.0.en.md).
- Known limits: not tested on 8 GB, NVIDIA or Intel; XeSS upscaling unverified in gameplay; issue 14 (far trees while driving) under investigation.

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
