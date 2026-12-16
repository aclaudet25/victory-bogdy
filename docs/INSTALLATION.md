# Install V2.4.0 from GTAHub

**[Download Launcher 1.7.3 for Windows x64](https://git.gtahub.st/ByBogdy/victory-bogdy/releases/download/launcher-v1.7.3/VIctory-Bogdy-Launcher.exe)**

## Manual installation

[Español](INSTALLATION.es.md) · [Requirements](QUICK_START.en.md)

Download the four numbered ZIP parts from [GTAHub](https://git.gtahub.st/ByBogdy/victory-bogdy/releases/tag/v2.4.0) to an empty folder. Open PowerShell 7 in that folder. Paste this block to join the parts in order and verify the complete ZIP. It will refuse to overwrite an existing ZIP.

```powershell
$zip = 'victory-bogdy-v2.4.0-windows-x64-x86-64-v3.zip'
$parts = 1..4 | ForEach-Object { Get-Item -LiteralPath ('{0}.{1:000}' -f $zip, $_) -ErrorAction Stop }
$target = Join-Path $PWD.Path $zip
$output = [IO.File]::Open($target, 'CreateNew', 'Write')
try {
    foreach ($part in $parts) {
        $inputFile = $part.OpenRead()
        try { $inputFile.CopyTo($output) } finally { $inputFile.Dispose() }
    }
} finally { $output.Dispose() }
$hash = (Get-FileHash -LiteralPath $target -Algorithm SHA256).Hash
if ($hash -ne 'b02963f4b084e674087864ac97f774028cc7dbe97bbffaa8ea0151ea9048b840') {
    throw 'SHA-256 ERROR'
}
Write-Output 'SHA-256 OK'
```

Proceed only after **SHA-256 OK**. On error, check all four file names, move the incomplete ZIP aside and retry with fresh copies. The expected ZIP size is 158,760,692 bytes.

Extract the resulting ZIP into a new folder you can write to. Keep `LICENSE`, `NOTICE.md` and `licenses` with the program. Follow [the first launch steps](QUICK_START.en.md).
