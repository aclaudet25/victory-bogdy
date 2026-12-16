<p align="center"><img src="docs/logo.svg" alt="VIctory Bogdy" width="136" height="136"></p>

# VIctory Bogdy · V2.4.0

[English](README.md) · [Notas de versión](https://git.gtahub.st/ByBogdy/victory-bogdy/releases/tag/v2.4.0) · [Soporte](https://git.gtahub.st/ByBogdy/victory-bogdy/issues) · [Código fuente](https://git.gtahub.st/ByBogdy/victory-bogdy/src/tag/v2.4.0)

VIctory Bogdy es un entorno de compatibilidad experimental para Windows x64. Se ha probado en partida con AMD Radeon. El soporte para NVIDIA GeForce es experimental y queda pendiente de prueba en hardware NVIDIA. Necesitas tu propia copia autorizada del juego.

## Descargar V2.4.0

**Descarga las cuatro partes** · 151.4 MiB en total

[Parte 1 · .001](https://git.gtahub.st/ByBogdy/victory-bogdy/releases/download/v2.4.0/victory-bogdy-v2.4.0-windows-x64-x86-64-v3.zip.001) · [Parte 2 · .002](https://git.gtahub.st/ByBogdy/victory-bogdy/releases/download/v2.4.0/victory-bogdy-v2.4.0-windows-x64-x86-64-v3.zip.002) · [Parte 3 · .003](https://git.gtahub.st/ByBogdy/victory-bogdy/releases/download/v2.4.0/victory-bogdy-v2.4.0-windows-x64-x86-64-v3.zip.003) · [Parte 4 · .004](https://git.gtahub.st/ByBogdy/victory-bogdy/releases/download/v2.4.0/victory-bogdy-v2.4.0-windows-x64-x86-64-v3.zip.004)

Guarda los cuatro archivos en la misma carpeta y conserva sus nombres originales. El launcher 1.7.1 está en pruebas privadas. Puedes instalar esta versión a mano sin el launcher.

### Instalar y jugar

1. Haz una copia de seguridad de tus partidas. Mantén el juego en su propia carpeta.
2. Abre el archivo **.zip.001** con 7-Zip y extrae el contenido en una carpeta vacía. 7-Zip lee las otras tres partes automáticamente.
3. Haz doble clic en `JUGAR.cmd` para español o en `PLAY.cmd` para inglés. Cuando te lo pida, selecciona la carpeta que contiene `game_scarlett_master.exe`.
4. Deja que termine la primera preparación de shaders. Puede tardar una hora o más.

### Requisitos

- Windows 10 u 11 x64 · PowerShell 7 · Visual C++ Redistributable x64.
- CPU x86-64-v3 (AVX2, BMI2, FMA).
- DirectX 12 Ultimate con mesh shaders. En AMD se recomienda Radeon RX 6000 (RDNA 2) o posterior.

<details>
<summary>Verificar el ZIP completo con SHA-256</summary>

Opcional. Abre PowerShell 7 en la carpeta de descarga y ejecuta estos comandos. Calculan el hash de las cuatro partes en orden sin crear una segunda copia. Compara el resultado con el valor de abajo antes de extraer.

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

## Ayuda e incidencias

Si falla la extracción, comprueba que los nombres terminen en `.001` a `.004` y que las cuatro descargas hayan terminado. Las tres primeras partes ocupan 48 MiB cada una. La última es más pequeña.

[Consulta las incidencias](https://git.gtahub.st/ByBogdy/victory-bogdy/issues) o [abre una nueva](https://git.gtahub.st/ByBogdy/victory-bogdy/issues/new). Indica la versión, CPU, GPU, controlador, pasos para reproducir el problema y mensaje de error exacto. Elimina las rutas personales y nunca adjuntes archivos del juego, partidas ni credenciales.

---

Proyecto independiente de la comunidad · [GPL-3.0-or-later](LICENSE) · [Avisos de terceros](https://git.gtahub.st/ByBogdy/victory-bogdy/src/tag/v2.4.0/NOTICE.md)
