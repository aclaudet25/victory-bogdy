# Variables de entorno · V2.5

[English](environment-variables.md)

Esta página resume solo lo nuevo de V2.5.0. Todas son **solo de ejecución**: no cambian la identidad de la caché de shaders y no obligan a preparar otra vez. Un valor que pongas tú siempre gana al del script. Se ponen en el entorno de Windows o en `VICTORY_TEST_ENV` antes de jugar.

## Por defecto en tarjetas AMD de 8,5 GiB o menos

| Variable | Por defecto | Qué hace |
| --- | --- | --- |
| `BOGDY_PIPELINE_FAMILY` | `1` en tarjetas AMD de 8,5 GiB o menos (lo pone `ENV_AMD.ps1`); sin poner (`0`) en el motor, en AMD más grandes (16 GiB: se hacen todos los pipelines al arrancar, como en V2.4) y en otras tarjetas | Cuando un dibujo pide por primera vez un pipeline no hecho, se piden también, en segundo plano, los que comparten su vertex o mesh shader (hasta 64). `0`, `off`, `false` o `no` apaga también `BOGDY_PIPELINE_HOLD=drawn`. |
| `BOGDY_PIPELINE_HOLD` | `drawn` en tarjetas AMD de 8,5 GiB o menos; `all` en el motor, en AMD más grandes y en otras tarjetas | `drawn`: el menú solo espera a los pipelines dibujados en arranques anteriores. Sin lista de arranques anteriores (menos de 200 entradas) espera a todos y lo avisa en el log. `all` deja solo la familia. |
| `VICTORY_VRAM_SAVING` | activo | `0` apaga el ahorro de VRAM de las tarjetas AMD de 8 GiB o menos (ver abajo). |

## Ahorro de VRAM (solo AMD de 8 GiB o menos)

Activo solo con AMD y 8 GiB de VRAM (más 512 MiB de margen) o menos; no cambia texturas, LOD, trazado de rayos ni resolución. Con más VRAM los valores son los de V2.4. No probado en una tarjeta de 8 GB real.

| Variable | Por defecto | Qué hace |
| --- | --- | --- |
| `BOGDY_ZEROED_HEAPS` | solo AMD de 8 GiB o menos | Los buffers pequeños que empiezan a cero van a heaps de subida en vez de recursos committed. `1` lo fuerza en AMD, `0` lo apaga. |
| `BOGDY_HEAP_SPARE_SECS` | 5 s en AMD de 8 GiB o menos; 0 en el resto | Segundos que un heap vacío se conserva antes de soltarse. |
| `BOGDY_RESIDENCY_PRIORITY` | solo AMD de 8 GiB o menos | Cambia solo el orden en que Windows cede memoria bajo presión. `1` en cualquier AMD, `0` lo apaga. |
| `BOGDY_ZERO_RETRY` | solo AMD de menos de 10 GiB | Reintenta en un fotograma posterior un buffer de ceros que no se pudo crear. |

## Informe de fallo

| Variable | Por defecto | Qué hace |
| --- | --- | --- |
| `BOGDY_CRASH_MINIDUMP` | `1` | Tras una excepción no controlada, `crashes.log` añade una línea con tarjeta, controlador, VRAM y ajustes, y se escribe `crash.dmp` (un solo fichero, máximo 24 MiB, sin memoria del juego). `0` desactiva el volcado; la línea se mantiene. |

## Experimentales (apagados por defecto)

| Variable | Qué hace y riesgo |
| --- | --- |
| `BOGDY_KEEP_COMPUTE` | Suelta pipelines compute que ningún dispatch usó en arranques anteriores. Puede omitir un dispatch un fotograma. Solo para quien mide. |
| `BOGDY_THREAD_CAP` | `1` limita los pools de hilos a los núcleos físicos; un número de 2 a 64 los limita a ese valor. Sin medir. |
| `BOGDY_ZERO_UNSET_VIEWS` | Enlaza a ceros las vistas de raíz sin establecer. Una prueba con este, el siguiente y `BOGDY_AMD_LEAVE_OUT` activos mostró árboles muy borrosos; causa no verificada. |
| `BOGDY_CUT_INPUT_VIEWS` | Recorta las vistas de vértices e índices a su copia en el host. Misma advertencia. |
| `BOGDY_AMD_LEAVE_OUT` | Omite un programa mesh que hace perder el dispositivo en RX 9000 (`default`, solo RX 9000) o los hashes que indiques. Lo que ese programa dibuja deja de verse. Sin probar en una RX 9000 real. |

### Solo NVIDIA (experimental, sin probar en el juego)

`BOGDY_NV_ALIAS_SHARE_BY_NEED`, `BOGDY_NV_HOLD_FREED_VIEWS`, `BOGDY_NV_DLSSG_RELEASE_WHEN_OFF`, `BOGDY_NV_RESIDENCY_PRIORITY` y `BOGDY_NV_PRELOAD_L3`. Por defecto `0`; solo actúan con una tarjeta NVIDIA y valor `1`, `on`, `true` o `yes`. Nadie del equipo tiene una tarjeta NVIDIA: compilan y pasan pruebas unitarias, pero no se han probado en el juego.
