# Errores comunes y soluciones

[English](TROUBLESHOOTING.md)

Fallos conocidos de la V2.3 (y de versiones anteriores donde se indica) y qué hacer con cada uno. «Conocido» no significa arreglado.

## Tarjetas gráficas compatibles

La V2.3 tiene una ruta AMD Radeon, probada en partida, y una ruta NVIDIA GeForce experimental (sin probar en hardware NVIDIA). La ruta AMD necesita una tarjeta **AMD Radeon RX 6000 (RDNA 2) o más nueva**. Las RX 6000 no están probadas en nuestro PC.

**Las RX 5000 (RDNA 1: RX 5500, 5600, 5700) no son compatibles.** Les faltan dos cosas que necesita el juego: los mesh shaders, que dibujan parte del mundo, y las barreras mejoradas de D3D12. No se puede arreglar cambiando ajustes. Las tarjetas más antiguas (RX 500, Vega) tampoco son compatibles.

## Al abrir el juego

| Qué ves | Por qué | Qué hacer |
| --- | --- | --- |
| `PLAY_AMD.ps1` no está firmado digitalmente | Windows ha bloqueado un script descargado, o tienes el código fuente (**Code → Download ZIP**, carpeta `victory-bogdy-main`), que no trae `victory-amd.exe`. | Usa el launcher o `JUGAR.cmd` del ZIP de la release. Si hace falta: botón derecho en el ZIP → Propiedades → Desbloquear, y extráelo otra vez. |
| El programa muestra la ayuda y se cierra | Se abrió `victory-amd.exe` directamente. | Arranca desde el launcher o con `JUGAR.cmd` del ZIP completo. |
| Hace falta PowerShell 7 | Falta PowerShell 7. | Instálalo y abre el archivo otra vez. |
| Hace falta Visual C++ Redistributable | Falta el runtime x64. | Instálalo desde [Microsoft](https://aka.ms/vs/17/release/vc_redist.x64.exe). |
| `game_scarlett_master.exe` no está en la carpeta | La carpeta del juego no es la correcta o el archivo cambió de nombre. | Elige la carpeta correcta y conserva el nombre original. Con el ZIP, borra `game-folder.txt` para que la vuelva a preguntar. |
| Faltan archivos | Un componente (`fsr\`, `D3D12\`, `xess\` o `SDL3.dll`) no está junto a `victory-amd.exe`; un antivirus o una extracción incompleta pueden quitarlo. | Arranca otra vez: los scripts descargan de su fabricante el archivo de FSR, Direct3D 12 o SDL3 que falte y comprueban un SHA-256 fijado (`VICTORY_NO_AUTO_DEPS=1` lo desactiva). Para `xess\`, extrae de nuevo el ZIP completo. |
| El registro nombra funciones de `libHttpClient.GDK.dll` que faltan y el juego se cierra con `0x80000003` | Esa biblioteca es un archivo del propio juego y no está en la carpeta elegida. No existe ningún paquete de dependencias aparte. | Comprueba que la carpeta es la que tiene `game_scarlett_master.exe`, que `libHttpClient.GDK.dll` está en ella y que el antivirus no la ha puesto en cuarentena. Recupérala de tu propia copia; no la descargues de otros sitios. |
| El registro dice `the host device has no D3D12 enhanced barriers` | La tarjeta o el driver son demasiado antiguos. | Actualiza el driver y mira las tarjetas compatibles arriba. |

## Imagen y rendimiento

| Qué ves | Por qué | Qué hacer |
| --- | --- | --- |
| El primer arranque tarda muchísimo | Se están preparando shaders y pipelines. Después de actualizar, la primera preparación tarda cerca de una hora o más, según el PC. Pasa una vez. | Deja que termine. No compares FPS mientras tanto. |
| El juego aún no te da el control y muestra una tarjeta de carga con un contador | El juego espera hasta que los pipelines de la lista estén hechos. | Espera. |
| Tirones cuando aparecen efectos nuevos (explosiones, sitios nuevos) | Un pipeline que se ve por primera vez hay que crearlo. | Todos los pipelines de la lista se preparan antes de darte el control; deja que termine el contador y manda el log si sigue pasando. |
| El trazado de rayos no se puede cambiar en F10 | El launcher envía su propia elección, que manda. | Cambia el trazado de rayos en el launcher. |
| Borrosidad lejana, sobre todo en árboles (avisada en la V2.1) | No está confirmado ningún arreglo del detalle lejano. | [Hilo del problema conocido](https://git.gtahub.st/ByBogdy/victory-bogdy/issues). Cuéntanos qué ves en la V2.3. |
| Sombras en bloques, como escalones, en interiores con una tarjeta RX 9000 (incidencias [16](https://git.gtahub.st/ByBogdy/victory-bogdy/issues/16) y [13](https://git.gtahub.st/ByBogdy/victory-bogdy/issues/13)) | Avisado en una RX 9070 XT con V2.4.0 y V2.5.0: sombras de luces con RT por encima de bajo. Las sombras del sol en alto y el preajuste de trazado de rayos no eran la causa. La causa en el motor no se ha encontrado. | Pon **Sombras de luces con RT** (`rt_local_shadows`) en bajo. En `settings.ini` (`rt_local_shadows = low`) tiene que estar antes de arrancar; cambiar la fila en F10 durante la partida no cambió el resultado en ese aviso. Los niveles Medio y Alto del launcher la ponen en bajo en tarjetas RX 9000. |
| Las texturas o carreteras aparecen tarde | Arreglado en la V2.3 en AMD (más hilos de descompresión). | Actualiza a la V2.3. |
| El HUD o el texto se ven dobles con la generación de fotogramas FSR | Arreglado en la V2.3. | Actualiza a la V2.3. |
| Los objetos en movimiento se ven dobles o la generación de fotogramas va a saltos | Generación de fotogramas con pocos FPS reales. | Apágala en el menú F10 (o en el launcher). |
| La memoria de la gráfica está llena (fila VRAM del panel F9) | Las texturas son demasiado grandes para la tarjeta. | Baja el detalle de texturas en F10 o el objetivo de memoria en el launcher. |

## Teclado y mando

| Qué ves | Por qué | Qué hacer |
| --- | --- | --- |
| El mando funciona y el teclado no | La causa no está confirmada. | Comprueba que el menú F10 está cerrado, haz clic en la ventana del juego y cuenta qué cambiaste. |
| ¿Qué tecla hace cada cosa? | El teclado y el ratón se pueden cambiar. | Mira la página Controles del menú F10 (se guarda en `bindings.ini`). |

## Cierres

Los registros de cada arranque están en `%LOCALAPPDATA%\VIctoryBogdy\amd-preload-v1\logs`. Pega la ruta en la barra de direcciones del Explorador de archivos.

| Qué ves | Por qué | Qué hacer |
| --- | --- | --- |
| `device removed` / `device hung` (`0x887A0005` o `0x887A0006`) | La tarjeta gráfica dejó de responder. Se ha avisado en algunas RDNA 4 y RDNA 2. | La V2.3 trae arreglos de estabilidad, y quitar el trazado de rayos usa ahora su ajuste mínimo para evitar cuelgues de la GPU. Actualiza el driver AMD Adrenalin y quita overclock o undervolt mientras pruebas. El arranque siguiente a un cuelgue graba solo datos extra (DRED): envíanos ese registro. |
| `0xC0000409`, `WaterTarget` | El juego usa la gráfica equivocada (la integrada de un portátil) o la tarjeta se ha quedado sin memoria. | En **Configuración de Windows → Sistema → Pantalla → Gráficos**, pon `victory-amd.exe` en **Alto rendimiento**. En tarjetas de 6 a 8 GB, baja los ajustes de texturas. |

## ¿Sigue fallando?

[Abre un informe](https://git.gtahub.st/ByBogdy/victory-bogdy/issues) con la versión, CPU, GPU, versión del driver, modo de imagen y el texto exacto del error. Añade las últimas líneas del registro más reciente, quitando tu nombre de usuario de las rutas. No publiques partidas, archivos del juego ni rutas personales completas.
