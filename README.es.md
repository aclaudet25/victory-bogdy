# VIctory Bogdy

<p align="center"><img src="site/logo.svg" alt="Logo de BY BOGDY" width="180" height="180"></p>

[![Validación](https://github.com/ByBogdy/victory-bogdy/actions/workflows/validate.yml/badge.svg)](https://github.com/ByBogdy/victory-bogdy/actions/workflows/validate.yml) · [English](README.md) · [Web](https://bybogdy.github.io/victory-bogdy/) · [Inicio rápido](docs/QUICK_START.es.md) · [Discord](https://discord.gg/Q2qbVBvW9c) · [Apoyar en Ko-fi](https://ko-fi.com/bybogdy)

VIctory Bogdy adapta el entorno de ejecución de consola VIctory a Windows x64. La **V2.4** está centrada en **AMD Radeon** y ofrece también una ruta para **NVIDIA GeForce**. Las pruebas en partida se hicieron en AMD Radeon; la ruta NVIDIA es experimental y no se ha probado en hardware NVIDIA. Usa tu propia instalación autorizada del juego.

Proyecto comunitario independiente con licencia GPL-3.0-or-later, sin afiliación ni respaldo de ninguna editora de videojuegos. Todas las marcas pertenecen a sus propietarios.

## Qué descargar

| Descarga | Cuándo elegirla |
| --- | --- |
| [**Launcher 1.7.0**](https://github.com/ByBogdy/victory-bogdy/releases/download/launcher-v1.7.0/VIctory-Bogdy-Launcher.exe) | La forma más fácil. Detecta la gráfica, instala la V2.4, descarga los componentes que necesita tu tarjeta (una sola vez por PC), prepara los shaders y permite elegir AMD o NVIDIA. |
| [**V2.4** · ZIP](https://github.com/ByBogdy/victory-bogdy/releases/download/v2.4.0/victory-bogdy-v2.4.0-windows-x64-x86-64-v3.zip) | AMD Radeon (probada en partida) y NVIDIA GeForce (experimental, sin probar en hardware NVIDIA). Funciona sin launcher: extrae y haz doble clic en `JUGAR.cmd`. Necesita un procesador con AVX2/BMI2/FMA (cualquier Ryzen o Intel desde Haswell). SHA-256 `b02963f4b084e674087864ac97f774028cc7dbe97bbffaa8ea0151ea9048b840`. |

¿Algún problema? [Reporta un fallo](https://github.com/ByBogdy/victory-bogdy/issues/new?template=bug_report.yml) o [envía un informe de rendimiento](https://github.com/ByBogdy/victory-bogdy/issues/new?template=performance-report.yml).

La V2.4 y la V2.3 son las dos versiones en Versiones del launcher. Todas las anteriores están en Betas, marcadas como prelanzamiento en la [página de versiones](https://github.com/ByBogdy/victory-bogdy/releases).

## Antes de empezar

- Windows 10 u 11 de 64 bits, [PowerShell 7](https://aka.ms/powershell-release?tag=stable), el [Visual C++ Redistributable x64](https://aka.ms/vs/17/release/vc_redist.x64.exe) y una gráfica DirectX 12 Ultimate con mesh shaders. La ruta AMD requiere **Radeon RX 6000 (RDNA 2) o posterior**. La ruta NVIDIA requiere hardware compatible y sigue siendo experimental. El launcher utiliza WebView2.
- Conserva el juego completo en su propia carpeta. Se te pide esa carpeta una vez.
- **Después de actualizar, la primera preparación de shaders tarda cerca de una hora o más, según el PC.** Pasa una sola vez; déjala terminar.
- Haz copia de tus partidas antes de cambiar de versión (la página **Almacenamiento** del launcher lo hace).

### Primer inicio con el launcher

1. Abre `VIctory-Bogdy-Launcher.exe`. En **Ajustes**, selecciona la carpeta que contiene `game_scarlett_master.exe`.
2. En **Versiones**, instala la **V2.4**. El launcher comprueba la descarga y después trae los componentes que necesita tu gráfica.
3. Abre **Mi PC** para revisar los ajustes recomendados y pulsa **Aplicar** si quieres usarlos.
4. Abre **Jugar**, elige **AMD** o **NVIDIA** y deja que termine la primera preparación. **Bogdy Menu 1.0.0 (F2)** es opcional: el launcher lo instala y lo activa, y se desactiva en la página **Mods**. Si ya tenías uno anterior, pulsa **Instalar / actualizar** en esa página.
5. En el juego, **F10** abre el menú del motor y **F9** el panel de rendimiento. Solo salen las opciones de tu gráfica. Si arrancas desde el launcher, elige allí el trazado de rayos.

### Instalación manual con el ZIP

Extrae el ZIP completo en una carpeta nueva y haz doble clic en `JUGAR.cmd` (o `PLAY.cmd` para mensajes en inglés). Pregunta la carpeta del juego una vez. `PREPARAR.cmd` prepara los shaders sin abrir el juego. Detalles en el [inicio rápido](docs/QUICK_START.es.md).

Para verificar el ZIP de la V2.4, ejecuta esto en la carpeta de descargas y compara el resultado con `b02963f4b084e674087864ac97f774028cc7dbe97bbffaa8ea0151ea9048b840`.

```powershell
Get-FileHash .\victory-bogdy-v2.4.0-windows-x64-x86-64-v3.zip -Algorithm SHA256
```

## Novedades de la V2.4

- **Muchos menos tirones**: en el mismo PC y con los mismos ajustes, 15,9 tirones por minuto frente a 43,7 en la V2.3, y 0,79 tirones de más de 100 ms por minuto frente a 2,22. En AMD el juego da prioridad a los traductores de listas de dibujo mientras el título los espera y cede el hilo de lectura de disco.
- **Los árboles lejanos se ven mucho más nítidos.**
- **Ultrapanorámico (21:9, 32:9)**: Auto, Sí o No en el launcher y en el menú F10.
- **Opción de HDR «Siempre activado»** (con aviso si Windows tiene el HDR apagado).
- **Mejor en AMD RDNA** y soporte experimental para Intel Arc. Mejoras de audio y varios arreglos de los informes de la comunidad.
- **Bogdy Menu 1.0 incluido** (F2).
- **Launcher 1.7.0**: 44 opciones del F10 en la página Jugar, ultrapanorámico y HDR, una recomendación Baja / Media / Alta en «Analizar mi PC», un informe ZIP que oculta datos personales, arranque seguro tras un cierre inesperado, la página Jugar reorganizada y una capa experimental para Linux. En AMD arranca con la imagen recomendada (1440p, AMD FSR ultra quality) y la generación de fotogramas FSR 2X.

[Notas de la V2.4](docs/releases/v2.4.0.md) · [Changelog](CHANGELOG.md)

## Rendimiento en el equipo de pruebas

Componentes y ajustes de Windows: **[equipo de pruebas](docs/TEST_PC.es.md)**. Mismo PC (RX 9060 XT + Ryzen 5 3600X), mismos ajustes (2560x1440, AMD FSR ultra quality, generación de fotogramas FSR 2X), mismo recorrido por la ciudad densa, ambas lanzadas desde el launcher; **una persona probando y una partida corta por versión (4,5 y 5,1 minutos)**, así que tómalo como orientación, no como garantía.

| | V2.3 | V2.4 |
| --- | --- | --- |
| FPS medios | 27,2 | 28,5 |
| Tirones por minuto | 43,7 | 15,9 |
| Tirones de más de 100 ms por minuto | 2,22 | 0,79 |
| Segundos perdidos por tirones y minuto | 3,68 | 1,54 |
| FPS, 6.000-7.999 llamadas de dibujo | 22,1 | 23,4 |
| FPS, 8.000+ llamadas de dibujo | 19,6 | 21,4 |

La V2.4 mejora sobre todo la fluidez; los FPS suben solo un poco (cerca de un 6-9 % en las escenas más pesadas).

## Diagnóstico y comunicación de incidencias

**[Todos los errores comunes y sus soluciones](docs/TROUBLESHOOTING.es.md)** · [Seguridad](SECURITY.md)

| Síntoma | Qué comprobar |
| --- | --- |
| El ejecutable muestra la ayuda y se cierra | Arranca desde el launcher o con `JUGAR.cmd` del ZIP completo. |
| «Faltan archivos» al arrancar | `scripts\CHECK_DEPS_AMD.ps1` descarga de su fabricante el archivo de FSR, Direct3D 12 o SDL3 que falte y comprueba un SHA-256 fijado. Para `xess\`, o si no puede (sin conexión, `VICTORY_NO_AUTO_DEPS=1`), extrae de nuevo el ZIP completo. |
| Tirones cuando aparecen efectos nuevos | Puede que aún se estén compilando pipelines. Mira [Solución de problemas](docs/TROUBLESHOOTING.es.md#imagen-y-rendimiento). |
| El trazado de rayos no se puede cambiar en F10 | Manda el interruptor de trazado de rayos del launcher. Cámbialo allí. |
| El ejecutable no coincide con el manifiesto | Extrae la misma versión del ZIP en una carpeta vacía. Conserva juntos el ejecutable y `build-info.json`. |

Para comunicar un problema, indica la versión, la zona o cinemática, el modo de imagen, la calidad de FSR y si usabas generación de fotogramas o trazado de rayos. Añade CPU, GPU, versión del controlador y el mensaje de error exacto, si lo hubo. En **Rendimiento** puedes revisar y copiar el informe antes de enviarlo. Omite las rutas personales y los archivos del juego. [Abrir una incidencia](https://github.com/ByBogdy/victory-bogdy/issues) · [Guía de inicio rápido](docs/QUICK_START.es.md)

## Discord Rich Presence

Con Discord de escritorio abierto, la partida puede mostrar **BY BOGDY 6 PC EDITION** con el logo del proyecto. No necesitas cuenta, token ni configuración, y se respetan tus ajustes de privacidad de Discord. Se desactiva en el menú F10 (página Imagen) o con `VICTORY_DISCORD_PRESENCE=0`. [Detalles](docs/DISCORD_RICH_PRESENCE.md).

## Compilar desde el código

El código de la V2.4 está en la etiqueta [`v2.4.0`](https://github.com/ByBogdy/victory-bogdy/tree/v2.4.0); `main` contiene este README, la web y una copia antigua del motor.

```powershell
git clone --branch v2.4.0 https://github.com/ByBogdy/victory-bogdy.git
Set-Location -LiteralPath ./victory-bogdy
pwsh -NoProfile -File ./scripts/BUILD_AMD.ps1
```

Necesitas la toolchain fijada de Rust 1.98.1, Microsoft C++ Build Tools y el Windows SDK.

## Documentación

[Changelog](CHANGELOG.md) · [Equipo de pruebas](docs/TEST_PC.es.md) · [Procedencia](docs/PROVENANCE.md) · [Avisos de terceros](docs/THIRD_PARTY_NOTICES.md) · [Aviso legal](docs/LEGAL_AND_ASSETS.md)

## Créditos, licencia y privacidad

GPL-3.0-or-later. El runtime original y cada aportación reutilizada conservan su autoría y licencia de origen: [procedencia](docs/PROVENANCE.md) · [avisos de terceros](docs/THIRD_PARTY_NOTICES.md). Las releases no contienen archivos del juego, cachés, partidas, logs privados, identificadores de máquina ni credenciales. El runtime no concede ni afirma ninguna licencia del juego.

Comunidad: **https://discord.gg/Q2qbVBvW9c**
