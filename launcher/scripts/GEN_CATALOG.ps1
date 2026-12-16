<#
.SYNOPSIS
  Writes the engine catalog entry of a new version from its local ZIP (and parts), for the launcher.

.DESCRIPTION
  Reads <Zip> (the engine package, e.g. victory-bogdy-v2.5.0-windows-x64-x86-64-v3.zip), splits it into
  parts of <PartSize> bytes (GTAHub refuses a single file over about 100 MB) when no <PartsDir> is given,
  and computes every size and SHA-256. It then writes:
    <OutDir>\catalog.json            the catalog to publish (the embedded entries + the new one)
    <OutDir>\catalog.json.sha256     its SHA-256 (the launcher's fallback when GTAHub gives no digest)
    <OutDir>\parts\*.NNN             the parts to attach to the engine release (when split here)
  and, with -UpdateEmbedded, adds the entry to launcher\src-tauri\catalog\embedded.json, which the next
  launcher build carries (so the version installs even when GTAHub's API is down).
  Nothing is uploaded or published: it only reads the ZIP and writes files.

  Publishing, by hand, after the engine release v<X> exists with its parts attached:
    1. attach catalog.json and catalog.json.sha256 to the release tagged "engine-catalog" (create it once;
       replace the attachments to publish a newer catalog);
    2. the launcher reads it, checks its SHA-256 and shows the update notice. A launcher with the entry
       embedded does not even need it.

.EXAMPLE
  .\GEN_CATALOG.ps1 -Zip D:\rel\victory-bogdy-v2.5.0-windows-x64-x86-64-v3.zip -Tag v2.5.0 `
      -NotesEs 'Motor V2.5.' -NotesEn 'Engine V2.5.' -Reprepare -OutDir D:\rel\catalog -UpdateEmbedded
#>
param(
    [Parameter(Mandatory)][string]$Zip,
    [Parameter(Mandatory)][ValidatePattern('^v\d+\.\d+\.\d+(-[A-Za-z0-9.]+)?$')][string]$Tag,
    [string]$Name,
    [string]$NotesEs = '',
    [string]$NotesEn = '',
    [switch]$Reprepare,
    [string]$MinLauncher = '',
    [string]$PartsDir,
    [int64]$PartSize = 50331648,
    [string]$OutDir = (Join-Path (Get-Location) 'catalog-out'),
    [string]$Published = (Get-Date -Format 'yyyy-MM-dd'),
    [switch]$UpdateEmbedded
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

function Get-Sha([string]$Path) { (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant() }

$zipFile = Get-Item -LiteralPath $Zip
$expectedName = "victory-bogdy-$Tag-windows-x64-"
if (-not $zipFile.Name.StartsWith($expectedName) -or -not $zipFile.Name.EndsWith('.zip')) {
    throw "The ZIP must be named $expectedName<cpu>.zip (got $($zipFile.Name))."
}
if (-not $Name) { $Name = "VIctory Bogdy $($Tag.TrimStart('v').ToUpperInvariant())" -replace '^VIctory Bogdy ', 'VIctory Bogdy V' }
New-Item -ItemType Directory -Force $OutDir | Out-Null

# Parts: those given, or the ZIP cut into <PartSize> pieces named <zip>.001, .002...
$partFiles = @()
if ($PartsDir) {
    $partFiles = Get-ChildItem -LiteralPath $PartsDir -File | Where-Object { $_.Name -match [regex]::Escape($zipFile.Name) + '\.\d{3}$' } | Sort-Object Name
} else {
    $dest = Join-Path $OutDir 'parts'
    New-Item -ItemType Directory -Force $dest | Out-Null
    $in = [IO.File]::OpenRead($zipFile.FullName)
    try {
        $n = 1; $buf = New-Object byte[] (4MB)
        while ($in.Position -lt $in.Length) {
            $path = Join-Path $dest ('{0}.{1:000}' -f $zipFile.Name, $n)
            $out = [IO.File]::Create($path)
            try {
                $left = [Math]::Min($PartSize, $in.Length - $in.Position)
                while ($left -gt 0) {
                    $read = $in.Read($buf, 0, [int][Math]::Min($buf.Length, $left))
                    if ($read -le 0) { throw 'unexpected end of the ZIP' }
                    $out.Write($buf, 0, $read); $left -= $read
                }
            } finally { $out.Dispose() }
            $partFiles += Get-Item -LiteralPath $path
            $n++
        }
    } finally { $in.Dispose() }
}
if (-not $partFiles) { throw 'No parts.' }

# The parts, joined, must be the ZIP.
$joined = [Security.Cryptography.SHA256]::Create()
foreach ($p in $partFiles) {
    $s = [IO.File]::OpenRead($p.FullName)
    try { $b = New-Object byte[] (4MB); while (($r = $s.Read($b, 0, $b.Length)) -gt 0) { [void]$joined.TransformBlock($b, 0, $r, $null, 0) } } finally { $s.Dispose() }
}
[void]$joined.TransformFinalBlock([byte[]]::new(0), 0, 0)
$joinedSha = -join ($joined.Hash | ForEach-Object { $_.ToString('x2') })
$zipSha = Get-Sha $zipFile.FullName
if ($joinedSha -ne $zipSha) { throw "The parts joined ($joinedSha) are not the ZIP ($zipSha)." }

$parts = @($partFiles | ForEach-Object { [ordered]@{ name = $_.Name; size = $_.Length; sha256 = Get-Sha $_.FullName } })
$total = 0; foreach ($q in $parts) { $total += $q.size }
if ($total -ne $zipFile.Length) { throw 'The parts do not add up to the ZIP size.' }

# The libraries a repair checks (read out of the ZIP: AMD and Intel's, D3D12, SDL3).
Add-Type -AssemblyName System.IO.Compression.FileSystem
$runtime = @()
$archive = [IO.Compression.ZipFile]::OpenRead($zipFile.FullName)
try {
    foreach ($e in $archive.Entries) {
        if ($e.FullName -match '^(D3D12/D3D12Core\.dll|SDL3\.dll|fsr/[^/]+\.dll|xess/[^/]+\.(dll|txt))$') {
            $st = $e.Open()
            try { $ms = [IO.MemoryStream]::new(); $st.CopyTo($ms); $h = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($ms.ToArray())).ToLowerInvariant() } finally { $st.Dispose() }
            $runtime += [ordered]@{ path = $e.FullName; sha256 = $h }
        }
    }
} finally { $archive.Dispose() }

$entry = [ordered]@{
    tag = $Tag; name = $Name; published = $Published
    zip_name = $zipFile.Name; zip_sha256 = $zipSha; zip_size = $zipFile.Length
    parts = $parts
    notes = [ordered]@{ es = $NotesEs; en = $NotesEn }
    reprepare = [bool]$Reprepare
    min_launcher = $MinLauncher
    runtime_files = $runtime
}

$embeddedPath = Join-Path $PSScriptRoot '..\src-tauri\catalog\embedded.json'
$existing = if (Test-Path $embeddedPath) { (Get-Content -Raw $embeddedPath | ConvertFrom-Json).engines } else { @() }
$engines = @($existing | Where-Object { $_.tag -ne $Tag }) + @([pscustomobject]$entry)
$catalog = [ordered]@{ schema = 1; generated = $Published; engines = $engines }
$json = $catalog | ConvertTo-Json -Depth 8
$outJson = Join-Path $OutDir 'catalog.json'
[IO.File]::WriteAllText($outJson, $json + "`n", [Text.UTF8Encoding]::new($false))
[IO.File]::WriteAllText("$outJson.sha256", "$(Get-Sha $outJson)  catalog.json`n", [Text.UTF8Encoding]::new($false))
if ((Get-Item $outJson).Length -gt 262144) { throw 'catalog.json is over the launcher''s 256 KiB limit.' }
if ($UpdateEmbedded) {
    [IO.File]::WriteAllText($embeddedPath, $json + "`n", [Text.UTF8Encoding]::new($false))
    Write-Host "Embedded catalog updated: $embeddedPath (rebuild the launcher to carry it)"
}
Write-Host "Entry $Tag written. Catalog: $outJson"
Write-Host "Attach to the engine release ${Tag}: $(@($partFiles | ForEach-Object Name) -join ', ')"
Write-Host 'Attach to the release "engine-catalog": catalog.json and catalog.json.sha256 (nothing was uploaded).'
