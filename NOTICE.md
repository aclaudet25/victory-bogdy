# NOTICE

VIctory Bogdy is free software under the GNU General Public License v3.0 or later (see `LICENSE`).

Programa libre bajo la GNU GPL v3.0 o posterior (ver `LICENSE`).

## Motor / Engine (`engine/`)

The engine source in `engine/` is a modified version of earlier GPL-3.0 programs. The full list of those
programs, their authors, the commits and pull requests that were taken, and the files they affect is in
[`engine/NOTICE.md`](engine/NOTICE.md). The copyright and licence notices inside each source file are kept as
received. Where a file carries its own licence header, that header applies to that file.

El codigo del motor en `engine/` es una version modificada de programas GPL-3.0 anteriores. La lista completa de
creditos, autores y ficheros afectados esta en [`engine/NOTICE.md`](engine/NOTICE.md). Las cabeceras de copyright y
licencia de cada fichero se conservan tal como se recibieron.

## Third-party components / Componentes de terceros

| Component | Where | Licence |
|---|---|---|
| D3D12 Memory Allocator (AMD GPUOpen) | `engine/crates/bogdy-gpu/d3d12ma/` | MIT |
| libdeflate 1.27 | `engine/third-party/libdeflate-1.27/` | MIT |
| Opus 1.5.2 | `engine/third-party/opus-1.5.2/` | BSD-3-Clause |
| VI-Ultrawide 0.1.11 (outcome) | `engine/crates/bogdy-ultrawide/` | MIT |
| Rust crates (`windows`, `windows-sys`, `windows-core`, `blake3`, `iced-x86`, `mimalloc`, `zlib-rs`, `fast-bcpack`, `opus-pure`, `tracy-client`, among others) | `engine/Cargo.lock` | MIT, Apache-2.0, BSD-3-Clause or Zlib, each under its own terms |

Files shipped as received from their makers in the release package, not in this source tree (their licences are
in `engine/packaging/licenses/`): Microsoft DirectX Agility SDK, AMD FidelityFX SDK (FSR), Intel XeSS SDK, SDL 3 and
the optional Bogdy Menu (MIT). The Visual C++ runtime is not included.

All trademarks belong to their owners. VIctory Bogdy is not affiliated with or endorsed by any game publisher, AMD,
NVIDIA, Intel or Microsoft. No game code, data or assets are included.
