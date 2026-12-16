<p align="center"><img src="docs/logo.png" alt="VIctory Bogdy" width="136" height="136"></p>

> **El proyecto se ha mudado.** La web oficial de VIctory Bogdy es ahora **https://git.victorybogdy.com/victory-bogdy/victory-bogdy** (código, incidencias, pull requests y releases). Este repositorio queda como copia histórica y **sigue en línea porque el Launcher 1.8.0 todavía descarga de aquí**. Las incidencias nuevas, por favor, en la web nueva. Gracias por estar.

# VIctory Bogdy · V2.5.0

## [Descargar Launcher 1.8.0 para Windows x64](https://git.gtahub.st/ByBogdy/victory-bogdy/releases/download/launcher-v1.8.0/VIctory-Bogdy-Launcher.exe)

El launcher descarga, une y verifica V2.5.0 automáticamente (catálogo de motores, actualizaciones con un clic y vuelta a la versión anterior). Solo necesitas el archivo `VIctory-Bogdy-Launcher.exe`.

[English](README.md) · [Discord](https://discord.gg/Q2qbVBvW9c) · [Ko-fi](https://ko-fi.com/bybogdy) · [Soporte](https://git.gtahub.st/ByBogdy/victory-bogdy/issues) · [Notas de versión](docs/releases/v2.5.0.es.md)

### Cómo empezar

1. Guarda el launcher en una carpeta de tu usuario y ábrelo.
2. En **Versiones**, elige **V2.5.0** y pulsa **Instalar**. El launcher comprueba el SHA-256 antes de extraer los archivos.
3. Selecciona la carpeta de tu copia autorizada del juego, donde está `game_scarlett_master.exe`.
4. Pulsa **Jugar** y espera a que termine la primera preparación. Con V2.5.0 tarda unos minutos (en un PC nuevo puede superar la hora).

### Requisitos y compatibilidad

Windows x64 y una CPU con AVX2, BMI2 y FMA. Probado con AMD Radeon (V2.5 sin probar en tarjetas de 8 GB, NVIDIA ni Intel). No se incluyen archivos del juego. Haz una copia de tus partidas antes de actualizar.

[Guía rápida](docs/QUICK_START.es.md) · [Instalación manual](docs/INSTALLATION.es.md) · [Solución de problemas](docs/TROUBLESHOOTING.es.md)

### Comunidad

Únete a [Discord](https://discord.gg/Q2qbVBvW9c) para compartir resultados o [apoya el proyecto en Ko-fi](https://ko-fi.com/bybogdy). Si encuentras un error, [abre una incidencia](https://git.gtahub.st/ByBogdy/victory-bogdy/issues/new) con la versión, GPU, controlador y mensaje de error. Omite datos personales, partidas y archivos del juego.

---

[Launcher](launcher/) · [V2.5.0](https://git.gtahub.st/ByBogdy/victory-bogdy/src/tag/v2.5.0) · [GPL-3.0](LICENSE) · [Credits](docs/PROVENANCE.md)

El launcher descarga desde GTAHub PowerShell 7 portátil si falta. V2.5.0 ahorra VRAM automáticamente en tarjetas AMD de 8 GiB o menos (aún sin probar en una tarjeta de 8 GB real). Las mediciones son indicativas, no prueba: [notas de versión](docs/releases/v2.5.0.es.md). V2.5.0 incluye Intel XeSS, XeSS‑FG, XeLL, AMD FSR, SDL3 y Direct3D 12. Antes de preparar o jugar, comprueba las ocho DLL por SHA-256. Si falta alguna o está dañada, la recupera del ZIP verificado o vuelve a descargarlo si hace falta. Para Visual C++ x64 puede aparecer una solicitud de permisos de Windows.

NVIDIA sigue en pruebas. DLSS es opcional. Al seleccionar NVIDIA, el launcher descarga desde GTAHub los archivos oficiales de NVIDIA (DLSS y Streamline 2.14.16, unos 58 MB) y comprueba cada uno por SHA-256; también al pulsar Jugar si faltan. Si ya tienes el ZIP oficial `streamline-2.14.16.zip` en Descargas, lo usa en su lugar. Si no hay conexión, el juego usa FSR.
