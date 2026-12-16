# Cómo arrancar la V2.3, paso a paso

La **V2.3** ([notas](https://github.com/ByBogdy/victory-bogdy/releases/tag/v2.3.0)) es la versión actual y la única en Versiones del launcher. La ruta AMD Radeon está probada en partida; la ruta NVIDIA GeForce es experimental y no se ha probado en hardware NVIDIA. Las anteriores son betas.

Necesitas:

- Windows 10 u 11 de 64 bits.
- [PowerShell 7](https://aka.ms/powershell-release?tag=stable) y el [Visual C++ Redistributable x64](https://aka.ms/vs/17/release/vc_redist.x64.exe).
- Un procesador con AVX2/BMI2/FMA (cualquier Ryzen o Intel desde Haswell).
- Una gráfica DirectX 12 Ultimate con mesh shaders: Radeon RX 6000 (RDNA 2) o posterior, o una GeForce compatible.
- Tu propia instalación autorizada del juego. La descarga no incluye el juego.

Funcionar en el PC del autor no garantiza compatibilidad con todos los equipos.

## Lo más fácil: el launcher

1. Descarga el [Launcher 1.6.0](https://github.com/ByBogdy/victory-bogdy/releases/download/launcher-v1.6.0/VIctory-Bogdy-Launcher.exe) ([notas](https://github.com/ByBogdy/victory-bogdy/releases/tag/launcher-v1.6.0)). Un launcher anterior se actualiza solo; si no lo hace, descárgalo otra vez desde ese enlace.
2. Si ya juegas con una versión anterior, haz copia de tus partidas (página **Almacenamiento**).
3. En **Ajustes**, selecciona la carpeta que contiene `game_scarlett_master.exe`.
4. En **Versiones**, instala la **V2.3**. El launcher comprueba la descarga y después trae lo que necesita tu tarjeta: los archivos de Direct3D 12 de Microsoft y SDL3, los archivos XeSS de Intel, el runtime de Visual C++ si falta (Windows pide permisos de administrador), y AMD FSR o los archivos DLSS y Streamline de NVIDIA. Cada archivo se descarga una sola vez por PC y se comprueba con un SHA-256 fijado (el instalador de Visual C++, con la firma de Microsoft).
5. Abre **Mi PC** para revisar los ajustes recomendados y pulsa **Aplicar** si quieres usarlos.
6. Abre **Jugar**, elige **AMD** o **NVIDIA** y pulsa Jugar. **Después de actualizar, la primera preparación de shaders tarda cerca de una hora o más, según el PC.** Déjala terminar; los siguientes reconocen lo que ya está preparado. **Bogdy Menu 1.0.0 (F2)** es opcional: el launcher lo instala y lo activa, y se desactiva en la página **Mods**.

## Teclas en el juego

| Tecla | Qué abre |
| --- | --- |
| F10 | Menú del motor: imagen, trazado de rayos, texturas, controles. Solo salen las opciones de tu gráfica. |
| F9 | Panel de rendimiento. |
| F2 | Bogdy Menu, si lo has activado. |

Si F10 o F9 no responden, avísanos. Guarda la partida antes de reiniciar. Si arrancas desde el launcher, elige allí el trazado de rayos: su elección manda sobre F10. Quitar el trazado de rayos usa su ajuste mínimo, lo que evita cuelgues de la GPU.

## Instalación manual con el ZIP

### 1. Descarga y extrae el ZIP completo

[Descargar el ZIP de la V2.3](https://github.com/ByBogdy/victory-bogdy/releases/download/v2.3.0/victory-bogdy-v2.3.0-windows-x64-x86-64-v3.zip). Para verificarlo, ejecuta `Get-FileHash .\victory-bogdy-v2.3.0-windows-x64-x86-64-v3.zip -Algorithm SHA256` y compara con `dec847e4701e38b4cdae19fa43e3299b99b87d862b69b20a31edf843238e978b`.

En el ZIP, botón derecho → **Extraer todo** en una carpeta nueva tuya, por ejemplo `C:\VIctory-Bogdy`. Deja juntos los archivos y las carpetas:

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

`victory-amd.exe` es un programa de línea de comandos: no lo abras directamente.

El ZIP no incluye los archivos DLSS ni Streamline de NVIDIA. Con una GeForce, usa el launcher si quieres DLSS.

### 2. Juega

Haz doble clic en `JUGAR.cmd` (`PLAY.cmd` muestra los mensajes en inglés). La primera vez pide la carpeta que contiene `game_scarlett_master.exe` y la guarda en `game-folder.txt`; borra ese archivo para elegir otra.

`PREPARAR.cmd` prepara los shaders y pipelines sin abrir el juego, para que el siguiente arranque los encuentre hechos.

**La primera preparación tarda cerca de una hora o más, según el PC.** No compares FPS mientras se ejecuta.

### 3. Archivos que faltan

Si desaparece un archivo de FSR, Direct3D 12 o SDL3 (por ejemplo, lo borra un antivirus), los scripts de arranque ejecutan `scripts\CHECK_DEPS_AMD.ps1`, que lo descarga de su fabricante y comprueba un SHA-256 fijado. Con `VICTORY_NO_AUTO_DEPS=1` se desactivan las descargas. Los archivos de `xess\` no se descargan así: extrae de nuevo el ZIP completo.

## Dónde están tus archivos

| Qué | Carpeta |
| --- | --- |
| Partidas guardadas y ajustes | `%LOCALAPPDATA%\VIctoryBogdy\data` |
| Shaders y pipelines preparados | `%LOCALAPPDATA%\VIctoryBogdy\bogdy-cache` (por defecto; el Launcher 1.6.0 permite elegir otra carpeta) |
| Registros | `%LOCALAPPDATA%\VIctoryBogdy\amd-preload-v1\logs` |

## Si algo falla

Mira [Solución de problemas](TROUBLESHOOTING.es.md). Para avisar, [abre un informe de error](https://github.com/ByBogdy/victory-bogdy/issues/new?template=bug_report.yml) con el mensaje exacto, CPU, GPU, driver y versión de Windows. Para resultados de FPS, [envía un informe de rendimiento](https://github.com/ByBogdy/victory-bogdy/issues/new?template=performance-report.yml). No publiques registros completos, partidas ni rutas personales.

Descarga solo desde la página oficial de releases: no existe ningún instalador oficial con el juego incluido.

## Discord opcional

Con Discord de escritorio abierto, la partida muestra BY BOGDY 6 PC EDITION y el logo del proyecto. No necesitas bots, tokens ni configuración. Se desactiva en el menú F10 (página Imagen). [Detalles](DISCORD_RICH_PRESENCE.md).
