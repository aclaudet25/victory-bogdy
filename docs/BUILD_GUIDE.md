# Launcher 1.7.1 · Windows x64

Use the launcher-v1.7.1 tag and the pinned Rust toolchain. Install the MSVC C++ build tools and WebView2.

```powershell
git clone --branch launcher-v1.7.1 https://git.gtahub.st/ByBogdy/victory-bogdy.git
Set-Location victory-bogdy/launcher/src-tauri
cargo test --locked --lib
cargo build --locked --release --bin victory-bogdy-launcher
```

The optional live test downloads V2.4.0 into a temporary directory. Close the game before running `cargo test --locked --lib gtahub_live_install -- --ignored`.

## V2.4.0 engine


For a ready-to-use package, see [installation](INSTALLATION.md) or [instalación](INSTALLATION.es.md). The engine source lives at the [v2.4.0 tag](https://git.gtahub.st/ByBogdy/victory-bogdy/src/tag/v2.4.0).

Use Git, PowerShell 7, Rust with the toolchain named in `rust-toolchain.toml`, the MSVC C++ build tools and Windows SDK. Close the game before building.

```powershell
git clone --branch v2.4.0 --single-branch https://git.gtahub.st/ByBogdy/victory-bogdy.git victory-bogdy-v2.4.0
Set-Location victory-bogdy-v2.4.0
git rev-parse HEAD
pwsh -NoProfile -File ./scripts/BUILD_AMD.ps1 -CpuTarget x86-64-v3
```

Record the commit and the SHA-256 printed by the script. The folder shown after `BUILT=` holds the executable, replacement shaders, `build-info.json` and `SHA256.txt`. A local build may have a different hash from the release. Test it separately and keep the original download intact.

Preserve the engine's GPL-3.0 license, `NOTICE.md` and third-party notices. Keep game data, personal settings, debug symbols and logs private.
