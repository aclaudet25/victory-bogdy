# VIctory Bogdy

## Unreleased · Launcher

- RX 9000 cards: the Medium and High levels (ray tracing on) also set **Ray-traced local shadows** (`rt_local_shadows`) to low, as a workaround for the blocky shadows of issues 16 and 13. Other cards are unchanged; the player can still change the row. No engine change; the cause is not found. See [troubleshooting](docs/TROUBLESHOOTING.md) and [test records](docs/TEST_RESULTS.md).

## 2026-12-16 · V2.5.0 · Launcher 1.8.0

- Deferred pipeline compilation (`BOGDY_PIPELINE_FAMILY=1`, `BOGDY_PIPELINE_HOLD=drawn`) is set by `ENV_AMD.ps1` only on AMD cards of 8.5 GiB or less; on larger cards every pipeline is built at start-up, as in V2.4 (your own value wins; `BOGDY_PIPELINE_FAMILY=0` turns both off).
- VRAM saving for AMD cards with 8 GiB or less (automatic, `VICTORY_VRAM_SAVING=0` turns it off). Not tested on a real 8 GB card.
- Fuller crash report: a card/driver/VRAM line in `crashes.log` and a small `crash.dmp` (`BOGDY_CRASH_MINIDUMP=0` disables the dump).
- Experimental switches, all off by default: `BOGDY_KEEP_COMPUTE`, `BOGDY_THREAD_CAP`, `BOGDY_ZERO_UNSET_VIEWS`, `BOGDY_CUT_INPUT_VIEWS`, `BOGDY_AMD_LEAVE_OUT` and five NVIDIA-only `BOGDY_NV_*` (never tested on an NVIDIA card).
- New BOGDY VI logo and palette in F9, F10 and the engine icon. Default frame generator in the initial settings is FSR. `START_PACKAGE.cmd` no longer forces `REVERB_BYPASS=1`.
- Launcher 1.8.0: engine catalogue with one-click update and return to the previous version, selectable install folder, Bogdy Menu from its own repository with SHA-256, guided problem reports to GTAHub (free account, nothing sent automatically) and a new design.
- Measured on one PC (RX 9060 XT 16 GB, one run per variant, scenes not identical, large variation between runs; indicative, not proof, no FPS or stability improvement is claimed): V2.4 on 2026-12-15, 23.9 FPS at 7312 draws and 19.5 hitches per minute; V2.5.0 on 2026-12-16, 32.1 FPS at 4931 draws and 7.9 hitches per minute with one hitch of about 1000 ms, and 27.1 FPS at 5281 draws and 13.0 hitches per minute (longest 1171 ms, background compilation active) when started from the launcher. See [release notes](docs/releases/v2.5.0.en.md).
- Known limits: not tested on a real 8 GB card, NVIDIA or Intel; XeSS upscaling unverified in gameplay; issue 14 (far trees while driving) improved but not resolved; GPU hangs on RX 9000 (issues 15 and 17) unresolved; started from the launcher, F10 picture mode is locked and the frame generator is imposed at every start.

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
