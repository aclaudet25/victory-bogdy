# Instalar V2.4.0 desde GTAHub

**[Descargar Launcher 1.7.2 para Windows x64](https://git.gtahub.st/ByBogdy/victory-bogdy/releases/download/launcher-v1.7.2/VIctory-Bogdy-Launcher.exe)**

## Instalación manual

[English](INSTALLATION.md) · [Requisitos](QUICK_START.es.md)

Descarga las cuatro partes numeradas del ZIP desde [GTAHub](https://git.gtahub.st/ByBogdy/victory-bogdy/releases/tag/v2.4.0) a una carpeta vacía. Abre PowerShell 7 en esa carpeta. Pega el bloque para unir las partes en orden y verificar el ZIP completo. Si ya existe un ZIP con ese nombre, el comando se detendrá sin reemplazarlo.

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

Continúa solo si aparece **SHA-256 OK**. Si falla, revisa los nombres de las cuatro partes, aparta el ZIP incompleto y vuelve a intentarlo con copias nuevas. El ZIP completo ocupa 158 760 692 bytes.

Extrae el ZIP en una carpeta nueva donde tengas permiso de escritura. Conserva `LICENSE`, `NOTICE.md` y `licenses` junto al programa. Sigue [los pasos del primer inicio](QUICK_START.es.md).
