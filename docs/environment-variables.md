# Environment variables · V2.5

[Español](environment-variables.es.md)

This page summarises only what is new in V2.5.0. All of them are **run-time only**: they do not change the shader cache identity and do not require preparing again. A value you set yourself always wins over the script's. Set them in the Windows environment or in `VICTORY_TEST_ENV` before playing.

## Defaults on AMD cards of 8.5 GiB or less

| Variable | Default | What it does |
| --- | --- | --- |
| `BOGDY_PIPELINE_FAMILY` | `1` on AMD cards of 8.5 GiB or less (set by `ENV_AMD.ps1`); not set (`0`) in the engine, on larger AMD cards (16 GiB: every pipeline is built at start-up, as in V2.4) and on other cards | When a draw asks for a not-yet-built pipeline for the first time, the others sharing its vertex or mesh shader (up to 64) are requested in the background too. `0`, `off`, `false` or `no` also turns off `BOGDY_PIPELINE_HOLD=drawn`. |
| `BOGDY_PIPELINE_HOLD` | `drawn` on AMD cards of 8.5 GiB or less; `all` in the engine, on larger AMD cards and on other cards | `drawn`: the menu waits only for pipelines drawn in earlier launches. Without such a list (under 200 entries) it waits for all of them and says so in the log. `all` keeps only the family. |
| `VICTORY_VRAM_SAVING` | on | `0` turns off the VRAM saving for AMD cards with 8 GiB or less (see below). |

## VRAM saving (AMD with 8 GiB or less only)

Active only on AMD with 8 GiB of VRAM (plus 512 MiB margin) or less; it does not change textures, LOD, ray tracing or resolution. With more VRAM the values are those of V2.4. Not tested on a real 8 GB card.

| Variable | Default | What it does |
| --- | --- | --- |
| `BOGDY_ZEROED_HEAPS` | only AMD with 8 GiB or less | Small buffers that start at zero go to upload heaps instead of committed resources. `1` forces it on AMD, `0` turns it off. |
| `BOGDY_HEAP_SPARE_SECS` | 5 s on AMD with 8 GiB or less; 0 elsewhere | Seconds an empty heap is kept before being released. |
| `BOGDY_RESIDENCY_PRIORITY` | only AMD with 8 GiB or less | Changes only the order in which Windows gives up memory under pressure. `1` on any AMD, `0` turns it off. |
| `BOGDY_ZERO_RETRY` | only AMD with under 10 GiB | Retries in a later frame a zero buffer that could not be created. |

## Crash report

| Variable | Default | What it does |
| --- | --- | --- |
| `BOGDY_CRASH_MINIDUMP` | `1` | After an unhandled exception, `crashes.log` gets a line with card, driver, VRAM and settings, and `crash.dmp` is written (one file, at most 24 MiB, no game memory). `0` disables the dump; the line stays. |

## Experimental (off by default)

| Variable | What it does and risk |
| --- | --- |
| `BOGDY_KEEP_COMPUTE` | Releases compute pipelines that no dispatch used in earlier launches. It can skip a dispatch for one frame. For people who measure. |
| `BOGDY_THREAD_CAP` | `1` limits the thread pools to the physical cores; a number from 2 to 64 limits them to that value. Not measured. |
| `BOGDY_ZERO_UNSET_VIEWS` | Binds unset root views to zeros. A test with this one, the next one and `BOGDY_AMD_LEAVE_OUT` on showed very blurry trees; cause not verified. |
| `BOGDY_CUT_INPUT_VIEWS` | Cuts vertex and index views to their host copy. Same warning. |
| `BOGDY_AMD_LEAVE_OUT` | Skips a mesh program that makes the device be lost on RX 9000 (`default`, RX 9000 only) or the hashes you list. What that program draws stops showing. Not tested on a real RX 9000. |

### NVIDIA only (experimental, not tested in the game)

`BOGDY_NV_ALIAS_SHARE_BY_NEED`, `BOGDY_NV_HOLD_FREED_VIEWS`, `BOGDY_NV_DLSSG_RELEASE_WHEN_OFF`, `BOGDY_NV_RESIDENCY_PRIORITY` and `BOGDY_NV_PRELOAD_L3`. Default `0`; they act only on an NVIDIA card with the value `1`, `on`, `true` or `yes`. Nobody on the team has an NVIDIA card: they compile and pass unit tests but have not been tested in the game.
