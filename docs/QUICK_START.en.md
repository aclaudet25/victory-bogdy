# Starting V2.3, step by step

**V2.3** ([notes](https://github.com/ByBogdy/victory-bogdy/releases/tag/v2.3.0)) is the current release and the only one under Releases in the launcher. The AMD Radeon path has been tested in gameplay; the NVIDIA GeForce path is experimental and untested on NVIDIA hardware. Older versions are betas.

You need:

- Windows 10 or 11 x64.
- [PowerShell 7](https://aka.ms/powershell-release?tag=stable) and the [x64 Visual C++ Redistributable](https://aka.ms/vs/17/release/vc_redist.x64.exe).
- A CPU with AVX2/BMI2/FMA (any Ryzen, or Intel since Haswell).
- A DirectX 12 Ultimate graphics card with mesh shaders: Radeon RX 6000 (RDNA 2) or newer, or a compatible GeForce.
- Your own authorized game installation. The download does not include the game.

Working on the maintainer's PC does not establish compatibility with every system.

## Easiest: the launcher

1. Download [Launcher 1.6.0](https://github.com/ByBogdy/victory-bogdy/releases/download/launcher-v1.6.0/VIctory-Bogdy-Launcher.exe) ([notes](https://github.com/ByBogdy/victory-bogdy/releases/tag/launcher-v1.6.0)). An older launcher updates itself; if it does not, download it again from that link.
2. Back up your saved games (**Storage** page) if you already play an earlier version.
3. Under **Settings**, select the folder containing `game_scarlett_master.exe`.
4. Under **Versions**, install **V2.3**. The launcher checks the download, then fetches what your card needs: Microsoft's Direct3D 12 and SDL3 files, Intel's XeSS files, the Visual C++ runtime if it is missing (Windows asks for administrator rights), and AMD FSR or NVIDIA's DLSS and Streamline files. Each file is downloaded once per PC and checked against a pinned SHA-256 (the Visual C++ installer against Microsoft's signature).
5. Open **My PC** to review the suggested settings and select **Apply** if you want them.
6. Open **Play**, choose **AMD** or **NVIDIA** and press Play. **After updating, the first shader preparation takes about an hour or more.** Let it finish; later starts recognise what is already prepared. **Bogdy Menu 1.0.0 (F2)** is optional: the launcher installs and turns it on, and you can turn it off on the **Mods** page.

## Keys in the game

| Key | What it opens |
| --- | --- |
| F10 | Engine menu: picture, ray tracing, textures, controls. Only the options of your graphics card are shown. |
| F9 | Performance panel. |
| F2 | Bogdy Menu, if you turned it on. |

If F10 or F9 does not respond, tell us. Save in the game before you restart. If you start from the launcher, choose ray tracing there: its choice wins over F10. Turning ray tracing off uses the minimum ray tracing preset, which avoids GPU hangs.

## Manual setup with the ZIP

### 1. Download and extract the complete ZIP

[Download the V2.3 ZIP](https://github.com/ByBogdy/victory-bogdy/releases/download/v2.3.0/victory-bogdy-v2.3.0-windows-x64-x86-64-v3.zip). To verify it, run `Get-FileHash .\victory-bogdy-v2.3.0-windows-x64-x86-64-v3.zip -Algorithm SHA256` and compare with `dec847e4701e38b4cdae19fa43e3299b99b87d862b69b20a31edf843238e978b`.

Right-click the ZIP → **Extract all** into a new folder of your own, such as `C:\VIctory-Bogdy`. Keep the files and folders together:

```text
C:\VIctory-Bogdy\
    victory-amd.exe
    build-info.json
    SDL3.dll
    D3D12\   fsr\   xess\
    shader-replace\   shader-replace-amd\
    scripts\
    JUGAR.cmd  PLAY.cmd  PREPARAR.cmd
    LICENSE  NOTICE.md  README.md  licenses\
```

`victory-amd.exe` is a command-line program: do not open it directly.

The ZIP does not include NVIDIA's DLSS or Streamline files. On a GeForce card, use the launcher if you want DLSS.

### 2. Play

Double-click `PLAY.cmd` (`JUGAR.cmd` shows the messages in Spanish). The first time it asks for the folder that contains `game_scarlett_master.exe` and saves it in `game-folder.txt`; delete that file to choose another folder.

`PREPARAR.cmd` prepares the shaders and pipelines without opening the game, so that the next start finds them ready.

**The first preparation takes about an hour or more.** Do not compare FPS while it runs.

### 3. Missing files

If an FSR, Direct3D 12 or SDL3 file goes missing (for example an antivirus removes it), the start scripts run `scripts\CHECK_DEPS_AMD.ps1`, which downloads it from its maker and checks a pinned SHA-256. Set `VICTORY_NO_AUTO_DEPS=1` to turn downloads off. The `xess\` files are not downloaded this way: extract the complete ZIP again.

## Where your files are

| What | Folder |
| --- | --- |
| Saved games and settings | `%LOCALAPPDATA%\VIctoryBogdy\data` |
| Prepared shaders and pipelines | `%LOCALAPPDATA%\VIctoryBogdy\bogdy-cache` (default; Launcher 1.6.0 lets you choose another folder) |
| Logs | `%LOCALAPPDATA%\VIctoryBogdy\amd-preload-v1\logs` |

## If something fails

See [Troubleshooting](TROUBLESHOOTING.md). To report it, [open a bug report](https://github.com/ByBogdy/victory-bogdy/issues/new?template=bug_report.yml) with the exact error, CPU, GPU, driver and Windows version. For FPS results, [send a performance report](https://github.com/ByBogdy/victory-bogdy/issues/new?template=performance-report.yml). Keep raw logs, saves and personal paths private.

Download only from the official releases page; there is no official installer that includes the game.

## Optional Discord presence

With Discord desktop open, a running game shows BY BOGDY 6 PC EDITION and the project logo. No bot, token or setup is needed. Turn it off in the F10 menu (Picture page). [Details](DISCORD_RICH_PRESENCE.md).
