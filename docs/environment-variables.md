# Variables de entorno de VIctory Bogdy (V2.2)

Comprobacion automatica: `scripts\CHECK_SWITCHES.ps1 [-LauncherRoot <repo del launcher>]` (sale con 1 y lista lo suelto):
cada `BOGDY_*`/`VICTORY_*` que ponen `PLAY_AMD.ps1`, `PREPARE_AMD.ps1` y `ENV_AMD.ps1` debe leerlo el motor, y
`scripts\engine-switches.txt` (la lista de `BOGDY_*` que lee el motor) debe estar al dia (`CHECK_SWITCHES.ps1 -Update`).
Las ~300 variables del motor heredado se llaman igual con el prefijo `BOGDY_`.

## Entorno comun PLAY / PREPARE (`scripts\ENV_AMD.ps1`)

Todo `BOGDY_*` fuera de `RUNTIME_ONLY` (`crates/bogdy-gpu/src/pipeline/manifest.rs`) entra en la identidad del
*warm manifest*. Por eso PLAY y PREPARE ponen el mismo entorno con `Set-BogdyEngineEnvironment`:

1. Los `BOGDY_*` que pone el usuario y que el motor lee (`engine-switches.txt`) se conservan (issue #170), salvo las
   carpetas que ponen los scripts (`CACHE_DIR`, `DATA_DIR`, `GAME_DIR`, `FSR_PATH`, `DLSS_PATH`); el resto se borra y
   se lista en consola. Un valor del usuario gana a los valores por defecto de abajo (0 apaga).
2. Las opciones del launcher (`VICTORY_LAUNCHER_SWITCHES`, tabla siguiente).
3. Para todas las tarjetas: carpetas, `BOGDY_PROMPTS=auto`, `BOGDY_PRELOAD_THREADS=max` (`BOGDY_DS_TRIGGERS` ya no se fuerza: el motor lo tiene en on y F10 > DualSense lo cambia).
4. Solo AMD (tabla "Camino AMD"). NVIDIA y otras tarjetas se quedan con los valores del motor.

Fabricante: `GPU_VENDOR` del launcher o `BOGDY_GPU_VENDOR`; si no, AMD si hay un adaptador PCI `VEN_1002`, NVIDIA si hay
`VEN_10DE`, si no OTHER. Para que la primera partida reutilice lo de PREPARE, PREPARE debe recibir los mismos
`VICTORY_LAUNCHER_SWITCHES` y `BOGDY_*` que PLAY (`START_PACKAGE.cmd` lo hace; el launcher aun no se los pasa).

## Opciones del launcher (VICTORY_LAUNCHER_SWITCHES -> ENV_AMD.ps1 -> motor)

| Clave del launcher | Variable del motor | Estado |
|---|---|---|
| XESS_FG, HDR | BOGDY_<clave> | las lee el motor (HDR solo llega como 0; sin el, F10 usa auto) |
| FRAME_GENERATOR | BOGDY_FRAME_GENERATOR_START | valor de este arranque (solo AMD; F10 no lo bloquea; otras tarjetas: BOGDY_FRAME_GENERATOR fijo) |
| GPU_VENDOR (AMD/NVIDIA) | BOGDY_GPU_VENDOR | adapter.rs/vendor.rs |
| MFG_UNLOCKER | BOGDY_MFG_UNLOCKER | solo NVIDIA |
| VEHICLE_AUTO_CENTER (on/off; auto no envia nada) | BOGDY_VEHICLE_AUTO_CENTER | valor de inicio; un cambio en F10/F8/bindings.ini gana durante la partida |
| VRAM_TARGET_PCT, AMD_VRAM_PCT, KEPT_MIPS_MB, VRAM_GUARD | BOGDY_<clave> | las lee el motor y las registra en el log |
| REVERB_BYPASS | BOGDY_REVERB_BYPASS | dsp.rs |
| STREAM_BUDGET_MB / CARD_BUDGET_MB | VICTORY_STREAM_BUDGET_MB / VICTORY_CARD_BUDGET_MB -> --stream-budget / --card-budget (MB) | argumentos del motor (PLAY_AMD.ps1) |
| INFLATE_CACHE_MB (0 o 128-2048) | BOGDY_INFLATE_CACHE_MB | dstorage/inflate_cache.rs |

## Camino AMD (ENV_AMD.ps1 / PLAY_AMD.ps1, solo con tarjeta AMD)

| Variable | Valor AMD | Que hace |
|---|---|---|
| BOGDY_HOST_MAX_WAVE | 32 | olas de 32 hilos: mitad de tiempo de compilacion del driver (RX 9060 XT); `-Experiment wave64` la quita |
| BOGDY_OPT_VIEW_MIRROR, BOGDY_OPT_RELEASE_HELD | 1 | ahorros de CPU probados (V1.3) |
| BOGDY_FEED_QUEUES | 1 | una cola del heap alimentado por hilo |
| BOGDY_CORE_THREADS | main | un nucleo propio para el hilo principal del titulo |
| BOGDY_COLD_SKIP | 1 | se salta trabajo frio (V2.1) |
| BOGDY_SUBRENDER_WORKERS | 6 con 12 procesadores logicos o menos | menos hilos propios compitiendo con el hilo principal |
| BOGDY_KEPT_MIPS_MB / BOGDY_VRAM_TARGET_PCT | segun la VRAM de la tarjeta: 2048 con 15 GiB o mas, 1024 entre 8,5 y 15 GiB (como V2.4), sin definir (automatico del motor: objetivo/24, 128-512 MB) con 8,5 GiB o menos; objetivo 88 en todas (`VICTORY_VRAM_SAVING=0` lo apaga) | ahorro de VRAM (V2.5: tramos por VRAM; no toca texturas, LOD, RT ni resolucion) |
| --stream-budget | 2000 MB (<= 6 GB), 2500 MB (<= 8 GB) | presupuesto de streaming; `VICTORY_STREAM_BUDGET_MB` lo fija |
| BOGDY_VRAM_TARGET_PCT | `-TextureRoomPercent` (50-95, 80 = sin cambio) | "espacio de texturas" del launcher |
| (motor) shader-replace-amd\ | carpeta junto al exe | shaders de reemplazo AMD (`shader_replace.rs`) |
| BOGDY_FSR_FG_PROXY | por defecto on en RX 9000 (FSR 4 FG), off en el resto | solo AMD: la swap chain de frame generation de AMD genera, muestra y ritma FSR FG (como V2.1); 0 = pacer propio; 1 = forzar. BOGDY_FSR_FG_PACING_TUNING=1 opcional (hybrid spin). NVIDIA no cambia |
| BOGDY_FSR_HUDLESS | 0 por defecto (como V2.1) | solo AMD con FSR frame generation: copia la imagen sin HUD antes de la composicion del interfaz y se la da a FSR (contra el ghosting del HUD, #151/#175/#179); DLSS/NVIDIA no cambia |
| BOGDY_CMP_SAMPLER_FIX | 1 por defecto salvo en NVIDIA (como V2.1 en AMD) | traductor: un sampler estatico de comparacion pierde su reduccion (min/max) en vez de volverse "maximum"; 0 = como antes; entra en la clave de shaders |
| BOGDY_KEEP_DRAWN_PIPELINES / BOGDY_PRELOAD_NO_DEPTH | 1 / all con 16 GB de RAM o mas y una tarjeta de mas de 8,5 GiB (V2.5: con 8,5 GiB o menos no se definen: memoria del driver) | V2.2: los pipelines dibujados en sesiones anteriores y los sin profundidad se hacen al inicio y se quedan hechos (nada se rehace en juego) |
| BOGDY_KEEP_QUAD | all con 32 GB de RAM o mas y una tarjeta de mas de 8,5 GiB (V2.5: con 8,5 GiB o menos no se define; por encima, exactamente como V2.4) | tambien las variantes quad |

## Interfaz F10 / F9 / carga (V2.2)

| Variable | Defecto | Que hace |
|---|---|---|
| BOGDY_PRELOAD_HOLD | on (off en NVIDIA) | el jugador no tiene control hasta que todos los pipelines listados estan hechos (tarjeta de carga centrada); 0 = como antes |
| BOGDY_PRELOAD_HOLD_MAX_S | 900 | segundos maximos de espera; despues se devuelve el control |
| BOGDY_MENU_EXPERT | sin definir | 1 = F10 muestra tambien la pagina "Sin probar" |
| BOGDY_LANGUAGE | auto (idioma de Windows) | idioma de F10/F9/tarjeta: en, es (tambien fila F10 "Idioma") |
| BOGDY_RT_PRESET | full | off / lite / full: valores de las opciones rt_* del juego (fila F10 "Trazado de rayos"); off y lite ademas reajustan (refit) las estructuras BLAS en movimiento cada 2 frames en el host (lite de V2.1) |
| BOGDY_RT | hardware | hardware / off: off = los rayos trazan un TLAS vacio (fila F10 "Trazado de rayos (motor)", pagina Trazado de rayos; al arrancar). La variable gana a la fila |
| BOGDY_FRAME_RATE | la del juego | 20/30/40/60/120/unlimited (= 240): limite de FPS del juego (fila F10 "Limite de FPS", en vivo) |
| BOGDY_VSYNC | off | on = Present(1) (sin tearing, limita a la frecuencia de la pantalla); fila F10 "V-Sync" (al arrancar) |
| VICTORY_ANTILAG2_MAX_FPS | 0 (ninguno) | limite de FPS del driver AMD con Anti-Lag 2 activo; fila F10 AMD "Limite de FPS de Anti-Lag 2" (en vivo) |
| BOGDY_RT_REFIT_EVERY | 1 (2 con off/lite) | 1-8: frames entre dos refits de un BLAS; gana sobre el preset (1 = desactiva la mitad host del lite) |
| BOGDY_ANISOTROPY | 0 = la del juego | 2/4/8/16: anisotropia minima de los samplers lineales del juego (fila F10 Texturas) |
| BOGDY_FSR_VERSION | auto | version del escalador FSR (4, 3.1) via override del runtime (solo AMD en F10) |
| VICTORY_ANTILAG2 | off | AMD Anti-Lag 2 (fila F10, solo AMD) |
| BOGDY_DLSS_PRESET | K | J/K/L/M (fila F10, solo NVIDIA) |
| BOGDY_EXPOSURE | 0.0 | -2.0..+2.0 EV sobre la imagen final, en vivo (fila F10 "Exposure"); con 0 la imagen se copia como antes |
| BOGDY_FPS_MODE | off | off / on / max: 60% (max ~40%) de peatones y coches, sombras locales, reflejos y espejos bajos, objetos diminutos fuera (solo donde el fichero deja la opcion en defecto); al inicio |
| BOGDY_CVV | off | 1 = memoria de tarjeta visible por CPU via NVAPI (BAR1 > 256 MiB) donde no hay heaps GPU_UPLOAD; solo NVIDIA, al inicio |
| VICTORY_PAD_A ... VICTORY_PAD_RIGHT | el propio boton | reasignacion de botones del mando (A, B, X, Y, LB, RB, LS, RS, View, Menu, Up, Down, Left, Right; pagina F10 Mando), en vivo; `VICTORY_PAD_REMAP=0` las apaga todas |
| BOGDY_FG_PACE_MADE | 0 | 1 = los pasos entre imagenes de FG (FSR/DLSS propio) empiezan cuando la GPU ha hecho la primera generada (como mucho un paso tarde); off por defecto: medido fuera, bajaba el juego de 60 a ~43 fps con FSR FG 2x |
| BOGDY_FG_TAKE_DUE | 0 | 1 = el pacer que llega tarde muestra solo la imagen generada mas nueva que toca (nunca salta la del juego) |
| BOGDY_FG_SHOWN_METER | on | 0 = sin la linea "frame generation shown" cada 5 s en el log (ritmo real de imagenes) |
| BOGDY_DS_TRIGGER_STRENGTH_L | strong (o `BOGDY_DS_TRIGGER_STRENGTH`) | #182: fuerza de los efectos del gatillo izquierdo del DualSense: strong, medium, weak, off (fila F10 DualSense "Fuerza gatillo izquierdo"), en vivo |
| BOGDY_DS_TRIGGER_STRENGTH_R | medium (o `BOGDY_DS_TRIGGER_STRENGTH`) | #182: igual para el gatillo derecho; por defecto medium porque strong era demasiado al disparar (fila F10 "Fuerza gatillo derecho"), en vivo |
| BOGDY_DS_LEFT_AIM | on | #182: con un efecto de arma o resistencia del juego en R2 y nada en L2 (el juego de PC solo manda efectos a R2), L2 recibe una resistencia ligera de apuntar (zona 3+, fuerza 3); `0` = como antes |
| BOGDY_VIGNETTE | on | #182: `0`/off = sin viñeta en las esquinas de la imagen final (fila F10 Imagen "Viñeta"); al inicio |
| BOGDY_AIM_VIGNETTE | on | #182: `0`/off = sin viñeta oscura al apuntar o ir rapido (fila F10 Imagen, solo build 1.0.2.1); al inicio |
| BOGDY_WEATHER_FIX | off | #182: `1`/`on` = arreglos del tiempo dinamico (el tiempo vuelve a cambiar con las horas y estaciones; fila F10 Imagen "Arreglo del tiempo dinamico"); parchea el juego al inicio |
| VICTORY_DISCORD_PRESENCE | on | Discord Rich Presence del motor (como V2.1: app 1576336210010312704, asset `logo`, helper PowerShell 7 por la pipe local); `0`/off la quita (fila F10 Imagen "Discord Rich Presence", en vivo). Un solo dueño: el motor mientras el juego corre; el launcher no pone presence propia, solo pasa `VICTORY_DISCORD_PRESENCE=0` si el jugador la apaga |
| VICTORY_SKIP_INTRO | off | `1`/on = salta los videos de arranque (fila F10 Imagen "Saltar videos de introduccion"); al inicio |
| VICTORY_SKIP_INTRO_LIST | `#3840x2160x450` | videos a saltar con `VICTORY_SKIP_INTRO`: nombres (`*` al final = prefijo) o forma `#ANCHOxALTOxFRAMES`; el juego abre los videos sin nombre legible, por eso el defecto es la forma del video de arranque |
| VICTORY_PICTURE_MODE | (settings.ini `picture_mode`) | modo Xbox Series S/X: consola (`PLAY_AMD.ps1`), salida (`ENV_AMD.ps1`, `BOGDY_RESOLUTION`) y opciones (motor: gana sobre settings.ini). El launcher lo envia solo si se elige un modo en su lista |
| BOGDY_OVERLAY_THEME | bogdy | tema del overlay (bogdy, ember, paper, ink, obsidian; tokens ;accent=#rrggbb) |

En AMD F10 solo ofrece FSR, FSR FG (2x), Anti-Lag 2, version FSR, FSR sin HUD; en NVIDIA solo DLSS, DLSS FG, Reflex,
preset DLSS, Ray Reconstruction, Frame Warp, filtro de nitidez; el resto es comun. Las filas que fija el launcher se
muestran como "launcher". El contador F9 "hechas en juego" debe quedar en 0 tras PREPARE.
Otras: `BOGDY_D3D12_DRED=1` tras un cuelgue de GPU (una vez), `BOGDY_MIP_BIAS=-0.5` con los perfiles de prueba de
`-TextureProfile`, `BOGDY_ARENA_KEEP=256` con `-Experiment arena-keep`, `BOGDY_DENORMALS=flush` con `-FlushDenormals`.

Interruptores de prueba V2.2 portados (solo tarjeta AMD, todos OFF por defecto):

| Variable | Defecto | Que hace |
|---|---|---|
| BOGDY_TEX_KEEP_RECENT | sin definir = off (`1`/`on` = 10 s, o segundos 1-600) | #168: los recortes de texturas guardadas y el techo del guard paran en una textura guardada hace menos de N s; salvo uso >= 95% del presupuesto |
| BOGDY_TEX_KEEP_FLOOR_MB | 512 (solo con TEX_KEEP_RECENT) | suelo de texturas guardadas que los recortes no bajan |
| BOGDY_KEEP_QUAD | sin definir | `all` = `BOGDY_KEEP_GRAPHICS_PIPELINES=all` si esta no esta definida (#170): mantiene hechos los pipelines graficos y sus variantes quad (suelo 4 GiB de RAM) |
| BOGDY_DSTORAGE_PRIORITY | sin definir = normal | prioridad de los hilos dstorage: `normal`, `above`, `below`, `lowest` |
| BOGDY_THIN_BOOST | AMD: `highest` (scripts); motor: sin definir | `highest` = el traductor de listas al que espera un submit sube a +2 (en vez de +1) solo mientras se espera. Solo cambia prioridades, no imagen. Runtime-only |
| BOGDY_THIN_REWRITE_BOOST | AMD: 1 (scripts); motor: 0 | `1` = el hilo del titulo que reescribe una tabla global sube a HIGHEST mientras tiene los cerrojos y recupera su prioridad al soltarlos. Runtime-only |
| BOGDY_DSTORAGE_YIELD_MS | AMD: 4 (scripts); motor: 0 | solo AMD: tras cada lectura, un worker primario cede hasta N ms (pasos de 0,25 ms, tope 20) mientras un submit espera a los traductores. No descarta ni reordena lecturas. `0` = apagado. Runtime-only |
| BOGDY_THIN_SLOW_MS | AMD: 30 (scripts); motor: 0 | umbral en ms de la linea de diagnostico `deferred lists: slow submission` (quien termino ultimo, tiempos y cerrojos). `0` = apagado. Runtime-only |
| BOGDY_COPY_ON_GRAPHICS | 0 | copias de subida en la cola grafica (sin probar en juego) |
| BOGDY_WHOLE_GEOMETRY | 0 | geometria streamed entera en VRAM, solo con >= 14 GiB dedicados |
| BOGDY_HEAP_AHEAD | 0 | cambios del heap de descriptores preparados en un hilo propio |

Correcciones AMD portadas (V2.2, solo tarjeta AMD; NVIDIA y otras no cambian; `0` = como antes):

| Variable | Defecto AMD | Que hace |
|---|---|---|
| BOGDY_AMD_PLAIN_BRANCHES | 1 | traductor: un salto sobre una condicion negada pasa a saltar sobre la condicion con los destinos cambiados (el compilador AMD fallaba con la forma negada en el clasificador de sombras: se perdia la luz directa del sol); entra en la clave de shaders |
| BOGDY_CLASSIFIER_UINT | 1 en AMD, 0 en otras | los clasificadores de sombras/raster leen las banderas de tiles como R32_UINT; `1`/`0` lo fuerza en cualquier tarjeta |
| BOGDY_AMD_THREAD_JOINS | 1 | traductor: una prueba repetida detras de una union se resuelve en la union (el compilador AMD de RDNA 3/3.5 tomaba mal el segundo salto y el programa no guardaba nada); entra en la clave de shaders |
| BOGDY_AMD_CBV_SENTINEL | 1 | los constant buffer views del heap se marcan en la tabla de strides (t255) y una lectura por indice de un slot que no es buffer ni CBV da ceros en vez de leer una textura o un descriptor nulo como buffer (fallo de GPU en RDNA); traductor + host, entra en la clave de shaders |
| BOGDY_AMD_SLOT_HOLD | 1 | un slot de vista liberado sigue mostrando su descriptor, su recurso y su stride mientras `slotfree` espera a la GPU; al volver al pool se anula con el tipo de vista correcto |
| BOGDY_D16_BIAS | 1 (todas las tarjetas) | el sesgo de profundidad de la profundidad de 16 bits de la consola (formatos 118-120) se multiplica por 256 en la de 24 bits del PC (antes 256 veces mas pequeno: acne de sombras); `0` lo deja como antes. `BOGDY_HOST_AMD=1`: solo para `bogdy translate`, traduce como en una tarjeta AMD |
| BOGDY_RT_CAND_CAP | 1 (solo set AMD) | V2.3 corta cada bucle de ray query de 20 shaders RT (Primary_GatherVBuffer, GatherAlphaVBuffer, RaytraceVBuffer, ScreenProbes_TraceRays, IrradianceCache_GatherVBuffer) a los 4095 candidatos; `0` lee la forma de V2.2 (solo el tope de la consola, 65534) de `shader-replace-amd\rt-uncapped\`. Cambia la identidad de los shaders: recompila pipelines. Prueba A/B de transparencias o bloques intermitentes con RT (#203, #202) |
| BOGDY_SHADOW_TILE_MERGE | 0 (solo set AMD) | CS_TraceShadowRays_Full (sombras RT locales): sus 64 hilos son dos waves de 32 que decidian el tile de 8x8 cada una con su mitad y solo escribia la primera hebra (sombras escalonadas en bloques de noche y en interiores); `1` lee `shader-replace-amd\shadow-merge\`, que une las dos mitades. Recompila pipelines. Experimento sin validar en juego |
| BOGDY_NO_LIVE_QUADS | 1 en AMD con Windows, 0 en Wine/Proton | los pixeles descartados salen en el descarte en vez de seguir con su quad. Bajo Wine/Proton (RADV) el valor por defecto es apagado: encendido daba NaN en el cristal (programa b37565055f2f7d3b). `0` o `1` explicito manda en cualquier sistema. Cambia la traduccion bajo Wine: recompila pipelines una vez |
| (sin variable) cristal | RDNA 3 si, RDNA 2 y RDNA 4 no | el prepass del cristal rompible ya no se compila en RX 6000 (amdxc64 fallaba); `BOGDY_AMD_GLASS_PREPASS=1` lo fuerza en todas, `=0` lo quita en todas las AMD |
| BOGDY_AMD_STRICT_FP | 0 (prueba A/B) | `1` = traductor sin matematica rapida de coma flotante (quita FAST_FP y FAST_MUL_LEGACY si `BOGDY_SHADER_OPT` no esta definida): contra manchas negras en zonas de sombra vistas en RX 6000/7000; cuesta FPS en los shaders de iluminacion; entra en la clave de shaders (se traducen otra vez una vez) |
| BOGDY_AMD_HANG_GUARD | 1 | contra cuelgues 0x887A0006 al entrar al mundo (RX 9000/7000): 5 pixel shaders (b37565055f2f7d3b, 35dff73759428365, 43fc2af1f70920f1, 59b1ba494f18c894, c10e7d95d8266d2a) salen al descartar en vez de seguir con `BOGDY_KILLS_GO_ON` por defecto, y las uniones de descriptores tras saltos por lane no se ensanchan; entra en la clave de shaders |
| BOGDY_AMD_AS_UPDATE_COMPACTION | 1 | RT: las actualizaciones in situ de estructuras conservan ALLOW_COMPACTION como pide D3D12 (sin ello las copias compactadas salian a tamano completo, se rechazaban y los rayos fallaban esas estructuras) |

Estabilidad de GPU (V2.5, solo de ejecucion: no entra en la identidad del manifest, no obliga a preparar otra vez):

| Variable | Defecto | Que hace |
|---|---|---|
| BOGDY_AMD_LEAVE_OUT | sin definir = apagado (no se salta nada) | lista de hashes de programa (16 hex, separados por coma) cuyos pipelines no se crean en AMD, asi sus draws/dispatches se saltan sin cambiar traduccion ni claves. Solo se aplica si el usuario lo pone: `default` = el programa mesh `06a8af4c912176a2` solo en RX 9000 (device id 0x75xx; el driver pierde el dispositivo, 0x887A0006, en su DispatchMesh en la tienda de armas); vacio/`off`/`0`/`none` = no se salta nada (el valor por defecto); `on`/`1` = ese programa en cualquier AMD; `default,4cc64e0e379e2541` anade el segundo programa mesh de otro informe de caidas (solo si se nombra). Una lista sin `default` no incluye el programa de RX 9000. NVIDIA e Intel no cambian |

Informe de fallo (V2.5, todas las tarjetas, solo de ejecucion):

| Variable | Defecto | Que hace |
|---|---|---|
| BOGDY_CRASH_MINIDUMP | 1 | tras una excepcion que nadie maneja (p. ej. 0xc0000005), `crashes.log` lleva ademas una linea `host GPU; card ...; driver ...; card memory ...; settings: ...; N flights in the line, pipelines ...` (tarjeta, driver, VRAM, ajustes y pipelines en vuelo; con `BOGDY_D3D12_DRED=1` el informe de un device removed ya incluye DRED) y se escribe `crash.dmp` junto a el: minidump pequeno (hilos y modulos; pilas recortadas a sus punteros de marco, rutas de modulos recortadas al nombre, sin heap ni memoria del juego ni entorno), uno solo (el siguiente lo reemplaza) y se borra si pasa de 24 MiB. `0`/`off` = sin minidump (la linea del informe se mantiene) |

Lecturas fuera de rango (V2.5, todas las tarjetas, solo de ejecucion: no entra en la identidad del manifest; no cambia lo que dibuja un juego valido):

| Variable | Defecto | Que hace |
|---|---|---|
| BOGDY_ZERO_UNSET_VIEWS | 0 (opt-in) | un constant buffer view de raiz que el titulo no puso o cuya direccion no tiene copia en el host, y las tablas de strides/desplazamientos de un shader que elige buffers por slot cuando no hay heap de vistas, se enlazan a un buffer de ceros (antes quedaban sin enlazar: lectura indefinida en el host). `1`/`on` lo enciende; apagado = como antes |
| BOGDY_CUT_INPUT_VIEWS | 0 (opt-in) | una vista de vertex/index buffer mas larga que su copia en el host se recorta a los bytes que la copia tiene desde la direccion de la vista (una vista mas larga que su buffer no es valida en el host); un indice sin ningun byte detras descarta ese draw y un slot de vertices sin bytes queda sin enlazar. Una vista valida no cambia. `1`/`on` lo enciende; apagado = como antes |

Trabajo de listas (V2.4, solo tarjeta AMD, solo de ejecucion: no entra en la identidad del manifest, no obliga a preparar otra vez):

| Variable | Defecto | Que hace |
|---|---|---|
| BOGDY_SKIP_EMPTY_DRAWS | 0 | `1`/`on` = los traductores de listas no traducen un draw sin vertices/indices o sin instancias, un dispatch con 0 grupos en alguna dimension (o 0 hilos) ni un mesh dispatch de 0 grupos: D3D12 define esas llamadas como "no hacen nada", asi que la imagen es la misma; se evita enlazar tablas, vistas raiz y descriptores y grabar el comando vacio. Nunca se corta con una query de oclusion abierta en la lista, ni un draw mientras se captura la imagen sin HUD de FSR FG, ni un dispatch con Ray Reconstruction listo. En NVIDIA/Intel no hace nada |

La linea periodica `N fps, ... draws/frame; dropped per frame: ...` termina, solo si hubo algo que contar, con `; list work cut per frame: A host lists
not sent (held nothing), empty draws B seen C skipped, empty dispatches D seen E skipped, empty mesh dispatches F seen G skipped (modo)`. "seen" se cuenta
tambien con el interruptor apagado (lo que cortaria); "skipped" solo con el encendido. "host lists not sent" ya estaba encendido de siempre
(una lista del titulo sin trabajo de GPU no se envia).


Para los tirones de #170 (explosiones/efectos con PREPARE hecho) probar tambien `BOGDY_PRELOAD_NO_DEPTH=all` (mantiene cargados
los pipelines sin profundidad que no son sombras, p. ej. efectos; suelo de 4 GiB de RAM, comun a todas las tarjetas).

No portados (la base no tiene la estructura): QUAD_HOLD (equivalente: BOGDY_QUAD_VARIANT_WAIT), MIP_PRECREATE, STREAM_STATS,
DSTORAGE_STATS (las estadisticas existen en la build de diagnostico), PSO_RETRY_ORIGINAL.

Los argumentos de prueba del motor anterior que este motor no lee (`-BatchMipBarriers`, `-IndexMipUploads`,
`-DeduplicateMipUploads`, `-KeepUploadArenas`, `-PrecreateMipTextures`, `-YieldReadyThreads`, las distancias de
`-TextureProfile` y los `-Experiment` feed-unlocked, pager-backoff, detile-bands, mip-bias-auto, tree-lod, skyline-lod) se
aceptan para no romper el launcher y la consola dice que no tienen efecto. `VICTORY_TITLE_DEFAULTS` ya no se pone.

Anti-Lag 2 (AMD): `VICTORY_ANTILAG2=1` (y `VICTORY_ANTILAG2_MAX_FPS`); filas F10 AMD "Anti-Lag 2" y "Limite de FPS de Anti-Lag 2".

Mouse y teclado: `BOGDY_MNK=0` lo apaga; `BOGDY_MNK_BINDINGS=<ruta>` elige otro `bindings.ini`. La reasignacion de teclas
(#180) ya existe: se edita `bindings.ini` (se crea solo en la primera partida, se relee en caliente).
`BOGDY_MNK_RADIO_KEYS` (defecto on; `0` = como antes): con la rueda de radio / vehiculo abierta (mantener Q), las teclas de
mover (W/A/S/D) apuntan el stick derecho y eligen emisora sin raton; mientras se pulsan, el coche no gira ni acelera (#180).

PLAY_AMD.ps1 y PREPARE_AMD.ps1 aceptan los mismos `-TextureRoomPercent` / `-TextureProfile` (o `VICTORY_TEXTURE_ROOM_PERCENT` / `VICTORY_TEXTURE_PROFILE`); ENV_AMD.ps1 los convierte en `BOGDY_VRAM_TARGET_PCT` y `BOGDY_MIP_BIAS`, que forman parte de la identidad del manifiesto de pipelines.

## Rendimiento portado en V2.2 (CPU "preparing", tirones, PREPARE)

| Variable | Defecto | Que hace |
|---|---|---|
| BOGDY_HEAP_DIRECT | 1 en AMD con heaps GPU_UPLOAD (ReBAR), 0 en otras | el heap de descriptores alimentado se escribe directamente en memoria de tarjeta mapeada (sin copia por la copy queue ni espera); `1` lo fuerza en cualquier tarjeta, `0` lo apaga |
| BOGDY_JOIN_WAKE | 0 | `1` = cuando el hilo principal espera un task-graph sin terminar, despierta los workers dormidos si hay trabajo en cola (pools 0 y 1); `all` despierta todos; `report` solo cuenta cada 5 s. Solo la build conocida |
| BOGDY_WAIT_SPIN_US | 0 | microsegundos (0-200) de sondeo antes de bloquear en `WaitForSingleObject(Ex)` no alertables del titulo; p. ej. `50` |
| (sin variable) esperas en juego | - | la linea "pipeline: stall on draw/dispatch" dice `made_from` (from_blob / compiled / unknown) y la de episodios de espera suma las esperas en juego por tipo y sus ms en la llamada del driver |
| BOGDY_PIPELINE_STUCK_S | 180 | si en la espera de pipelines del arranque no se hace ninguno en estos segundos (con algunos esperando), el juego deja de esperarlos y lo dice en el log (antes podia quedarse para siempre en la pantalla de carga); `0` = sin limite, minimo 30 |
| BOGDY_DSTORAGE_ADAPTIVE | 0 (prueba A/B) | `1` = DirectStorage con un minimo de staging segun la RAM (128 MiB con 20+ GiB, 64 con 14+, si no los 32 del titulo) y como mucho 8 workers por defecto (en CPUs de 12 hilos o menos ya son 2) |
| BOGDY_DSTORAGE_STAGING_MB | (sin poner) | tamano de staging de DirectStorage en MiB (16-1024), pida lo que pida el titulo |
| BOGDY_STAGING_IDLE_MS | 5000 | ms que se guarda una arena de subida sin usar antes de liberarla (`60000` evita re-crearlas en pausas y menus, a costa de algo de RAM) |
| BOGDY_COMPARE_COALESCE | 1 | la comparacion de copias en memoria de tarjeta hace un solo dispatch por tramo de piezas seguidas de un buffer (antes uno por rango declarado; 4096 rangos = 1 dispatch, ~2,3 ms medidos en RX 9060 XT); `0` = como antes |
| BOGDY_PREPARE_WARMUP | 1 | solo PREPARE: al final crea una vez desde su blob cada pipeline de la lista (los que PREPARE solo compilo o salto por tener blob), para que la primera partida tras PREPARE vaya como la segunda; `0` lo salta (PREPARE mas corto) |

## Camino NVIDIA (V2.5, EXPERIMENTAL, solo tarjeta NVIDIA)

Cinco interruptores que solo existen para tarjetas NVIDIA. Todos estan APAGADOS por defecto, ninguno baja la calidad de imagen y ninguno hace nada en AMD, Intel ni tarjeta desconocida, se ponga el valor que se ponga (la decision es "tarjeta NVIDIA" Y "valor `1`/`on`/`true`/`yes`", con tests que lo comprueban). `ENV_AMD.ps1` no pone ni lee ninguno de estos nombres: se activan solo a mano (entorno o `settings.ini`) o desde un lanzador que elija NVIDIA. Son solo de ejecucion: no entran en la identidad de la cache ni obligan a preparar otra vez.

**Nadie del equipo tiene tarjeta NVIDIA: compilan y pasan tests unitarios, pero NO se han probado en el juego.** Si algo va peor con uno puesto, quitarlo.

| Variable | Defecto | Que hace |
|---|---|---|
| BOGDY_NV_ALIAS_SHARE_BY_NEED | 0 | `1` = las copias del alias pool comparten memoria tambien en una NVIDIA discreta de 10 a 16 GB (en Windows nativo, sin `BOGDY_ALIAS_SHARE`) cuando, con memoria propia cada una, ocuparian mas de un cuarto del presupuesto (a 4K nativo, hasta la mitad en 12 GB). Se decide una vez por colocacion. Solo menos VRAM; no cambia la imagen |
| BOGDY_NV_HOLD_FREED_VIEWS | 0 | `1` = un slot de vista que el titulo libera conserva su descriptor del host hasta que el pool lo recupera, para que las listas en vuelo que aun lo lean no encuentren un descriptor anulado antes de tiempo (lo que ya hace la ruta AMD). Estabilidad (device removed por lecturas de un descriptor nulo) |
| BOGDY_NV_DLSSG_RELEASE_WHEN_OFF | 0 | `1` = al apagar la generacion de fotogramas DLSS, sus recursos se liberan si el presupuesto de la tarjeta es menor de 10 GiB (tarjetas de 8 GB). Por defecto se conservan siempre (volver a encender no da tiron). Cuesta un tiron al volver a activarla; devuelve su VRAM mientras esta apagada |
| BOGDY_NV_RESIDENCY_PRIORITY | 0 | `1` = los render targets, la profundidad y las texturas que escriben shaders reciben mayor prioridad de residencia que las texturas en streaming, para que bajo presion de VRAM el sistema mueva primero las de streaming a la RAM. Solo cambia el orden en que el sistema cede memoria |
| BOGDY_NV_PRELOAD_L3 | 0 | SOLO por entorno (placement::start corre antes de cargar settings.ini y ningun BOGDY_NV_* se lee del fichero de ajustes). `1` = en el calentamiento de arranque, las compilaciones de pipelines usan un procesador por nucleo fisico, primero los del L3 mayor, en CPU con dos L3 de distinto tamano (X3D de dos chiplets); cada compilacion devuelve la mascara al acabar. No hace nada en otras CPU, ni con Wine, ni con mascara o CPU sets del proceso reducidos |

## Diagnostico de CPU (V2.4, solo para medir)

| Variable | Defecto | Que hace |
|---|---|---|
| BOGDY_PROFILE | 0 (apagado, coste cero) | `1` = perfilador de muestreo: cada ~1 ms un hilo propio (prioridad alta, duerme casi siempre) para los hilos mas ocupados del proceso y el hilo principal del titulo unas decenas de microsegundos (`SuspendThread`/`GetThreadContext`/`ResumeThread`), mira donde estan (modulo, funcion, si esperan en una llamada al sistema y desde que codigo) y cada 30 s escribe en el log un bloque `profile:` (reparto por clase de hilo y modulo, top 25 de sitios, top esperas con sus llamadores, hilos mas ocupados) y al final el total; todo el recuento va a `<log>.profile.tsv` (o `%TEMP%\bogdy-profile-<pid>.tsv` sin `BOGDY_LOG_FILE`). Solo en tiempo de ejecucion (no entra en la identidad del manifest). Sin ETW, sin admin. Lee los resultados con `scripts\PROFILE_REPORT.ps1` (nombres de funcion Rust con el PDB que `BUILD_AMD.ps1` deja como `VIctoryBogdy.pdb`; el codigo del titulo, sin simbolos, por paginas de 4 KiB). Pasos: `backups\v24-research\PROFILE.md` |
| BOGDY_PROFILE_US | 1000 | microsegundos entre muestras (200-20000) |
| BOGDY_PROFILE_THREADS | 8 | cuantos de los hilos mas ocupados se muestrean en cada pasada (1-32); el hilo principal del titulo siempre |
| BOGDY_ZEROED_HEAPS | solo con AMD de 8 GiB o menos | buffers de 64-512 KiB que empiezan a cero (UAV) van a heaps GPU_UPLOAD (ReBAR) en vez de recursos committed, que cuestan 256-512 KiB de VRAM cada uno; misma imagen, menos VRAM. `1` lo fuerza en cualquier AMD con heaps GPU_UPLOAD, `0` lo apaga. Solo ejecucion (no entra en la identidad) |
| BOGDY_HEAP_SPARE_SECS | 5 con AMD de 8 GiB o menos, 0 en el resto | segundos que un heap de buffers de la capa (tarjeta) puede estar vacio antes de soltarse; `0` lo conserva |
| BOGDY_RESIDENCY_PRIORITY | solo con AMD de 8 GiB o menos | prioridad de residencia HIGH a objetos de textura, heap alimentado, scratch/tablas de binding, frame generation y sharpen (LOW al diagnostico) para que el sistema los mueva a RAM los ultimos; el pool de alias ya tiene la suya (`BOGDY_RESIDENCY_ALIAS_POOL`). `1` en cualquier AMD, `0` lo apaga. Cambia solo el orden de expulsion, no la calidad |
| BOGDY_ZERO_RETRY | solo con AMD de menos de 10 GiB | los buffers de ceros pequenos (zeros de vistas nulas, de las tablas de un heap de vistas sin enlazar y de texturas del pool de alias) que no se pudieron crear bajo presion de VRAM se reintentan en un fotograma posterior en vez de quedar sin crear para toda la sesion. `1` fuerza, `0` apaga |

## Pipelines e hilos (V2.5, prueba A/B, todo apagado por defecto)

Son rendimiento sin medir: ninguno cambia lo que hace el juego salvo que se pida con `1` (`0` o sin definir = como antes).
Ninguno entra en la identidad de la cache (estan en `RUNTIME_ONLY`): los pipelines ya preparados siguen valiendo.

| Variable | Defecto | Que hace |
|---|---|---|
| BOGDY_PIPELINE_FAMILY | 0 (motor); 1 con tarjeta AMD de 8,5 GiB o menos via ENV_AMD | `1` = cuando un dibujo pide por primera vez un pipeline que no esta hecho, se piden tambien (en segundo plano, a los hilos que atienden lo pedido) los demas pipelines que comparten su vertex o mesh shader, hasta 64 por shader; los hechos se quedan hechos. Evita que un sitio nuevo haga esos pipelines uno tras otro en el hilo del juego con el fotograma parado. Riesgo: algo mas de memoria del driver y de CPU al entrar en una zona nueva. |
| BOGDY_KEEP_COMPUTE | 0 | `1` (o `dispatched`) = los pipelines compute que ningun dispatch de arranques anteriores pidio (lista `dispatched-pipelines.txt`, que el motor solo escribe si `BOGDY_KEEP_COMPUTE` o `BOGDY_PIPELINE_HOLD=drawn` estan puestos; el primer arranque con el interruptor mantiene todos y deja la lista para el siguiente) se sueltan despues de hacerse y devuelven la memoria del driver; se rehacen desde su blob cuando un dispatch los pide, con el dispatch esperando. Sin lista (primer arranque) se mantienen todos. Riesgo: un tiron puntual (hasta unos segundos) la primera vez que se usa uno soltado; ademas, al rehacerse un pipeline la espera del dispatch esta acotada por el presupuesto del fotograma y, si no llega, ese dispatch se omite ese fotograma (posible parpadeo o efecto que falta un instante). NO se recomienda a jugadores: es una prueba para quien mide. `all` o `0` = como antes. |
| BOGDY_PIPELINE_HOLD | all (motor); drawn con tarjeta AMD de 8,5 GiB o menos via ENV_AMD | `drawn` = el juego solo espera en el menu a los pipelines dibujados en arranques anteriores (`drawn-pipelines.txt`, con al menos 200 entradas; si no, espera a todos como siempre); el resto se hace cuando un dibujo lo pide, desde su blob (mismo modo que `BOGDY_LAZY_PIPELINES`). Primer arranque con cache mas corto; riesgo: mas pipelines hechos en el hilo del juego durante la partida (combinalo con `BOGDY_PIPELINE_FAMILY=1`). |
| BOGDY_THREAD_CAP | 0 | `1` = los pools que el motor dimensiona solo (DirectStorage, workers de pipelines, traductores de listas, hilos de grabacion subrender) se limitan a los nucleos fisicos (minimo 2); un numero de 2 a 64 los limita a ese numero. Un pool con su propia variable (`BOGDY_DSTORAGE_WORKERS`, `BOGDY_PIPELINE_WORKERS`, `BOGDY_THIN_THREADS`, `BOGDY_SUBRENDER_WORKERS`) conserva lo pedido. Hipotesis de tirones por sobresuscripcion de hilos: sin medir. Con o sin el, el log dice al arrancar cuantos hilos tiene cada pool (`threads: a pool of the engine started`) y el total. |

**Por defecto en AMD de 8,5 GiB o menos (V2.5 test4).** `scripts\ENV_AMD.ps1` y `linux\env_amd.sh` ponen `BOGDY_PIPELINE_FAMILY=1` y `BOGDY_PIPELINE_HOLD=drawn` solo con tarjeta AMD cuya memoria sea de 8,5 GiB o menos (ahi hace falta el ahorro de VRAM del driver) y solo si no estan ya puestos. Con una tarjeta AMD mayor (o de memoria desconocida), NVIDIA, Intel y otras no se ponen: se hacen todos los pipelines al arrancar, como en la V2.5 test1 A, con la que el usuario vio mejores arboles al conducir que con la compilacion diferida. El valor que pongas tu siempre gana (puedes forzar `BOGDY_PIPELINE_FAMILY=1` y `BOGDY_PIPELINE_HOLD=drawn` en una tarjeta grande). `BOGDY_PIPELINE_FAMILY=0` (u `off`, `false`, `no`) apaga el par entero (tampoco se pone `drawn`); `BOGDY_PIPELINE_HOLD=all` deja solo la familia. El script avisa en su log de la decision tomada. Son interruptores solo de ejecucion: no cambian la identidad de la cache ni lo ya preparado. Sin lista `drawn-pipelines.txt` (o con menos de 200 entradas) el motor espera a todos y lo avisa en el log. PREPARE no se ve afectado (no usa el modo perezoso).
