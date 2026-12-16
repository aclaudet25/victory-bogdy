# VIctory Bogdy V2.4.0 for Windows

[Español](QUICK_START.es.md) · [GTAHub release](https://git.gtahub.st/ByBogdy/victory-bogdy/releases/tag/v2.4.0)

You can install V2.4.0 without a launcher. Launcher 1.7.1 is a private build awaiting a download test.

You need Windows x64, a CPU with AVX2, BMI2 and FMA, PowerShell 7, the Visual C++ x64 Redistributable and your own authorized game installation. Radeon has been tested. GeForce support is experimental.

1. Download **all four parts** ending in `.zip.001`, `.zip.002`, `.zip.003` and `.zip.004` from [V2.4.0](https://git.gtahub.st/ByBogdy/victory-bogdy/releases/tag/v2.4.0). Keep their original names in one folder.
2. [Join and verify the ZIP](INSTALLATION.md), then extract the entire archive with its folders. The standalone executable lacks the supporting files.
3. Double-click **PLAY.cmd**. Select the folder containing `game_scarlett_master.exe`. The selection is stored in `game-folder.txt`. Remove that text file to choose again.

**PREPARAR.cmd** optionally prepares shaders and pipelines before you play. Logs are in `%LOCALAPPDATA%\VIctoryBogdy\amd-preload-v1\logs`. When [reporting a problem](https://git.gtahub.st/ByBogdy/victory-bogdy/issues), include your GPU, driver and error text. Remove personal paths and never upload game files or saves.
