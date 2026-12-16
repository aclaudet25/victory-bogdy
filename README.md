<p align="center"><img src="docs/logo.svg" alt="VIctory Bogdy" width="136" height="136"></p>

# VIctory Bogdy · V2.4.0

[Español](README.es.md) · [Release notes](https://git.gtahub.st/ByBogdy/victory-bogdy/releases/tag/v2.4.0) · [Support](https://git.gtahub.st/ByBogdy/victory-bogdy/issues) · [Source code](https://git.gtahub.st/ByBogdy/victory-bogdy/src/tag/v2.4.0)

VIctory Bogdy is an experimental compatibility runtime for Windows x64. Gameplay has been tested on AMD Radeon. NVIDIA GeForce support is experimental and untested on NVIDIA hardware. You need your own authorized copy of the game.

## Download V2.4.0

**Download all four parts** · 151.4 MiB total

[Part 1 · .001](https://git.gtahub.st/ByBogdy/victory-bogdy/releases/download/v2.4.0/victory-bogdy-v2.4.0-windows-x64-x86-64-v3.zip.001) · [Part 2 · .002](https://git.gtahub.st/ByBogdy/victory-bogdy/releases/download/v2.4.0/victory-bogdy-v2.4.0-windows-x64-x86-64-v3.zip.002) · [Part 3 · .003](https://git.gtahub.st/ByBogdy/victory-bogdy/releases/download/v2.4.0/victory-bogdy-v2.4.0-windows-x64-x86-64-v3.zip.003) · [Part 4 · .004](https://git.gtahub.st/ByBogdy/victory-bogdy/releases/download/v2.4.0/victory-bogdy-v2.4.0-windows-x64-x86-64-v3.zip.004)

Save the four files in one folder and keep their original names. Launcher 1.7.1 is in private testing. The manual installation below works without it.

### Install and play

1. Back up your saves. Keep your game installation in a separate folder.
2. Open the **.zip.001** file with 7-Zip and extract to an empty folder. 7-Zip reads the other three parts automatically.
3. Double-click `PLAY.cmd` for English or `JUGAR.cmd` for Spanish. When prompted, select the folder containing `game_scarlett_master.exe`.
4. Let the first shader preparation finish. It may take an hour or more.

### Requirements

- Windows 10 or 11 x64 · PowerShell 7 · Visual C++ Redistributable x64.
- CPU x86-64-v3 (AVX2, BMI2, FMA).
- DirectX 12 Ultimate with mesh shaders. Recommended for AMD Radeon RX 6000 (RDNA 2) or newer.

<details>
<summary>Verify the complete ZIP with SHA-256</summary>

Optional. In PowerShell 7, run these commands from the download folder. They hash the parts in order without creating a second copy. Compare the result with the value below before extracting.

```powershell
$zip = 'victory-bogdy-v2.4.0-windows-x64-x86-64-v3.zip'
$hash = [System.Security.Cryptography.IncrementalHash]::CreateHash('SHA256')
try {
    foreach ($n in 1..4) {
        $path = (Resolve-Path -LiteralPath "$zip.00$n" -ErrorAction Stop).Path
        $hash.AppendData([System.IO.File]::ReadAllBytes($path))
    }
    [System.BitConverter]::ToString($hash.GetHashAndReset()).Replace('-', '').ToLowerInvariant()
} finally {
    $hash.Dispose()
}
```

```text
b02963f4b084e674087864ac97f774028cc7dbe97bbffaa8ea0151ea9048b840
```

</details>

## Help and bug reports

If extraction fails, check that filenames end in `.001` through `.004` and that all four downloads finished. The first three parts are 48 MiB each. The last part is smaller.

[Search existing issues](https://git.gtahub.st/ByBogdy/victory-bogdy/issues) or [open an issue](https://git.gtahub.st/ByBogdy/victory-bogdy/issues/new). Include the version, CPU, GPU, driver, steps to reproduce and exact error. Remove personal paths and never attach game files, saves or credentials.

---

Independent community project · [GPL-3.0-or-later](LICENSE) · [Third-party notices](https://git.gtahub.st/ByBogdy/victory-bogdy/src/tag/v2.4.0/NOTICE.md)
