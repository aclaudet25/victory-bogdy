# Common errors and fixes

[Español](TROUBLESHOOTING.es.md)

Known faults of V2.3 (and older versions where noted), with what to do about each. "Known" does not mean fixed.

## Supported graphics cards

V2.3 has an AMD Radeon path, tested in gameplay, and an experimental NVIDIA GeForce path (untested on NVIDIA hardware). The AMD path needs an **AMD Radeon RX 6000 (RDNA 2) or newer** card. RX 6000 cards are not tested on our PC.

**RX 5000 cards (RDNA 1: RX 5500, 5600, 5700) are not supported.** They lack two things the game needs: mesh shaders, which draw part of the world, and D3D12 enhanced barriers. A settings change cannot fix this. Older cards (RX 500, Vega) are not supported either.

## Starting the game

| What you see | Why | What to do |
| --- | --- | --- |
| `PLAY_AMD.ps1` is not digitally signed | Windows blocked a downloaded script, or you have the source code (**Code → Download ZIP**, folder `victory-bogdy-main`), which has no `victory-amd.exe`. | Use the launcher, or `PLAY.cmd` from the release ZIP. If needed: right-click the ZIP → Properties → Unblock, then extract it again. |
| The program prints help and closes | `victory-amd.exe` was opened directly. | Start from the launcher or with `PLAY.cmd` from the complete ZIP. |
| PowerShell 7 is required | PowerShell 7 is missing. | Install it and open the file again. |
| Visual C++ Redistributable is required | The x64 runtime is missing. | Install it from [Microsoft](https://aka.ms/vs/17/release/vc_redist.x64.exe). |
| `game_scarlett_master.exe` is not in the folder | The game folder is wrong or the file was renamed. | Choose the right folder and keep the original file name. With the ZIP, delete `game-folder.txt` to be asked again. |
| Missing files | A runtime file (`fsr\`, `D3D12\`, `xess\` or `SDL3.dll`) is not beside `victory-amd.exe`; an antivirus or an incomplete extraction can remove it. | Start again: the scripts download a missing FSR, Direct3D 12 or SDL3 file from its maker and check a pinned SHA-256 (`VICTORY_NO_AUTO_DEPS=1` turns that off). For `xess\`, extract the complete ZIP again. |
| The log names missing `libHttpClient.GDK.dll` functions and the game exits with `0x80000003` | That library is one of the game's own files and is not in the selected game folder. There is no extra dependency package. | Check that the folder is the one with `game_scarlett_master.exe`, that `libHttpClient.GDK.dll` is in it and that your antivirus has not quarantined it. Restore it from your own copy; do not download it from other sites. |
| The log says `the host device has no D3D12 enhanced barriers` | The card or driver is too old. | Update the driver; see the supported cards above. |

## Picture and performance

| What you see | Why | What to do |
| --- | --- | --- |
| The first start takes very long | Shaders and pipelines are being prepared. After updating, the first preparation takes about an hour or more. It happens once. | Let it finish. Do not compare FPS during it. |
| The game does not take control yet and shows a loading card with a count | The game waits until the listed pipelines are made. | Wait. |
| Stutters when new effects appear (explosions, new places) | A pipeline seen for the first time still has to be made. | Every listed pipeline is prepared before the game takes input; let the count finish and report the log if stutters stay. |
| Ray tracing cannot be changed in F10 | The launcher passes its own choice, which wins. | Change ray tracing in the launcher. |
| Far-distance blur, mostly trees (reported on V2.1) | A fix for distant detail is not confirmed. | [Known-issue thread](https://git.gtahub.st/ByBogdy/victory-bogdy/issues). Tell us what you see on V2.3. |
| Blocky, staircase-like shadows indoors on an RX 9000 card (issues [16](https://git.gtahub.st/ByBogdy/victory-bogdy/issues/16) and [13](https://git.gtahub.st/ByBogdy/victory-bogdy/issues/13)) | Reported on an RX 9070 XT with V2.4.0 and V2.5.0: ray-traced local shadows above low. Sun shadows at high and the ray tracing preset itself were not the trigger. The cause in the engine is not found. | Set **Ray-traced local shadows** to low. In `settings.ini` (`rt_local_shadows = low`) it must be there before the start; changing the row in F10 while playing did not change the result in that report. The launcher's Medium and High levels set it to low on RX 9000 cards. |
| Textures or roads appear late | Fixed in V2.3 on AMD (more decompression threads). | Update to V2.3. |
| HUD or text looks doubled with FSR frame generation | Fixed in V2.3. | Update to V2.3. |
| Moving objects look double, or frame generation feels uneven | Frame generation with a low real frame rate. | Turn frame generation off in the F10 menu (or in the launcher). |
| The graphics memory is full (VRAM row of the F9 panel) | Textures are too large for the card. | Lower the texture detail in F10, or lower the memory target in the launcher. |

## Keyboard and controller

| What you see | Why | What to do |
| --- | --- | --- |
| The controller works, the keyboard does not | The cause is not confirmed. | Check that the F10 menu is closed, click the game window and report what you changed. |
| Which keys do what? | Keyboard and mouse can be changed. | See the Controls page of the F10 menu (saved in `bindings.ini`). |

## Crashes

The logs of each start are in `%LOCALAPPDATA%\VIctoryBogdy\amd-preload-v1\logs`. Paste the path into the File Explorer address bar.

| What you see | Why | What to do |
| --- | --- | --- |
| `device removed` / `device hung` (`0x887A0005` or `0x887A0006`) | The graphics card stopped responding. Reported on some RDNA 4 and RDNA 2 cards. | V2.3 includes stability fixes, and turning ray tracing off now uses the minimum ray tracing preset to avoid GPU hangs. Update the AMD Adrenalin driver and remove any overclock or undervolt while you test. The next start after a hang records extra data (DRED) by itself: send us that log. |
| `0xC0000409`, `WaterTarget` | The game runs on the wrong graphics card (a laptop's integrated one) or the card is out of memory. | In **Windows Settings → System → Display → Graphics**, set `victory-amd.exe` to **High performance**. Lower the texture settings on 6 to 8 GB cards. |

## Still failing?

[Open an issue](https://git.gtahub.st/ByBogdy/victory-bogdy/issues) with the version, CPU, GPU, driver version, picture mode and the exact error text. Add the last lines of the newest log, with your user name removed from any path. Never post saves, game files or full personal paths.
