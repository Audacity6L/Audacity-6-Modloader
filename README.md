<p align="center"><img src="assets/banner.jpg" alt="Audacity 6 Modloader" width="100%"></p>

# Audacity-6-Modloader
<img width="2720" height="1530" alt="Audacity6-ModLoader" src="https://github.com/user-attachments/assets/54121bc2-be4b-4a93-9a70-664914dbd5fa" />

A mod loader and Rust SDK for GTA VI. The loader (`a6modloader.dll`) discovers mod packages in
`mods\a6\<id>\`, loads them, drives their per-frame tick, isolates faults (panics and access
violations) and supports hot reload. It is independent of any emulation core and works on top of
any ViceHook-compatible hook (`AudacityHook.dll`, `ViceHook.dll`), e.g. Audacity6 or
LarpCity/larp-amd builds.

Status: Phase 1, not yet verified in-game on all builds.

## Requirements

- A ViceHook-compatible hook already loaded in the game process
- Windows x64, GTA VI 1.0.2.1
- Rust 1.88+ (the repo pins a toolchain in `rust-toolchain.toml`) to build

## Install

Copy `target\release\audacity6_modloader.dll` to `<game>\mods\a6modloader.dll`
(or run `.\scripts\build_script.ps1 -Loader -ModsDir "<game>\mods"`).

The loader is a `.dll`, not an `.asi`: the hook copies `.asi` files to `%TEMP%`, where the mods
path would no longer resolve. The loader must be loaded after the hook, otherwise it writes one
line to `a6modloader.log` and starts no mods.

## Mod package layout

```
mods\a6modloader.dll
mods\a6\<id>\mod.toml
mods\a6\<id>\<id>.dll
```

Per-mod config lives at `<loader folder>\a6config\<id>\config.toml`.

## mod.toml

```toml
id = "hello_mod"          # [a-z0-9_-]{1,48}
name = "Hello Mod"
version = "0.1.0"
api = "1.0"
type = "native"
entry = "hello_mod.dll"   # relative path inside the package (default: <id>.dll)
reload = "live"           # live | restart
description = "Minimal mod_entry! example"
```

## Minimal mod

`Cargo.toml`: `crate-type = ["cdylib"]`, dependency `audacity6-sdk`. See `examples/hello_mod`. `examples/native_probe` logs which police-relevant natives exist in the running game (F9 re-runs).

```rust
use audacity6_sdk::prelude::*;
use audacity6_sdk::ModLog;

audacity6_sdk::mod_entry! {
    id: "hello_mod",
    on_start: || { ModLog::info("loaded"); },
    on_tick: |_me| {
        if is_key_just_pressed(Key::F8) { Ui::notify("hello_mod: F8"); }
    },
    on_stop: || { ModLog::info("stopped"); },
}
```

From a mod: `ModApi::register_key(vk, cb)`, `ModApi::register_command(name, cb)`,
`ModApi::config_path()`. Callbacks are capture-free `extern "C-unwind" fn()`; all three are no-ops
before init. `on_tick` must not call `wait`. `plugin!` builds a legacy `.asi` script instead.

## Build

```powershell
cargo build --release -p audacity6-modloader
.\scripts\new_script.ps1 -Package my_mod     # scaffold examples\my_mod
.\scripts\build_script.ps1 my_mod -ModsDir "<game>\mods"   # build + deploy to mods\a6\my_mod\
cargo test --workspace
```

`Insert` in-game reloads all mods (live mods without a game restart). The hook also reloads its own `.asi` plugins on Insert and may swallow the key, so the loader additionally polls it (`GetAsyncKeyState`, only while the game window is in the foreground); one press reloads once.

## Isolation limits

Rust panics and access violations are caught on a best-effort basis and the mod is disabled.
Not covered: stack overflow, heap corruption. Memory captured by closures leaks on a fault.
Mods run in-process and are not sandboxed against malicious code. `spawn_thread` is not
implemented yet.

## SDK helpers (phase 2)

All in `audacity6-sdk`, game-thread only, no loader change (mods just rebuild):

- `save::Store`: per-mod `save.json` next to the mod's config; `get`/`get_or`/`set`/`remove`, atomic `save()`.
- `menu::ListMenu`: list menu with wrap-around; `poll_numpad()` uses Numpad 8/2/5 (the up arrow opens the
  phone in GTA VI), or feed `input(up, down, select)` from your own keys; `draw()` every tick.
- `events::Watcher`: `poll()` once per tick gives `EnteredVehicle`, `LeftVehicle`, `Hurt`, `PlayerDied`,
  `PlayerRespawned`, `PedChanged`, and `Died`/`Gone` for entities passed to `watch()`.
- `timer::Timers`: `after`/`every`/`cancel`, `tick(dt)` returns the ids that fired. Use it instead of threads.
- `extras`: `nearby_peds`, `nearby_vehicles` (police cars included), `vehicle_of`, `siren`, `read_bytes`.

## Crates

`audacity6-modapi` (manifest, discovery, C ABI table), `audacity6-modloader` (host),
`audacity6-sdk` (`mod_entry!`, `plugin!`, easy API), `audacity6-natives` (6,829 natives),
`audacity6-runtime` (native invoker backend), `audacity6-offsets` (build offsets, hook ABI),
`audacity6-types`. Design notes: `docs/design.md`.

## In-game acceptance checklist

1. Copy `audacity6_modloader.dll` to `<game>\mods\a6modloader.dll`.
2. Run `.\scripts\build_script.ps1 hello_mod -ModsDir "<game>\mods"`.
3. Start the game.
4. The log contains `[hello_mod] loaded`.
5. The log line `mods root ...` shows the real mods path (not `%TEMP%`).
6. `F8` in game shows the notification `hello_mod: F8`.
7. `Insert` reloads (`stopped` then `loaded` in the log) without a restart.
8. Build and drop in a mod that panics on purpose: it is disabled, the game keeps running.
9. Other `.asi` menus/plugins are not loaded twice.

## Roadmap

- Phase 2: SDK helpers done (see above); loader-side menu (F6), console and native event hooks still open
- Phase 3: dependencies between mods, `.a6mod` packer, installer

## License

GPL-3.0-or-later, see `LICENSE`. Third-party notices: `THIRD_PARTY_NOTICES.md`.

This project is not affiliated with, endorsed by, or sponsored by Rockstar Games or Take-Two
Interactive. Use at your own risk; no game files are included.
