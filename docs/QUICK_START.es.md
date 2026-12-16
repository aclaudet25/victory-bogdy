# VIctory Bogdy V2.4.0 para Windows

[English](QUICK_START.en.md) · [Descargas en GTAHub](https://git.gtahub.st/ByBogdy/victory-bogdy/releases/tag/v2.4.0)

Puedes instalar V2.4.0 sin launcher. El launcher 1.7.1 está en pruebas privadas y queda pendiente comprobar la descarga.

Necesitas Windows x64, una CPU con AVX2, BMI2 y FMA, PowerShell 7, Visual C++ Redistributable x64 y tu propia instalación autorizada del juego. Se ha probado en Radeon. El soporte para GeForce es experimental.

1. Descarga **las cuatro partes** que terminan en `.zip.001`, `.zip.002`, `.zip.003` y `.zip.004` desde [V2.4.0](https://git.gtahub.st/ByBogdy/victory-bogdy/releases/tag/v2.4.0). Guárdalas juntas con sus nombres originales.
2. [Une y verifica el ZIP](INSTALLATION.es.md) y extrae el archivo completo con sus carpetas. El ejecutable suelto carece de los archivos auxiliares.
3. Haz doble clic en **JUGAR.cmd**. Selecciona la carpeta que contiene `game_scarlett_master.exe`. La ruta se guarda en `game-folder.txt`. Para cambiarla, borra ese archivo de texto.

Puedes ejecutar **PREPARAR.cmd** para preparar los shaders y pipelines antes de jugar. Los registros están en `%LOCALAPPDATA%\VIctoryBogdy\amd-preload-v1\logs`. Al [comunicar un problema](https://git.gtahub.st/ByBogdy/victory-bogdy/issues), indica la GPU, el controlador y el mensaje de error. Elimina las rutas personales y nunca adjuntes archivos del juego ni partidas.
